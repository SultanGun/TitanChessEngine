/**
 * Shared chess types for TITAN frontend packages.
 *
 * Square indexing mirrors the Rust core (`titan-core`):
 * `0 = a1`, `1 = b1`, ..., `63 = h8` (`file = sq % 8`, `rank = sq / 8`).
 */

export type Color = "white" | "black";

export type PieceKind = "pawn" | "knight" | "bishop" | "rook" | "queen" | "king";

export interface Piece {
  readonly color: Color;
  readonly kind: PieceKind;
}

/** Square index 0..63, a1 = 0. */
export type Square = number;

export type Fen = string;

export const START_FEN: Fen =
  "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

export function squareFile(sq: Square): number {
  return sq % 8;
}

export function squareRank(sq: Square): number {
  return Math.floor(sq / 8);
}

export function squareName(sq: Square): string {
  const file = String.fromCharCode("a".charCodeAt(0) + squareFile(sq));
  return `${file}${squareRank(sq) + 1}`;
}
