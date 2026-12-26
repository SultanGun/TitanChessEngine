import type { Fen } from "@titan/chess-types";
import type {
  AnalysisProgress,
  AnalysisResult,
  PositionView,
  ReplayView,
  WorkerRequest,
  WorkerResponse,
} from "./protocol";

export type { AnalysisProgress, AnalysisResult, PositionView, ReplayView, WorkerRequest, WorkerResponse };

export type EngineStatus = "idle" | "loading" | "ready" | "analyzing" | "stopping" | "error";

export interface EngineClientEvents {
  onStatus?(status: EngineStatus): void;
  onProgress?(progress: AnalysisProgress): void;
  onResult?(result: AnalysisResult): void;
  onError?(error: { message: string; kind: string }): void;
}

/**
 * Clean boundary between React and the engine worker (M4 real client).
 * Owns worker lifecycle, monotonic request IDs, stale-result rejection,
 * and cancellation. UI components never see raw worker messages.
 * `workerUrl` is supplied by the app so this package stays bundler-agnostic
 * (Vite resolves `new URL(..., import.meta.url)` at the app call site).
 */
export class WorkerEngineClient {
  private worker: Worker | null = null;
  private ready = false;
  private nextRequestId = 1;
  private activeRequestId: number | null = null;
  private initPromise: Promise<void> | null = null;
  private events: EngineClientEvents;
  private status: EngineStatus = "idle";
  private resolveResult: ((r: AnalysisResult) => void) | null = null;
  private rejectResult: ((e: Error) => void) | null = null;
  private resultPromise: Promise<AnalysisResult> | null = null;
  private readonly workerUrl: URL | null;
  private readonly workerFactory: (() => Worker) | null;

  constructor(workerUrl: URL | (() => Worker), events: EngineClientEvents = {}) {
    this.workerUrl = workerUrl instanceof URL ? workerUrl : null;
    this.workerFactory = typeof workerUrl === "function" ? workerUrl : null;
    this.events = events;
  }

  private setStatus(status: EngineStatus): void {
    this.status = status;
    this.events.onStatus?.(status);
  }

  getStatus(): EngineStatus {
    return this.status;
  }

  /** Lazily create the worker and initialize WASM. Idempotent. */
  init(): Promise<void> {
    if (this.ready) return Promise.resolve();
    if (this.initPromise) return this.initPromise;
    this.setStatus("loading");
    this.initPromise = new Promise<void>((resolve, reject) => {
      try {
        this.worker = this.workerFactory
          ? this.workerFactory()
          : new Worker(this.workerUrl as URL, { type: "module" });
      } catch (err) {
        this.setStatus("error");
        const e = err instanceof Error ? err : new Error("failed to create worker");
        this.events.onError?.({ message: e.message, kind: "init" });
        reject(e);
        return;
      }
      this.worker.addEventListener("message", (event: MessageEvent<WorkerResponse>) => {
        const msg = event.data;
        switch (msg.type) {
          case "READY":
            this.ready = true;
            this.setStatus("ready");
            resolve();
            break;
          case "PROGRESS":
            if (msg.progress.requestId === this.activeRequestId) {
              this.events.onProgress?.(msg.progress);
            }
            break;
          case "RESULT":
            if (msg.result.requestId === this.activeRequestId) {
              this.activeRequestId = null;
              this.setStatus("ready");
              this.events.onResult?.(msg.result);
              this.resolveResult?.(msg.result);
              this.resolveResult = null;
              this.rejectResult = null;
              this.resultPromise = null;
            }
            break;
          case "ERROR": {
            // Only errors for the active request (or init-time null errors
            // while still loading) change status. A late/stale error must
            // not clobber a just-completed result back to "error".
            const isInitError = msg.requestId === null && this.status === "loading";
            const isActiveError =
              msg.requestId !== null && msg.requestId === this.activeRequestId;
            if (isInitError || isActiveError) {
              const wasActive = this.activeRequestId !== null;
              this.activeRequestId = null;
              this.setStatus("error");
              this.events.onError?.({ message: msg.message, kind: msg.kind });
              if (wasActive) {
                this.rejectResult?.(new Error(msg.message));
              }
              this.resolveResult = null;
              this.rejectResult = null;
              this.resultPromise = null;
            } else if (msg.requestId === null) {
              // Non-init null errors (e.g. validation): surface the message
              // without disturbing a healthy ready/analyzing state.
              this.events.onError?.({ message: msg.message, kind: msg.kind });
            }
            break;
          }
          case "FEN_OK":
            break;
        }
      });
      this.worker.addEventListener("error", (err: ErrorEvent) => {
        this.setStatus("error");
        this.events.onError?.({ message: err.message || "worker error", kind: "runtime" });
        reject(new Error(err.message || "worker error"));
      });
      const req: WorkerRequest = { type: "INIT" };
      this.worker.postMessage(req);
    });
    return this.initPromise;
  }

  /** Authoritatively apply UCI moves to a FEN in the worker (legal filter + SAN). */
  async applyMoves(
    fen: string,
    moves: readonly string[],
  ): Promise<{ ok: true; position: PositionView } | { ok: false; error: string }> {
    await this.init();
    return new Promise((resolve) => {
      const worker = this.worker;
      if (!worker) {
        resolve({ ok: false, error: "worker not started" });
        return;
      }
      const handler = (event: MessageEvent<WorkerResponse>): void => {
        const msg = event.data;
        if (msg.type === "POSITION") {
          worker.removeEventListener("message", handler);
          resolve({ ok: true, position: msg.position });
        } else if (msg.type === "ERROR" && msg.requestId === null) {
          worker.removeEventListener("message", handler);
          resolve({ ok: false, error: msg.message });
        }
      };
      worker.addEventListener("message", handler);
      const req: WorkerRequest = { type: "APPLY_MOVES", fen, moves: [...moves] };
      worker.postMessage(req);
    });
  }

  /** Parse + authoritatively replay PGN text (first game) in the worker. */
  async replayPgn(
    text: string,
  ): Promise<{ ok: true; replay: ReplayView } | { ok: false; error: string }> {
    await this.init();
    return new Promise((resolve) => {
      const worker = this.worker;
      if (!worker) {
        resolve({ ok: false, error: "worker not started" });
        return;
      }
      const handler = (event: MessageEvent<WorkerResponse>): void => {
        const msg = event.data;
        if (msg.type === "REPLAYED") {
          worker.removeEventListener("message", handler);
          resolve({ ok: true, replay: msg.replay });
        } else if (msg.type === "ERROR" && msg.requestId === null) {
          worker.removeEventListener("message", handler);
          resolve({ ok: false, error: msg.message });
        }
      };
      worker.addEventListener("message", handler);
      setTimeout(() => {
        worker.removeEventListener("message", handler);
        resolve({ ok: false, error: "PGN replay timed out" });
      }, 15000);
      const req: WorkerRequest = { type: "REPLAY_PGN", text };
      worker.postMessage(req);
    });
  }

  async validateFen(
    fen: string,
  ): Promise<{ ok: true; fen: string; legalMoves: number } | { ok: false; error: string }> {
    await this.init();
    return new Promise((resolve) => {
      const worker = this.worker;
      if (!worker) {
        resolve({ ok: false, error: "worker not started" });
        return;
      }
      const handler = (event: MessageEvent<WorkerResponse>): void => {
        const msg = event.data;
        if (msg.type === "FEN_OK") {
          worker.removeEventListener("message", handler);
          resolve({ ok: true, fen: msg.fen, legalMoves: msg.legalMoves });
        } else if (msg.type === "ERROR" && msg.requestId === null) {
          worker.removeEventListener("message", handler);
          resolve({ ok: false, error: msg.message });
        }
      };
      worker.addEventListener("message", handler);
      setTimeout(() => {
        worker.removeEventListener("message", handler);
        resolve({ ok: false, error: "FEN validation timed out" });
      }, 5000);
      const req: WorkerRequest = { type: "VALIDATE_FEN", fen };
      worker.postMessage(req);
    });
  }

  /** Start analysis; supersedes any running search (stale results dropped). */
  async analyze(params: {
    fen: Fen;
    maxDepth: number;
    maxNodes: number;
  }): Promise<AnalysisResult> {
    await this.init();
    if (this.activeRequestId !== null) {
      this.cancel();
    }
    const requestId = this.nextRequestId;
    this.nextRequestId += 1;
    this.activeRequestId = requestId;
    this.setStatus("analyzing");
    this.resultPromise = new Promise<AnalysisResult>((resolve, reject) => {
      this.resolveResult = resolve;
      this.rejectResult = reject;
    });
    const req: WorkerRequest = { type: "ANALYZE", requestId, params };
    this.worker?.postMessage(req);
    return this.resultPromise;
  }

  cancel(): void {
    if (this.activeRequestId === null || !this.worker) return;
    this.setStatus("stopping");
    const req: WorkerRequest = { type: "CANCEL", requestId: this.activeRequestId };
    this.worker.postMessage(req);
  }

  waitForResult(): Promise<AnalysisResult> | null {
    return this.resultPromise;
  }

  dispose(): void {
    this.worker?.terminate();
    this.worker = null;
    this.ready = false;
    this.initPromise = null;
    this.activeRequestId = null;
    this.resolveResult = null;
    this.rejectResult = null;
    this.resultPromise = null;
    this.setStatus("idle");
  }
}

/** Legacy M0/M1 placeholder, kept for compatibility tests. */
export class NotWiredEngineClient {
  private fail(): Promise<never> {
    return Promise.reject(new Error("engine client not wired (use WorkerEngineClient)"));
  }
  perft(_fen: Fen, _depth: number): Promise<number> {
    return this.fail();
  }
  legalMoves(_fen: Fen): Promise<readonly string[]> {
    return this.fail();
  }
  evaluate(_fen: Fen): Promise<number> {
    return this.fail();
  }
}
