/**
 * Position synchronization manager (M7).
 *
 * Race safety: every accepted candidate gets a monotonically increasing
 * `revision` (source revision must strictly increase to be considered;
 * duplicates by FEN are dropped). Async validation results are applied
 * only if their revision is still the newest submitted revision —
 * a delayed validation can never overwrite a newer position.
 *
 * TS performs NO chess legality checks; validation is delegated to the
 * authoritative WASM core via the injected validator (= client
 * validateFen+applyMoves view builder in production, fake in tests).
 */

export type SyncStatus =
  | "idle"
  | "received"
  | "validating"
  | "validated"
  | "rejected";

export interface ValidatedPosition {
  readonly revision: number;
  readonly positionId: number;
  readonly fen: string;
  readonly sideToMove: "white" | "black";
}

export interface Validator {
  validate(fen: string): Promise<
    | { ok: true; fen: string; sideToMove: "white" | "black" }
    | { ok: false; error: string }
  >;
}

export interface SyncState {
  readonly status: SyncStatus;
  readonly currentFen: string | null;
  readonly positionId: number;
  readonly lastRevision: number;
  readonly error: string | null;
  readonly duplicatesDropped: number;
  readonly staleDropped: number;
  readonly rejected: number;
}

export type SyncListener = (state: SyncState) => void;

export class PositionSynchronizer {
  private validator: Validator;
  private listeners = new Set<SyncListener>();
  private state: SyncState = {
    status: "idle",
    currentFen: null,
    positionId: 0,
    lastRevision: 0,
    error: null,
    duplicatesDropped: 0,
    staleDropped: 0,
    rejected: 0,
  };
  private submittedRevision = 0;

  constructor(validator: Validator) {
    this.validator = validator;
  }

  subscribe(listener: SyncListener): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => {
      this.listeners.delete(listener);
    };
  }

  getState(): SyncState {
    return this.state;
  }

  private emit(patch: Partial<SyncState>): void {
    this.state = { ...this.state, ...patch };
    for (const l of [...this.listeners]) l(this.state);
  }

  /**
   * Submit a raw observed position. Returns the assigned positionId when
   * accepted for validation, otherwise null (duplicate/stale).
   */
  submit(revision: number, fen: string): number | null {
    if (revision <= this.state.lastRevision) {
      // Out-of-order or duplicate revision from source: drop.
      this.emit({ staleDropped: this.state.staleDropped + 1 });
      return null;
    }
    // Canonical dedup happens after validation (raw input may differ in
    // whitespace/field count from the canonical current FEN).
    this.submittedRevision = revision;
    this.emit({ status: "received", lastRevision: Math.max(revision, this.state.lastRevision), error: null });
    const prevPositionId = this.state.positionId;
    const positionId = prevPositionId + 1;
    this.emit({ status: "validating", positionId });
    void this.validator.validate(fen).then((r) => {
      if (revision !== this.submittedRevision) {
        // A newer position was submitted meanwhile: drop stale result.
        this.emit({ staleDropped: this.state.staleDropped + 1 });
        return;
      }
      if (!r.ok) {
        this.emit({
          status: "rejected",
          error: r.error,
          rejected: this.state.rejected + 1,
          positionId: this.state.positionId,
        });
        return;
      }
      if (r.fen === this.state.currentFen) {
        this.emit({
          status: "validated",
          positionId: prevPositionId,
          duplicatesDropped: this.state.duplicatesDropped + 1,
        });
        return;
      }
      this.emit({
        status: "validated",
        currentFen: r.fen,
        positionId,
        error: null,
      });
    });
    return positionId;
  }

  /** Reset to a validated empty state (next submit re-syncs). */
  reset(): void {
    this.submittedRevision = 0;
    this.state = {
      status: "idle",
      currentFen: null,
      positionId: 0,
      lastRevision: 0,
      error: null,
      duplicatesDropped: 0,
      staleDropped: 0,
      rejected: 0,
    };
    for (const l of [...this.listeners]) l(this.state);
  }
}
