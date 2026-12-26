import { describe, expect, it } from "vitest";

import { classifyMove } from "../src/lib/classify";

const base = { legalMoveCount: 20, playedUci: "e2e4", bestMoveUci: "e2e4" };

describe("classifyMove", () => {
  it("white best move", () => {
    expect(classifyMove({ ...base, before: { scoreCp: 20, mateInMoves: null }, after: { scoreCp: -25, mateInMoves: null } })).toBe("Best");
  });

  it("white blunder (queen hangs): loss perspective flips correctly", () => {
    // Before: white +20. After blunder, black to move is +900 (black winning).
    expect(classifyMove({ ...base, playedUci: "d1h5", before: { scoreCp: 20, mateInMoves: null }, after: { scoreCp: 900, mateInMoves: null } })).toBe("Blunder");
  });

  it("black mistake sign handling", () => {
    // Black to move, before=-30 for black (i.e. white better by 30);
    // after black's bad move white is +400, so black perspective after = -400.
    expect(classifyMove({
      legalMoveCount: 20, playedUci: "g8f6", bestMoveUci: "d7d5",
      before: { scoreCp: -30, mateInMoves: null },
      after: { scoreCp: 400, mateInMoves: null },
    })).toBe("Mistake");
  });

  it("forced when only one legal move", () => {
    expect(classifyMove({ ...base, legalMoveCount: 1, before: { scoreCp: 0, mateInMoves: null }, after: { scoreCp: 800, mateInMoves: null } })).toBe("Forced");
  });

  it("unanalysed when evidence missing", () => {
    expect(classifyMove({ ...base, before: null, after: { scoreCp: 0, mateInMoves: null } })).toBe("Unanalysed");
    expect(classifyMove({ ...base, before: { scoreCp: 0, mateInMoves: null }, after: null })).toBe("Unanalysed");
    expect(classifyMove({ ...base, bestMoveUci: null, before: { scoreCp: 0, mateInMoves: null }, after: { scoreCp: 0, mateInMoves: null } })).toBe("Unanalysed");
  });

  it("mate transitions", () => {
    // Before: mover mates in 1. After other move: opponent mates in 2.
    expect(classifyMove({
      ...base, playedUci: "a1a2", bestMoveUci: "a1a8",
      before: { scoreCp: 0, mateInMoves: 1 },
      after: { scoreCp: 0, mateInMoves: 2 },
    })).toBe("Blunder");
    // Delivering mate is Best.
    expect(classifyMove({
      ...base, playedUci: "a1a8", bestMoveUci: "a1a8",
      before: { scoreCp: 0, mateInMoves: 1 },
      after: { scoreCp: 0, mateInMoves: -1 },
    })).toBe("Best");
  });

  it("threshold boundaries", () => {
    const at = (loss: number) => classifyMove({
      ...base, playedUci: "x",
      before: { scoreCp: loss, mateInMoves: null },
      after: { scoreCp: 0, mateInMoves: null },
    });
    expect(at(10)).toBe("Excellent");
    expect(at(26)).toBe("Good");
    expect(at(61)).toBe("Inaccuracy");
    expect(at(151)).toBe("Mistake");
    expect(at(401)).toBe("Blunder");
  });
});
