/**
 * Difficulty profiles (M11) — mapped ONLY from supported search limits
 * (depth / nodes / movetime). Target Elo bands in the UI are aspirational
 * labels, explicitly estimated/unverified until calibration exists.
 * No chess logic lives here.
 */

export type DifficultyId = "beginner" | "pro" | "master" | "grandmaster";

export interface DifficultyProfile {
  readonly id: DifficultyId;
  readonly label: string;
  /** Aspirational display band — NOT a measured rating. */
  readonly targetBand: string;
  readonly depth: number;
  readonly maxNodes: number;
  readonly maxTimeMs: number | null;
}

export const DIFFICULTY_PROFILES: readonly DifficultyProfile[] = [
  {
    id: "beginner",
    label: "Beginner",
    targetBand: "~800–1000 (estimated, unverified)",
    depth: 1,
    maxNodes: 2_000,
    maxTimeMs: 300,
  },
  {
    id: "pro",
    label: "Pro",
    targetBand: "~1400–1600 (estimated, unverified)",
    depth: 3,
    maxNodes: 60_000,
    maxTimeMs: 1_500,
  },
  {
    id: "master",
    label: "Master",
    targetBand: "~2000–2200 (estimated, unverified)",
    depth: 5,
    maxNodes: 800_000,
    maxTimeMs: 4_000,
  },
  {
    id: "grandmaster",
    label: "Grandmaster",
    targetBand: "2500+ (estimated, unverified)",
    depth: 7,
    maxNodes: 0,
    maxTimeMs: 10_000,
  },
];

export function profileById(id: DifficultyId): DifficultyProfile {
  return DIFFICULTY_PROFILES.find((p) => p.id === id) ?? DIFFICULTY_PROFILES[1]!;
}

/** Dedicated search params for one engine move (node count for the client API). */
export function profileSearchParams(p: DifficultyProfile): { maxDepth: number; maxNodes: number } {
  return { maxDepth: p.depth, maxNodes: p.maxNodes };
}
