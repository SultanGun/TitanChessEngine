/**
 * Analysis scheduler (M7): debounces validated positions, cancels
 * obsolete searches, rejects stale progress/results, recovers from
 * worker failure by recreating the client via the factory.
 *
 * Cancellation honesty: the underlying WASM search is synchronous per
 * depth slice, so cancel latency ≤ one depth slice (M4 design). The
 * scheduler never claims instant cancellation; status shows "stopping".
 */

import type {
  AnalysisProgress,
  AnalysisResult,
  EngineStatus,
  WorkerEngineClient,
} from "@titan/engine-client";
import type { SyncState } from "./synchronizer";

export type SchedulerPhase =
  | "idle"
  | "pending"
  | "running"
  | "stopping"
  | "completed"
  | "failed"
  | "paused";

export interface SchedulerMetrics {
  readonly validationsToSearchStartMs: number | null;
  readonly searchMs: number | null;
  readonly cancelLatencyMs: number | null;
  readonly duplicateRequests: number;
  readonly staleRejected: number;
  readonly searchesStarted: number;
}

export interface SchedulerSnapshot {
  readonly phase: SchedulerPhase;
  readonly positionId: number | null;
  readonly fen: string | null;
  readonly result: AnalysisResult | null;
  readonly progress: AnalysisProgress | null;
  readonly error: string | null;
  readonly metrics: SchedulerMetrics;
}

export type SchedulerListener = (snapshot: SchedulerSnapshot) => void;

export interface SchedulerDeps {
  /** Creates (or returns) a ready engine client; used for recovery. */
  readonly makeClient: () => Promise<WorkerEngineClient>;
  readonly debounceMs?: number;
  readonly clock?: () => number;
}

export class AnalysisScheduler {
  private deps: SchedulerDeps;
  private client: WorkerEngineClient | null = null;
  private listeners = new Set<SchedulerListener>();
  private timer: ReturnType<typeof setTimeout> | null = null;
  private paused = false;
  private pending: { fen: string; positionId: number; validatedAt: number } | null = null;
  private runningPositionId: number | null = null;
  private cancelRequestedAt: number | null = null;
  private duplicates = 0;
  private stale = 0;
  private searchesStarted = 0;
  private snapshot: SchedulerSnapshot = {
    phase: "idle",
    positionId: null,
    fen: null,
    result: null,
    progress: null,
    error: null,
    metrics: {
      validationsToSearchStartMs: null,
      searchMs: null,
      cancelLatencyMs: null,
      duplicateRequests: 0,
      staleRejected: 0,
      searchesStarted: 0,
    },
  };

  constructor(deps: SchedulerDeps) {
    this.deps = deps;
  }

  private now(): number {
    return this.deps.clock ? this.deps.clock() : Date.now();
  }

  subscribe(listener: SchedulerListener): () => void {
    this.listeners.add(listener);
    listener(this.snapshot);
    return () => {
      this.listeners.delete(listener);
    };
  }

  getSnapshot(): SchedulerSnapshot {
    return this.snapshot;
  }

  private emit(patch: Omit<Partial<SchedulerSnapshot>, "metrics"> & { metrics?: Partial<SchedulerMetrics> }): void {
    const { metrics, ...rest } = patch;
    this.snapshot = { ...this.snapshot, ...rest, metrics: { ...this.snapshot.metrics, ...(metrics ?? {}) } };
    for (const l of [...this.listeners]) l(this.snapshot);
  }

  /** Feed a synchronizer state emission; acts only on fresh validations. */
  onSync(state: SyncState): void {
    if (state.status !== "validated" || state.currentFen === null) return;
    if (state.positionId === this.snapshot.positionId && this.snapshot.phase !== "idle") {
      this.duplicates += 1;
      this.emit({ metrics: { duplicateRequests: this.duplicates } });
      return;
    }
    this.pending = { fen: state.currentFen, positionId: state.positionId, validatedAt: this.now() };
    this.emit({ phase: this.paused ? "paused" : "pending", positionId: state.positionId, fen: state.currentFen, result: null, progress: null, error: null });
    this.schedule();
  }

  private schedule(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    const delay = this.deps.debounceMs ?? 150;
    this.timer = setTimeout(() => {
      this.timer = null;
      void this.runPending();
    }, delay);
  }

  pause(): void {
    this.paused = true;
    if (this.timer !== null) { clearTimeout(this.timer); this.timer = null; }
    this.emit({ phase: this.runningPositionId !== null ? "running" : "paused" });
  }

  resume(): void {
    this.paused = false;
    if (this.pending) {
      this.emit({ phase: "pending" });
      this.schedule();
    } else if (this.snapshot.phase === "paused") {
      this.emit({ phase: "idle" });
    }
  }

  stop(): void {
    this.paused = true;
    if (this.timer !== null) { clearTimeout(this.timer); this.timer = null; }
    this.requestCancel();
  }

  private requestCancel(): void {
    if (this.runningPositionId !== null) {
      this.cancelRequestedAt = this.now();
      this.client?.cancel();
      this.emit({ phase: "stopping" });
    }
  }

  private async runPending(): Promise<void> {
    const job = this.pending;
    if (!job || this.paused) return;
    this.pending = null;
    // Cancel any previous search first (stale results dropped by id).
    if (this.runningPositionId !== null) this.requestCancel();
    let client: WorkerEngineClient;
    try {
      client = this.client ?? (await this.deps.makeClient());
      this.client = client;
      await client.init();
    } catch (e) {
      this.emit({ phase: "failed", error: e instanceof Error ? e.message : "engine init failed" });
      return;
    }
    const startedAt = this.now();
    this.runningPositionId = job.positionId;
    this.searchesStarted += 1;
    this.emit({
      phase: "running",
      metrics: {
        validationsToSearchStartMs: startedAt - job.validatedAt,
        searchesStarted: this.searchesStarted,
      },
    });
    try {
      const result = await client.analyze({ fen: job.fen, maxDepth: 4, maxNodes: 0 });
      const finishedAt = this.now();
      if (this.runningPositionId !== job.positionId) {
        this.stale += 1;
        this.emit({ metrics: { staleRejected: this.stale } });
        return;
      }
      this.runningPositionId = null;
      const cancelLatency = this.cancelRequestedAt !== null ? finishedAt - this.cancelRequestedAt : null;
      this.cancelRequestedAt = null;
      this.emit({
        phase: result.cancelled ? "completed" : "completed",
        result,
        error: null,
        metrics: { searchMs: finishedAt - startedAt, cancelLatencyMs: cancelLatency },
      });
    } catch (e) {
      // Worker failure recovery: drop client, recreate on next job.
      this.client?.dispose();
      this.client = null;
      this.runningPositionId = null;
      this.emit({ phase: "failed", error: e instanceof Error ? e.message : "analysis failed" });
    }
  }

  dispose(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.requestCancel();
    this.client?.dispose();
    this.client = null;
    this.listeners.clear();
  }
}

export type { EngineStatus };
