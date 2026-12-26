/**
 * Evaluation perspective conversion (documented contract):
 * - Engine scores are centipawns from the SIDE-TO-MOVE perspective,
 *   material-only.
 * - The eval bar is WHITE-relative: whiteScore = score * (+1 if white
 *   to move else -1). Mate scores convert with the same sign flip.
 * - Bar fill: logistic-ish clamp via tanh: fill = 0.5 + 0.5*tanh(cp/400)
 *   for cp scores; mate scores saturate to 0.98 / 0.02 by sign.
 */

export function toWhiteScore(
  scoreCp: number,
  mateInMoves: number | null,
  sideToMove: "white" | "black",
): { cp: number; mate: number | null } {
  const sign = sideToMove === "white" ? 1 : -1;
  return {
    cp: scoreCp * sign,
    mate: mateInMoves === null ? null : mateInMoves * sign,
  };
}

/** White fill fraction in [0.02, 0.98]; never NaN. */
export function whiteFill(cp: number, mate: number | null): number {
  if (mate !== null) {
    return mate > 0 ? 0.98 : mate < 0 ? 0.02 : 0.5;
  }
  if (!Number.isFinite(cp)) return 0.5;
  const clamped = Math.max(-1500, Math.min(1500, cp));
  return 0.5 + 0.5 * Math.tanh(clamped / 400);
}

export function formatEval(cp: number, mate: number | null): string {
  if (mate !== null) return `mate ${mate > 0 ? "+" : ""}${mate}`;
  const pawns = (cp / 100).toFixed(2);
  return `${cp > 0 ? "+" : ""}${pawns}`;
}
