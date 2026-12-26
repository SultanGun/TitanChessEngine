/**
 * Source-agnostic position observation interface (M7 sandbox).
 *
 * PRODUCT BOUNDARY: sources feed AUTHORIZED, controlled inputs only
 * (in-repo simulator). No external-site/automation adapters exist here,
 * and none may be added for live competitive games.
 *
 * A source emits raw FEN strings with a monotonically increasing
 * per-source revision. Validation/sync/scheduling live downstream.
 */

export interface PositionEvent {
  /** Per-source monotonically increasing revision (starts at 1). */
  readonly revision: number;
  /** Raw FEN text as observed (unvalidated). */
  readonly fen: string;
  /** Wall-clock observation time (ms since epoch). */
  readonly observedAt: number;
}

export type PositionListener = (event: PositionEvent) => void;

export interface PositionSource {
  start(): void;
  stop(): void;
  subscribe(listener: PositionListener): () => void;
  getCurrentPosition(): PositionEvent | null;
  dispose(): void;
}

/**
 * Controlled in-app simulator: owns a tiny game (startpos + played UCI
 * moves applied through the authoritative worker view supplied by the
 * host). The simulator itself never validates chess legality — callers
 * feed it candidate moves; the sync layer verifies via WASM before
 * anything becomes current. `pushFen` exists for tests/reset flows and
 * still flows through the same validation pipeline downstream.
 */
export class SimulatorSource implements PositionSource {
  private listeners = new Set<PositionListener>();
  private revision = 0;
  private current: PositionEvent | null = null;
  private running = false;
  private fen = "";

  constructor(initialFen: string) {
    this.fen = initialFen;
  }

  start(): void {
    this.running = true;
    this.emit(this.fen);
  }

  stop(): void {
    this.running = false;
  }

  subscribe(listener: PositionListener): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  getCurrentPosition(): PositionEvent | null {
    return this.current;
  }

  /** Simulator-side move/reset entry point (raw FEN to downstream sync). */
  setPosition(fen: string): void {
    this.fen = fen;
    if (this.running) this.emit(fen);
  }

  private emit(fen: string): void {
    this.revision += 1;
    this.current = { revision: this.revision, fen, observedAt: Date.now() };
    for (const l of [...this.listeners]) l(this.current);
  }

  dispose(): void {
    this.stop();
    this.listeners.clear();
  }
}
