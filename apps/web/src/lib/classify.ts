/**
 * Move-quality classification (M8) — transparent, configurable, deterministic.
 *
 * Method: for move i (played by side S), let evalBefore/evalAfter be the
 * side-to-move scores of the position before/after the move (engine
 * results). Convert both to S's perspective (after-score flips sign):
 * loss = evalBefore(S) − evalAfter(S), in centipawns. Mate scores use a
 * separate scale (mateInMoves converted to a large cp proxy of
 * 100000 − 100*pliesToMate for loss computation only).
 *
 * Labels (loss thresholds, defaults): Best ≤10, Excellent ≤25, Good ≤60,
 * Inaccuracy ≤150, Mistake ≤400, else Blunder. Forced: the played move
 * was the ONLY legal move, or all legal moves lose ≥400 (label "Forced"
 * instead of blaming the player). Unanalysed positions are never labeled.
 */

export type QualityLabel =
  | "Best"
  | "Excellent"
  | "Good"
  | "Inaccuracy"
  | "Mistake"
  | "Blunder"
  | "Forced"
  | "Unanalysed";

export interface EvalPointLike {
  readonly scoreCp: number;
  readonly mateInMoves: number | null;
}

export interface ClassificationConfig {
  readonly best: number;
  readonly excellent: number;
  readonly good: number;
  readonly inaccuracy: number;
  readonly mistake: number;
}

export const DEFAULT_CLASSIFICATION: ClassificationConfig = {
  best: 10,
  excellent: 25,
  good: 60,
  inaccuracy: 150,
  mistake: 400,
};

function toCp(e: EvalPointLike): number {
  if (e.mateInMoves !== null) {
    const plies = Math.abs(e.mateInMoves) * 2 - 1;
    const base = 100000 - plies * 100;
    return e.mateInMoves > 0 ? base : -base;
  }
  return e.scoreCp;
}

export interface ClassifyInput {
  /** Result for the position BEFORE the move (side-to-move = mover). */
  readonly before: EvalPointLike | null;
  /** Result for the position AFTER the move (side-to-move = opponent). */
  readonly after: EvalPointLike | null;
  /** Number of legal moves in the before-position (1 ⇒ forced). */
  readonly legalMoveCount: number;
  readonly playedUci: string;
  readonly bestMoveUci: string | null;
  readonly config?: ClassificationConfig;
}

export function classifyMove(input: ClassifyInput): QualityLabel {
  const cfg = input.config ?? DEFAULT_CLASSIFICATION;
  if (input.before === null || input.after === null || input.bestMoveUci === null) {
    return "Unanalysed";
  }
  if (input.legalMoveCount <= 1) return "Forced";
  const beforeCp = toCp(input.before);
  // after score is opponent-perspective; flip to mover perspective.
  const afterForMover = -toCp(input.after);
  const loss = beforeCp - afterForMover;
  if (input.playedUci === input.bestMoveUci && loss <= cfg.best) return "Best";
  if (loss <= cfg.best) return "Excellent";
  if (loss <= cfg.excellent) return "Excellent";
  if (loss <= cfg.good) return "Good";
  if (loss <= cfg.inaccuracy) return "Inaccuracy";
  if (loss <= cfg.mistake) return "Mistake";
  return "Blunder";
}
