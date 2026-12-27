import { describe, expect, it } from "vitest";

import { DIFFICULTY_PROFILES, profileById, profileSearchParams } from "../src/lib/difficulty";

describe("difficulty profiles", () => {
  it("budgets strictly increase with level", () => {
    const [b, p, m, g] = DIFFICULTY_PROFILES;
    expect(b).toBeDefined(); expect(p).toBeDefined(); expect(m).toBeDefined(); expect(g).toBeDefined();
    expect(b!.depth).toBeLessThan(p!.depth);
    expect(p!.depth).toBeLessThan(m!.depth);
    expect(m!.depth).toBeLessThan(g!.depth);
    expect(b!.maxNodes).toBeLessThan(p!.maxNodes);
    expect(p!.maxNodes).toBeLessThan(m!.maxNodes);
  });

  it("labels every band as estimated/unverified", () => {
    for (const p of DIFFICULTY_PROFILES) {
      expect(p.targetBand).toContain("estimated");
      expect(p.targetBand).toContain("unverified");
    }
  });

  it("params stay within supported search limits", () => {
    for (const p of DIFFICULTY_PROFILES) {
      const s = profileSearchParams(p);
      expect(s.maxDepth).toBeGreaterThanOrEqual(1);
      expect(s.maxDepth).toBeLessThanOrEqual(126);
      expect(s.maxNodes).toBeGreaterThanOrEqual(0);
    }
    expect(profileById("master").id).toBe("master");
  });
});
