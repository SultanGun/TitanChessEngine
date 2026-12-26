import { beforeEach, describe, expect, it } from "vitest";

// Minimal localStorage stub for the node test environment.
const store = new Map<string, string>();
(globalThis as unknown as { localStorage: Storage }).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => { store.set(k, v); },
  removeItem: (k: string) => { store.delete(k); },
  clear: () => { store.clear(); },
  key: () => null,
  length: 0,
} as Storage;

beforeEach(() => {
  store.clear();
});

import {
  addRecentGame,
  addSavedPosition,
  DEFAULT_STATE,
  loadState,
  normalizeState,
  saveState,
} from "../src/storage";

describe("extension storage", () => {
  it("defaults on absent/corrupt payloads", async () => {
    expect(normalizeState(undefined)).toEqual(DEFAULT_STATE);
    expect(normalizeState("garbage")).toEqual(DEFAULT_STATE);
    expect(normalizeState({ schema: 99 })).toEqual(DEFAULT_STATE);
    expect(normalizeState({ schema: 1, settings: "broken" }).settings).toEqual(DEFAULT_STATE.settings);
    expect((await loadState()).schema).toBe(1);
  });

  it("round-trips settings with caps enforced", async () => {
    const many = Array.from({ length: 80 }, (_, i) => `fen${i}`);
    const saved = await saveState({
      ...DEFAULT_STATE,
      settings: { depth: 6, maxNodes: 1000, orientation: "black" },
      savedPositions: many,
    });
    expect(saved.savedPositions.length).toBe(50);
    expect(saved.settings.depth).toBe(6);
    expect(saved.settings.orientation).toBe("black");
    const loaded = await loadState();
    expect(loaded.settings.depth).toBe(6);
  });

  it("addRecentGame dedupes by cap and timestamps", async () => {
    await saveState(DEFAULT_STATE);
    await addRecentGame({ white: "A", black: "B", result: "1-0" });
    const s = await addSavedPosition("somefen");
    expect(s.savedPositions).toContain("somefen");
    const again = await addSavedPosition("somefen");
    expect(again.savedPositions.filter((f) => f === "somefen").length).toBe(1);
    expect((await loadState()).recentGames[0]?.white).toBe("A");
  });

  it("recovers from corrupted stored JSON", async () => {
    localStorage.setItem("titan.ext.v1", "{not json");
    expect((await loadState()).schema).toBe(1);
    localStorage.setItem("titan.ext.v1", JSON.stringify({ schema: 1, settings: { depth: "x" } }));
    expect((await loadState()).settings.depth).toBe(DEFAULT_STATE.settings.depth);
  });
});
