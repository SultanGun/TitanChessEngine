/**
 * Game-wide analysis pipeline (M8): bounded sequential queue over the
 * replayed FEN list. One position at a time through the worker client;
 * pause/resume/cancel supported; results keyed by stable index
 * (positionId = ply index). Identical (fen, depth, nodes) pairs are
 * analyzed once (cache). Terminal positions (mate/stalemate roots) are
 * scored without search (bestMove null) exactly like the engine.
 */

import type { AnalysisResult, WorkerEngineClient } from "@titan/engine-client";

export type GameAnalysisPhase = "idle" | "running" | "paused" | "done" | "cancelled" | "failed";

export interface GameAnalysisSnapshot {
  readonly phase: GameAnalysisPhase;
  readonly done: number;
  readonly total: number;
  readonly results: ReadonlyMap<number, AnalysisResult>;
  readonly error: string | null;
}

export interface GameAnalysisOptions {
  readonly depth: number;
  readonly maxNodes: number;
}

export class GameAnalysisRunner {
  private client: () => Promise<WorkerEngineClient>;
  private listeners = new Set<(s: GameAnalysisSnapshot) => void>();
  private snapshot: GameAnalysisSnapshot = {
    phase: "idle", done: 0, total: 0, results: new Map(), error: null,
  };
  private cancelled = false;
  private paused = false;
  private resumeWaiters: Array<() => void> = [];
  private cache = new Map<string, AnalysisResult>();

  constructor(makeClient: () => Promise<WorkerEngineClient>) {
    this.client = makeClient;
  }

  subscribe(l: (s: GameAnalysisSnapshot) => void): () => void {
    this.listeners.add(l);
    l(this.snapshot);
    return () => { this.listeners.delete(l); };
  }

  getSnapshot(): GameAnalysisSnapshot {
    return this.snapshot;
  }

  private emit(patch: Partial<GameAnalysisSnapshot>): void {
    this.snapshot = { ...this.snapshot, ...patch };
    for (const l of [...this.listeners]) l(this.snapshot);
  }

  pause(): void {
    this.paused = true;
    if (this.snapshot.phase === "running") this.emit({ phase: "paused" });
  }

  resume(): void {
    this.paused = false;
    const waiters = this.resumeWaiters.splice(0);
    for (const w of waiters) w();
    if (this.snapshot.phase === "paused") this.emit({ phase: "running" });
  }

  cancel(): void {
    this.cancelled = true;
    const waiters = this.resumeWaiters.splice(0);
    for (const w of waiters) w();
  }

  private async waitIfPaused(): Promise<void> {
    while (this.paused && !this.cancelled) {
      await new Promise<void>((r) => this.resumeWaiters.push(r));
    }
  }

  async run(fens: readonly string[], opts: GameAnalysisOptions): Promise<void> {
    this.cancelled = false;
    const results = new Map<number, AnalysisResult>();
    this.emit({ phase: "running", done: 0, total: fens.length, results, error: null });
    let client: WorkerEngineClient;
    try {
      client = await this.client();
      await client.init();
    } catch (e) {
      this.emit({ phase: "failed", error: e instanceof Error ? e.message : "engine init failed" });
      return;
    }
    for (let i = 0; i < fens.length; i++) {
      if (this.cancelled) {
        this.emit({ phase: "cancelled" });
        return;
      }
      await this.waitIfPaused();
      if (this.cancelled) {
        this.emit({ phase: "cancelled" });
        return;
      }
      const fen = fens[i] ?? "";
      const key = `${fen}|${opts.depth}|${opts.maxNodes}`;
      let result = this.cache.get(key);
      if (!result) {
        try {
          result = await client.analyze({ fen, maxDepth: opts.depth, maxNodes: opts.maxNodes });
        } catch (e) {
          this.emit({ phase: "failed", error: e instanceof Error ? e.message : "analysis failed" });
          return;
        }
        this.cache.set(key, result);
      }
      results.set(i, result);
      this.emit({ done: i + 1, results: new Map(results) });
    }
    this.emit({ phase: "done" });
  }
}
