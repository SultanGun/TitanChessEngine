import type { Fen } from "@titan/chess-types";

/**
 * Boundary between the web app and the Rust/WASM engine.
 *
 * M0/M1: only the interface exists. The WASM bindings + worker transport are
 * M2 work (see `docs/roadmap.md`); `NotWiredEngineClient` makes that explicit
 * instead of silently pretending to work.
 */
export interface EngineClient {
  /** Count leaf nodes of the legal-move tree from `fen` at `depth` (perft). */
  perft(fen: Fen, depth: number): Promise<number>;
  /** Legal moves from `fen` in UCI notation (e.g. "e2e4"). */
  legalMoves(fen: Fen): Promise<readonly string[]>;
  /** Static evaluation in centipawns, White perspective. */
  evaluate(fen: Fen): Promise<number>;
}

/** Placeholder used until the M2 worker/WASM wiring lands. */
export class NotWiredEngineClient implements EngineClient {
  private fail(): Promise<never> {
    return Promise.reject(new Error("engine client not wired until M2"));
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
