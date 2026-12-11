import { describe, expect, it } from "vitest";

import { squareName, START_FEN } from "@titan/chess-types";
import { NotWiredEngineClient } from "@titan/engine-client";

describe("workspace scaffold", () => {
  it("exposes the start FEN and square naming", () => {
    expect(START_FEN).toContain("rnbqkbnr");
    expect(squareName(0)).toBe("a1");
    expect(squareName(28)).toBe("e4");
    expect(squareName(63)).toBe("h8");
  });

  it("engine client placeholder fails loudly until M2", async () => {
    const client = new NotWiredEngineClient();
    await expect(client.perft(START_FEN, 1)).rejects.toThrow(/not wired/i);
  });
});
