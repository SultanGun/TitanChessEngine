/**
 * Versioned local persistence (M9). Single key, capped arrays, corruption
 * → defaults (never throws to callers). Uses chrome.storage.local inside
 * the extension; localStorage fallback for plain-web contexts/tests.
 */

export const STORAGE_KEY = "titan.ext.v1";
export const SCHEMA_VERSION = 1;

export interface ExtensionSettings {
  readonly depth: number;
  readonly maxNodes: number;
  readonly orientation: "white" | "black";
}

export interface ExtState {
  readonly schema: number;
  readonly settings: ExtensionSettings;
  readonly savedPositions: readonly string[];
  readonly recentGames: readonly { white: string; black: string; result: string; importedAt: number }[];
}

export const DEFAULT_STATE: ExtState = {
  schema: SCHEMA_VERSION,
  settings: { depth: 4, maxNodes: 0, orientation: "white" },
  savedPositions: [],
  recentGames: [],
};

interface StorageLike {
  get(key: string): Promise<Record<string, unknown>>;
  set(items: Record<string, unknown>): Promise<void>;
}

function chromeStorage(): StorageLike | null {
  const g = globalThis as unknown as { chrome?: { storage?: { local?: StorageLike } } };
  return g.chrome?.storage?.local ?? null;
}

async function readRaw(): Promise<unknown> {
  const cs = chromeStorage();
  if (cs) {
    const got = await cs.get(STORAGE_KEY);
    return got[STORAGE_KEY];
  }
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw === null ? undefined : (JSON.parse(raw) as unknown);
  } catch {
    return undefined;
  }
}

async function writeRaw(value: ExtState): Promise<void> {
  const cs = chromeStorage();
  if (cs) {
    await cs.set({ [STORAGE_KEY]: value });
    return;
  }
  localStorage.setItem(STORAGE_KEY, JSON.stringify(value));
}

/** Validate/normalize any stored payload; corrupt → defaults. Never throws. */
export function normalizeState(raw: unknown): ExtState {
  if (typeof raw !== "object" || raw === null) return DEFAULT_STATE;
  const r = raw as Record<string, unknown>;
  if (r["schema"] !== SCHEMA_VERSION) return DEFAULT_STATE;
  const s = (typeof r["settings"] === "object" && r["settings"] !== null ? r["settings"] : {}) as Record<string, unknown>;
  const depth = typeof s["depth"] === "number" && s["depth"] >= 1 && s["depth"] <= 12 ? s["depth"] : DEFAULT_STATE.settings.depth;
  const maxNodes = typeof s["maxNodes"] === "number" && s["maxNodes"] >= 0 ? s["maxNodes"] : 0;
  const orientation = s["orientation"] === "black" ? "black" : "white";
  const saved = Array.isArray(r["savedPositions"])
    ? (r["savedPositions"] as unknown[]).filter((x): x is string => typeof x === "string").slice(0, 50)
    : [];
  const recentRaw = Array.isArray(r["recentGames"]) ? (r["recentGames"] as unknown[]) : [];
  const recent = recentRaw
    .filter((x): x is Record<string, unknown> => typeof x === "object" && x !== null)
    .slice(0, 20)
    .map((x) => ({
      white: typeof x["white"] === "string" ? x["white"] : "?",
      black: typeof x["black"] === "string" ? x["black"] : "?",
      result: typeof x["result"] === "string" ? x["result"] : "*",
      importedAt: typeof x["importedAt"] === "number" ? x["importedAt"] : 0,
    }));
  return {
    schema: SCHEMA_VERSION,
    settings: { depth, maxNodes, orientation },
    savedPositions: saved,
    recentGames: recent,
  };
}

export async function loadState(): Promise<ExtState> {
  try {
    return normalizeState(await readRaw());
  } catch {
    return DEFAULT_STATE;
  }
}

export async function saveState(patch: Partial<ExtState>): Promise<ExtState> {
  const current = await loadState();
  const next: ExtState = {
    schema: SCHEMA_VERSION,
    settings: patch.settings ?? current.settings,
    savedPositions: (patch.savedPositions ?? current.savedPositions).slice(0, 50),
    recentGames: (patch.recentGames ?? current.recentGames).slice(0, 20),
  };
  try {
    await writeRaw(next);
  } catch {
    // Quota/corruption on write: surface as silently-kept in-memory
    // state fallback by returning the merged state; callers keep working.
  }
  return next;
}

export async function addRecentGame(g: { white: string; black: string; result: string }): Promise<ExtState> {
  const cur = await loadState();
  return saveState({
    recentGames: [{ ...g, importedAt: Date.now() }, ...cur.recentGames].slice(0, 20),
  });
}

export async function addSavedPosition(fen: string): Promise<ExtState> {
  const cur = await loadState();
  if (cur.savedPositions.includes(fen)) return cur;
  return saveState({ savedPositions: [fen, ...cur.savedPositions].slice(0, 50) });
}
