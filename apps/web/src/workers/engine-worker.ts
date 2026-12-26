/**
 * Engine Web Worker: loads WASM, runs chunked per-depth analysis.
 *
 * Chunking: one `analyze_step` call per depth on the worker thread.
 * Between depths the worker yields to the event loop (setTimeout 0 when
 * available) so CANCEL messages are processed; stale requestIds are
 * dropped. Cancel latency ≤ one depth slice (documented in protocol.ts).
 */
import init, { analyze_step, apply_moves, replay_pgn, validate_fen } from "./wasm/titan_wasm.js";
import {
  isWorkerRequest,
  type WorkerRequest,
  type WorkerResponse,
} from "./protocol";

interface WasmOutcome {
  ok: boolean;
  error?: string;
  error_kind?: string;
  fen?: string;
  best_move?: string | null;
  score_cp?: number;
  mate_in_moves?: number | null;
  completed_depth?: number;
  principal_variation?: string[];
  nodes?: number;
  qnodes?: number;
  elapsed_ms?: number;
  nps?: number;
}

let ready = false;
let activeRequestId: number | null = null;
let cancelRequested = false;

const ctx = self as unknown as {
  postMessage(message: WorkerResponse): void;
  addEventListener(type: "message", listener: (e: MessageEvent<unknown>) => void): void;
};

function post(msg: WorkerResponse): void {
  ctx.postMessage(msg);
}

async function handleAnalyze(requestId: number, params: { fen: string; maxDepth: number; maxNodes: number }): Promise<void> {
  activeRequestId = requestId;
  cancelRequested = false;
  const maxDepth = Math.max(1, params.maxDepth);
  let lastFen = params.fen;
  let outcome: WasmOutcome | null = null;

  for (let depth = 1; depth <= maxDepth; depth += 1) {
    // Cooperative yield: lets CANCEL (and other messages) be processed.
    await new Promise((resolve) => setTimeout(resolve, 0));
    if (cancelRequested || activeRequestId !== requestId) {
      break;
    }
    const raw = analyze_step(params.fen, depth, BigInt(params.maxNodes)) as string;
    outcome = JSON.parse(raw) as WasmOutcome;
    if (!outcome.ok) {
      post({ type: "ERROR", requestId, message: outcome.error ?? "analysis failed", kind: outcome.error_kind ?? "error" });
      activeRequestId = null;
      return;
    }
    lastFen = outcome.fen ?? lastFen;
    post({
      type: "PROGRESS",
      progress: {
        requestId,
        depth: outcome.completed_depth ?? depth,
        scoreCp: outcome.score_cp ?? 0,
        mateInMoves: outcome.mate_in_moves ?? null,
        bestMove: outcome.best_move ?? null,
        principalVariation: outcome.principal_variation ?? [],
        nodes: outcome.nodes ?? 0,
        qnodes: outcome.qnodes ?? 0,
        elapsedMs: outcome.elapsed_ms ?? 0,
        nps: outcome.nps ?? 0,
      },
    });
    if ((outcome.completed_depth ?? depth) < depth) {
      break; // node cap hit inside this depth
    }
  }

  const cancelled = cancelRequested || activeRequestId !== requestId;
  void lastFen;
  if (outcome && outcome.ok && !cancelled) {
    post({
      type: "RESULT",
      result: {
        requestId,
        depth: outcome.completed_depth ?? 0,
        completedDepth: outcome.completed_depth ?? 0,
        scoreCp: outcome.score_cp ?? 0,
        mateInMoves: outcome.mate_in_moves ?? null,
        bestMove: outcome.best_move ?? null,
        principalVariation: outcome.principal_variation ?? [],
        nodes: outcome.nodes ?? 0,
        qnodes: outcome.qnodes ?? 0,
        elapsedMs: outcome.elapsed_ms ?? 0,
        nps: outcome.nps ?? 0,
        cancelled: false,
      },
    });
  } else if (outcome && outcome.ok) {
    // Cancelled: report last completed iteration honestly as final.
    post({
      type: "RESULT",
      result: {
        requestId,
        depth: outcome.completed_depth ?? 0,
        completedDepth: outcome.completed_depth ?? 0,
        scoreCp: outcome.score_cp ?? 0,
        mateInMoves: outcome.mate_in_moves ?? null,
        bestMove: outcome.best_move ?? null,
        principalVariation: outcome.principal_variation ?? [],
        nodes: outcome.nodes ?? 0,
        qnodes: outcome.qnodes ?? 0,
        elapsedMs: outcome.elapsed_ms ?? 0,
        nps: outcome.nps ?? 0,
        cancelled: true,
      },
    });
  } else if (!cancelled) {
    post({ type: "ERROR", requestId, message: "analysis produced no result", kind: "error" });
  }
  if (activeRequestId === requestId) {
    activeRequestId = null;
  }
}

ctx.addEventListener("message", (event: MessageEvent<unknown>) => {
  const data: unknown = event.data;
  if (!isWorkerRequest(data)) {
    post({ type: "ERROR", requestId: null, message: "malformed worker message", kind: "protocol" });
    return;
  }
  const req: WorkerRequest = data;
  switch (req.type) {
    case "INIT": {
      if (ready) {
        post({ type: "READY" });
        return;
      }
      void init()
        .then(() => {
          ready = true;
          post({ type: "READY" });
        })
        .catch((err: unknown) => {
          post({
            type: "ERROR",
            requestId: null,
            message: err instanceof Error ? err.message : "WASM initialization failed",
            kind: "init",
          });
        });
      break;
    }
    case "VALIDATE_FEN": {
      if (!ready) {
        post({ type: "ERROR", requestId: null, message: "engine not initialized", kind: "init" });
        return;
      }
      let raw: string;
      try {
        raw = validate_fen(req.fen) as unknown as string;
      } catch (err) {
        post({
          type: "ERROR",
          requestId: null,
          message: err instanceof Error ? err.message : "WASM validation failed",
          kind: "runtime",
        });
        return;
      }
      const outcome = JSON.parse(raw) as WasmOutcome;
      if (outcome.ok) {
        post({ type: "FEN_OK", fen: outcome.fen ?? req.fen, legalMoves: outcome.nodes ?? 0 });
      } else {
        post({ type: "ERROR", requestId: null, message: outcome.error ?? "invalid FEN", kind: outcome.error_kind ?? "invalid_fen" });
      }
      break;
    }
    case "APPLY_MOVES": {
      if (!ready) {
        post({ type: "ERROR", requestId: null, message: "engine not initialized", kind: "init" });
        return;
      }
      const raw = apply_moves(JSON.stringify({ fen: req.fen, moves: req.moves })) as unknown as string;
      const outcome = JSON.parse(raw) as {
        ok: boolean;
        error?: string;
        error_kind?: string;
        fen?: string;
        side_to_move?: string;
        in_check?: boolean;
        is_checkmate?: boolean;
        is_stalemate?: boolean;
        legal_moves?: string[];
        san_moves?: string[];
        board?: string[];
      };
      if (outcome.ok) {
        post({
          type: "POSITION",
          position: {
            fen: outcome.fen ?? req.fen,
            sideToMove: outcome.side_to_move === "black" ? "black" : "white",
            inCheck: outcome.in_check ?? false,
            isCheckmate: outcome.is_checkmate ?? false,
            isStalemate: outcome.is_stalemate ?? false,
            legalMoves: outcome.legal_moves ?? [],
            sanMoves: outcome.san_moves ?? [],
            board: outcome.board ?? [],
          },
        });
      } else {
        post({ type: "ERROR", requestId: null, message: outcome.error ?? "apply failed", kind: outcome.error_kind ?? "illegal_move" });
      }
      break;
    }
    case "REPLAY_PGN": {
      if (!ready) {
        post({ type: "ERROR", requestId: null, message: "engine not initialized", kind: "init" });
        return;
      }
      try {
        const raw = replay_pgn(req.text) as unknown as string;
        const outcome = JSON.parse(raw) as Record<string, unknown>;
        if (outcome["ok"] === true) {
          post({
            type: "REPLAYED",
            replay: {
              headers: (outcome["headers"] ?? {}) as Record<string, string>,
              result: String(outcome["result"] ?? "*"),
              startFen: String(outcome["startFen"] ?? ""),
              fens: (outcome["fens"] ?? []) as string[],
              steps: (outcome["steps"] ?? []) as import("./protocol").ReplayStepView[],
              isCheckmate: outcome["isCheckmate"] === true,
              isStalemate: outcome["isStalemate"] === true,
              raw: String(outcome["raw"] ?? req.text),
              variations: (outcome["variations"] ?? []) as string[],
            },
          });
        } else {
          post({ type: "ERROR", requestId: null, message: String(outcome["error"] ?? "PGN replay failed"), kind: String(outcome["errorKind"] ?? "invalid_pgn") });
        }
        } catch (err) {
        post({ type: "ERROR", requestId: null, message: err instanceof Error ? err.message : "PGN replay failed", kind: "runtime" });
      }
      break;
      break;
    }
    case "ANALYZE": {
      if (!ready) {
        post({ type: "ERROR", requestId: req.requestId, message: "engine not initialized", kind: "init" });
        return;
      }
      void handleAnalyze(req.requestId, req.params);
      break;
    }
    case "CANCEL": {
      if (activeRequestId === req.requestId) {
        cancelRequested = true;
      }
      break;
    }
  }
});
