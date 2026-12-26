/**
 * Pure position-history model (no DOM, no engine calls).
 *
 * Invariants:
 * - `moves[i]` is the UCI move that produced `fens[i+1]` from `fens[i]`.
 * - `0 <= index <= moves.length`; current FEN = fens[index].
 * - Playing a move while index < moves.length truncates the future
 *   branch (standard undo-branch semantics).
 * - All mutations return new objects (immutable updates).
 */

export interface GameHistory {
  readonly rootFen: string;
  readonly fens: readonly string[];
  readonly moves: readonly string[];
  readonly index: number;
}

export function initialHistory(fen: string): GameHistory {
  return { rootFen: fen, fens: [fen], moves: [], index: 0 };
}

export function currentFen(h: GameHistory): string {
  return h.fens[h.index] ?? h.rootFen;
}

export function canUndo(h: GameHistory): boolean {
  return h.index > 0;
}

export function canRedo(h: GameHistory): boolean {
  return h.index < h.moves.length;
}

export function undo(h: GameHistory): GameHistory {
  if (!canUndo(h)) return h;
  return { ...h, index: h.index - 1 };
}

export function redo(h: GameHistory): GameHistory {
  if (!canRedo(h)) return h;
  return { ...h, index: h.index + 1 };
}

export function goTo(h: GameHistory, index: number): GameHistory {
  const clamped = Math.max(0, Math.min(h.moves.length, index));
  return clamped === h.index ? h : { ...h, index: clamped };
}

/** Append `uci` with its resulting FEN, discarding any future branch. */
export function playMove(h: GameHistory, uci: string, resultingFen: string): GameHistory {
  const moves = [...h.moves.slice(0, h.index), uci];
  const fens = [...h.fens.slice(0, h.index + 1), resultingFen];
  return { rootFen: h.rootFen, fens, moves, index: moves.length };
}

export function resetTo(fen: string): GameHistory {
  return initialHistory(fen);
}

/** UCI moves played from the root to reach the current index. */
export function movesToCurrent(h: GameHistory): readonly string[] {
  return h.moves.slice(0, h.index);
}
