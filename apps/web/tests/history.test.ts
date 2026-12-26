import { describe, expect, it } from "vitest";

import {
  canRedo,
  canUndo,
  currentFen,
  goTo,
  initialHistory,
  movesToCurrent,
  playMove,
  redo,
  undo,
} from "../src/lib/history";
import { formatEval, toWhiteScore, whiteFill } from "../src/lib/eval";
import { squareName } from "../src/components/board/Board";

const F0 = "start";
const F1 = "after-e4";
const F2 = "after-e5";
const F3 = "after-Nf3";

describe("history model", () => {
  it("plays, undos, redos", () => {
    let h = initialHistory(F0);
    expect(currentFen(h)).toBe(F0);
    expect(canUndo(h)).toBe(false);
    h = playMove(h, "e2e4", F1);
    h = playMove(h, "e7e5", F2);
    expect(h.index).toBe(2);
    expect(canUndo(h)).toBe(true);
    h = undo(h);
    expect(currentFen(h)).toBe(F1);
    expect(canRedo(h)).toBe(true);
    h = redo(h);
    expect(currentFen(h)).toBe(F2);
    expect(movesToCurrent(h)).toEqual(["e2e4", "e7e5"]);
  });

  it("branching discards future", () => {
    let h = initialHistory(F0);
    h = playMove(h, "e2e4", F1);
    h = playMove(h, "e7e5", F2);
    h = undo(h);
    h = playMove(h, "c7c5", F3);
    expect(h.moves).toEqual(["e2e4", "c7c5"]);
    expect(h.fens).toEqual([F0, F1, F3]);
    expect(canRedo(h)).toBe(false);
  });

  it("goTo clamps and navigates", () => {
    let h = initialHistory(F0);
    h = playMove(h, "e2e4", F1);
    h = playMove(h, "e7e5", F2);
    expect(goTo(h, 0).index).toBe(0);
    expect(goTo(h, 99).index).toBe(2);
    expect(goTo(h, -3).index).toBe(0);
  });

  it("is immutable", () => {
    const h = initialHistory(F0);
    const h2 = playMove(h, "e2e4", F1);
    expect(h.moves.length).toBe(0);
    expect(h2.moves.length).toBe(1);
    expect(h2).not.toBe(h);
  });
});

describe("evaluation conversion", () => {
  it("flips perspective for black to move", () => {
    expect(toWhiteScore(50, null, "white").cp).toBe(50);
    expect(toWhiteScore(50, null, "black").cp).toBe(-50);
    expect(toWhiteScore(0, 2, "black").mate).toBe(-2);
    expect(toWhiteScore(0, -3, "white").mate).toBe(-3);
  });

  it("whiteFill clamps and never NaNs", () => {
    expect(whiteFill(0, null)).toBeCloseTo(0.5);
    expect(whiteFill(1e9, null)).toBeLessThanOrEqual(1);
    expect(whiteFill(1e9, null)).toBeGreaterThan(0.99);
    expect(whiteFill(-1e9, null)).toBeGreaterThanOrEqual(0);
    expect(whiteFill(-1e9, null)).toBeLessThan(0.01);
    expect(whiteFill(NaN, null)).toBe(0.5);
    expect(whiteFill(0, 1)).toBe(0.98);
    expect(whiteFill(0, -1)).toBe(0.02);
    expect(whiteFill(0, 0)).toBe(0.5);
  });

  it("formats mate and pawns", () => {
    expect(formatEval(0, 2)).toBe("mate +2");
    expect(formatEval(150, null)).toBe("+1.50");
    expect(formatEval(-80, null)).toBe("-0.80");
  });
});

describe("square naming", () => {
  it("matches a1=0 convention", () => {
    expect(squareName(0)).toBe("a1");
    expect(squareName(28)).toBe("e4");
    expect(squareName(63)).toBe("h8");
  });
});
