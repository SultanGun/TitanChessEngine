/**
 * Typed worker message contract (shared by worker + client; no DOM APIs).
 *
 * Cancellation model (honest): WASM search in a worker is synchronous, so
 * `CANCEL` cannot interrupt a running depth slice. The worker therefore
 * executes analysis as bounded per-depth steps (`analyze_step` in WASM)
 * and checks for CANCEL between depths. Worst-case cancel latency =
 * duration of one depth slice. Superseded results are dropped by
 * monotonically increasing `requestId` on both sides.
 */

export interface AnalyzeParams {
  readonly fen: string;
  /** 0 = uncapped nodes. */
  readonly maxDepth: number;
  readonly maxNodes: number;
}

export type WorkerRequest =
  | { readonly type: "INIT" }
  | { readonly type: "VALIDATE_FEN"; readonly fen: string }
  | { readonly type: "APPLY_MOVES"; readonly fen: string; readonly moves: readonly string[] }
  | { readonly type: "REPLAY_PGN"; readonly text: string }
  | { readonly type: "ANALYZE"; readonly requestId: number; readonly params: AnalyzeParams }
  | { readonly type: "CANCEL"; readonly requestId: number };

export interface AnalysisProgress {
  readonly requestId: number;
  readonly depth: number;
  readonly scoreCp: number;
  readonly mateInMoves: number | null;
  readonly bestMove: string | null;
  readonly principalVariation: readonly string[];
  readonly nodes: number;
  readonly qnodes: number;
  readonly elapsedMs: number;
  readonly nps: number;
}

export interface AnalysisResult extends AnalysisProgress {
  readonly completedDepth: number;
  readonly cancelled: boolean;
}

export interface PositionView {
  readonly fen: string;
  readonly sideToMove: "white" | "black";
  readonly inCheck: boolean;
  readonly isCheckmate: boolean;
  readonly isStalemate: boolean;
  readonly legalMoves: readonly string[];
  readonly sanMoves: readonly string[];
  /** 64 entries a1..h8: FEN piece char or "". */
  readonly board: readonly string[];
}

export interface ReplayStepView {
  readonly san: string;
  readonly uci: string;
  readonly fenAfter: string;
  readonly comment: string | null;
  readonly nags: readonly number[];
}

export interface ReplayView {
  readonly headers: Record<string, string>;
  readonly result: string;
  readonly startFen: string;
  readonly fens: readonly string[];
  readonly steps: readonly ReplayStepView[];
  readonly isCheckmate: boolean;
  readonly isStalemate: boolean;
  readonly raw: string;
  readonly variations: readonly string[];
}

export type WorkerResponse =
  | { readonly type: "READY" }
  | { readonly type: "REPLAYED"; readonly replay: ReplayView }
  | { readonly type: "FEN_OK"; readonly fen: string; readonly legalMoves: number }
  | { readonly type: "POSITION"; readonly position: PositionView }
  | { readonly type: "PROGRESS"; readonly progress: AnalysisProgress }
  | { readonly type: "RESULT"; readonly result: AnalysisResult }
  | { readonly type: "ERROR"; readonly requestId: number | null; readonly message: string; readonly kind: string };

export function isWorkerRequest(value: unknown): value is WorkerRequest {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Record<string, unknown>;
  switch (v["type"]) {
    case "INIT":
      return true;
    case "VALIDATE_FEN":
      return typeof v["fen"] === "string";
    case "APPLY_MOVES":
      return (
        typeof v["fen"] === "string" &&
        Array.isArray(v["moves"]) &&
        (v["moves"] as unknown[]).every((m) => typeof m === "string")
      );
    case "REPLAY_PGN":
      return typeof v["text"] === "string";
    case "ANALYZE":
      return (
        typeof v["requestId"] === "number" &&
        typeof v["params"] === "object" &&
        v["params"] !== null &&
        typeof (v["params"] as Record<string, unknown>)["fen"] === "string"
      );
    case "CANCEL":
      return typeof v["requestId"] === "number";
    default:
      return false;
  }
}
