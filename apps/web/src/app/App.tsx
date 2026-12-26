import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { START_FEN } from "@titan/chess-types";
import {
  WorkerEngineClient,
  type AnalysisProgress,
  type AnalysisResult,
  type EngineStatus,
  type PositionView,
} from "@titan/engine-client";

import { Board, squareIndex, type Orientation } from "../components/board/Board";
import { PromotionDialog } from "../components/board/PromotionDialog";
import { MoveList } from "../components/history/MoveList";
import { EvalBar } from "../components/evaluation/EvalBar";
import { EvalGraph, type EvalPoint } from "../components/analysis/EvalGraph";
import {
  canRedo,
  canUndo,
  currentFen,
  goTo,
  initialHistory,
  playMove,
  redo,
  undo,
  type GameHistory,
} from "../lib/history";
import { formatEval, toWhiteScore, whiteFill } from "../lib/eval";

interface PendingPromotion {
  readonly from: string;
  readonly to: string;
}

export function App(): React.JSX.Element {
  const clientRef = useRef<WorkerEngineClient | null>(null);
  const [status, setStatus] = useState<EngineStatus>("idle");
  const [history, setHistory] = useState<GameHistory>(() => initialHistory(START_FEN));
  const [view, setView] = useState<PositionView | null>(null);
  const [sanAll, setSanAll] = useState<readonly string[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [orientation, setOrientation] = useState<Orientation>("white");
  const [pendingPromo, setPendingPromo] = useState<PendingPromotion | null>(null);
  const [fenInput, setFenInput] = useState<string>(START_FEN);
  const [fenError, setFenError] = useState<string | null>(null);
  const [copied, setCopied] = useState<boolean>(false);
  const [depth, setDepth] = useState<number>(4);
  const [maxNodes, setMaxNodes] = useState<number>(0);
  const [progress, setProgress] = useState<AnalysisProgress | null>(null);
  const [result, setResult] = useState<AnalysisResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [graphPoints, setGraphPoints] = useState<readonly EvalPoint[]>([]);
  const [pvPreview, setPvPreview] = useState<readonly string[] | null>(null);
  const analysisFenRef = useRef<string | null>(null);

  const fen = currentFen(history);

  const client = useCallback((): WorkerEngineClient | null => clientRef.current, []);

  const refreshView = useCallback(
    async (nextHistory: GameHistory): Promise<PositionView | null> => {
      const c = client();
      if (!c) return null;
      const moves: string[] = [];
      for (let i = 0; i < nextHistory.index; i++) {
        const m = nextHistory.moves[i];
        if (m) moves.push(m);
      }
      const r = await c.applyMoves(nextHistory.rootFen, moves);
      if (!r.ok) {
        setError(r.error);
        return null;
      }
      setView(r.position);
      setSanAll(r.position.sanMoves.slice(0, nextHistory.index));
      return r.position;
    },
    [client],
  );

  useEffect(() => {
    const c = new WorkerEngineClient(
      () =>
        new Worker(new URL("../workers/engine-worker.ts", import.meta.url), {
          type: "module",
        }),
      {
        onStatus: setStatus,
        onProgress: (p) => {
          setProgress(p);
          // Graph: completed iterations only (worker guarantees this).
          const side = analysisSideRef.current;
          const white = toWhiteScore(p.scoreCp, p.mateInMoves, side);
          setGraphPoints((prev) => {
            const cp = white.mate !== null ? (white.mate > 0 ? 600 : -600) : white.cp;
            return [...prev.filter((x) => x.depth !== p.depth), { depth: p.depth, cp, mate: white.mate }];
          });
        },
        onResult: (r) => {
          if (analysisFenRef.current !== null && currentFenRef.current !== analysisFenRef.current) {
            return; // stale: position changed after search started
          }
          setResult(r);
          setProgress(null);
        },
        onError: (e) => setError(e.message),
      },
    );
    clientRef.current = c;
    void c
      .init()
      .then(async () => {
        await refreshView(initialHistory(START_FEN));
      })
      .catch((e: unknown) => setError(e instanceof Error ? e.message : "init failed"));
    return () => c.dispose();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const currentFenRef = useRef(fen);
  currentFenRef.current = fen;
  const analysisSideRef = useRef<"white" | "black">("white");
  analysisSideRef.current = view?.sideToMove ?? "white";

  const invalidateAnalysis = useCallback(() => {
    client()?.cancel();
    setProgress(null);
    setResult(null);
    setGraphPoints([]);
    setPvPreview(null);
  }, [client]);

  async function tryPlay(uci: string): Promise<boolean> {
    const c = client();
    if (!c) return false;
    const nextMoves = [...history.moves.slice(0, history.index), uci];
    const r = await c.applyMoves(history.rootFen, nextMoves);
    if (!r.ok) {
      setError(r.error);
      return false;
    }
    const next = playMove(history, uci, r.position.fen);
    setHistory(next);
    setView(r.position);
    setSanAll(r.position.sanMoves);
    setSelected(null);
    invalidateAnalysis();
    return true;
  }

  function handleSquareClick(sq: string): void {
    if (pendingPromo) return;
    if (selected === null) {
      const piece = view?.board[squareIndex(sq)] ?? "";
      const ownTurn =
        view !== null &&
        ((view.sideToMove === "white" && piece !== "" && piece === piece.toUpperCase()) ||
          (view.sideToMove === "black" && piece !== "" && piece === piece.toLowerCase()));
      if (ownTurn) setSelected(sq);
      return;
    }
    if (selected === sq) {
      setSelected(null);
      return;
    }
    attemptMove(selected, sq);
  }

  function attemptMove(from: string, to: string): void {
    const candidates = (view?.legalMoves ?? []).filter((m) => m.startsWith(from) && m.slice(2, 4) === to);
    if (candidates.length === 0) {
      setSelected(null);
      return;
    }
    const needsPromo = candidates.some((m) => m.length === 5);
    if (needsPromo && !candidates.some((m) => m.length === 4 && candidates.length === 1)) {
      // Multiple promo choices (or promo-only): ask. If exactly one legal
      // promo (same from/to only promotions), still must ask — no auto-queen.
      setPendingPromo({ from, to });
      return;
    }
    const uci = candidates[0] ?? "";
    void tryPlay(uci);
  }

  function onDropMove(from: string, to: string): void {
    handleDrop(from, to);
  }

  function handleDrop(from: string, to: string): void {
    if (pendingPromo) return;
    setSelected(from);
    attemptMove(from, to);
  }

  async function navigate(next: GameHistory): Promise<void> {
    setHistory(next);
    setSelected(null);
    invalidateAnalysis();
    await refreshView(next);
  }

  async function loadFen(text: string): Promise<void> {
    const c = client();
    if (!c) return;
    const validation = await c.validateFen(text.trim());
    if (!validation.ok) {
      setFenError(validation.error);
      return;
    }
    setFenError(null);
    const next = initialHistory(validation.fen);
    setHistory(next);
    invalidateAnalysis();
    await refreshView(next);
  }

  async function onAnalyze(): Promise<void> {
    const c = client();
    if (!c) return;
    setError(null);
    setResult(null);
    setProgress(null);
    setGraphPoints([]);
    analysisFenRef.current = fen;
    analysisSideRef.current = view?.sideToMove ?? "white";
    try {
      const r = await c.analyze({ fen, maxDepth: depth, maxNodes });
      if (currentFenRef.current !== analysisFenRef.current) return; // stale
      setResult(r);
    } catch (e) {
      setError(e instanceof Error ? e.message : "analysis failed");
    }
  }

  async function previewPv(): Promise<void> {
    const line = result?.principalVariation;
    if (!line || line.length === 0) {
      setPvPreview(null);
      return;
    }
    const c = client();
    if (!c) return;
    const r = await c.applyMoves(fen, [...line]);
    if (r.ok) setPvPreview(r.position.board);
  }

  const lastMove = useMemo<readonly [string, string] | null>(() => {
    if (history.index === 0) return null;
    const m = history.moves[history.index - 1];
    if (!m || m.length < 4) return null;
    return [m.slice(0, 2), m.slice(2, 4)] as const;
  }, [history]);

  const checkedKing = useMemo<string | null>(() => {
    if (!view?.inCheck) return null;
    const king = view.sideToMove === "white" ? "K" : "k";
    const idx = view.board.indexOf(king);
    return idx >= 0 ? `${String.fromCharCode(97 + (idx % 8))}${Math.floor(idx / 8) + 1}` : null;
  }, [view]);

  const shown = result ?? progress;
  const side = analysisSideRef.current;
  const whiteEval = shown ? toWhiteScore(shown.scoreCp, shown.mateInMoves, side) : null;
  const analyzing = status === "analyzing" || status === "stopping";
  const fillCheck = whiteEval ? whiteFill(whiteEval.cp, whiteEval.mate) : 0.5;
  void fillCheck;

  return (
    <main className="layout">
      <section className="board-col" aria-label="Board">
        <div className="board-row-wrap">
          <EvalBar
            whiteCp={whiteEval?.cp ?? 0}
            whiteMate={whiteEval?.mate ?? null}
            hasEval={shown !== null}
          />
          <Board
            board={view?.board ?? []}
            legalMoves={view?.legalMoves ?? []}
            selected={selected}
            lastMove={lastMove}
            checkedKingSquare={checkedKing}
            orientation={orientation}
            previewBoard={pvPreview}
            onSquareClick={handleSquareClick}
            onDropMove={onDropMove}
            onSelectPiece={(sq) => setSelected(sq)}
          />
        </div>
        {pendingPromo !== null && (
          <PromotionDialog
            onPick={(p) => {
              const uci = `${pendingPromo.from}${pendingPromo.to}${p}`;
              setPendingPromo(null);
              void tryPlay(uci);
            }}
            onCancel={() => {
              setPendingPromo(null);
              setSelected(null);
            }}
          />
        )}
        <div className="status-line" role="status" aria-live="polite">
          {status === "loading" && "Loading engine…"}
          {status === "ready" && (view?.isCheckmate ? "Checkmate" : view?.isStalemate ? "Stalemate" : view?.inCheck ? "Check" : "Ready")}
          {status === "analyzing" && "Analyzing…"}
          {status === "stopping" && "Stopping…"}
          {status === "error" && "Engine error"}
          {status === "idle" && "Idle"}
        </div>
      </section>

      <aside className="side-col">
        <section className="panel" aria-label="Controls">
          <div className="btn-row">
            <button type="button" data-testid="undo-btn" onClick={() => void navigate(undo(history))} disabled={!canUndo(history)}>
              Undo
            </button>
            <button type="button" data-testid="redo-btn" onClick={() => void navigate(redo(history))} disabled={!canRedo(history)}>
              Redo
            </button>
            <button
              type="button"
              data-testid="reset-btn"
              onClick={() => void navigate(initialHistory(START_FEN))}
            >
              Reset
            </button>
            <button
              type="button"
              data-testid="flip-btn"
              onClick={() => setOrientation((o) => (o === "white" ? "black" : "white"))}
            >
              Flip board
            </button>
          </div>
          <label className="field">
            FEN
            <input
              data-testid="fen-input"
              value={fenInput}
              onChange={(e) => setFenInput(e.target.value)}
              aria-label="FEN input"
            />
          </label>
          {fenError !== null && (
            <p data-testid="fen-error" role="alert" className="err">
              Invalid FEN: {fenError}
            </p>
          )}
          <div className="btn-row">
            <button type="button" data-testid="fen-load-btn" onClick={() => void loadFen(fenInput)}>
              Load FEN
            </button>
            <button
              type="button"
              data-testid="fen-copy-btn"
              onClick={() => {
                void navigator.clipboard?.writeText(fen).then(() => setCopied(true)).catch(() => setCopied(false));
              }}
            >
              Copy FEN{copied ? " ✓" : ""}
            </button>
          </div>
          <p className="fen-current" data-testid="fen-current">
            {fen}
          </p>
        </section>

        <section className="panel" aria-label="Engine analysis">
          <h2>Engine analysis</h2>
          <p data-testid="engine-status">Engine: {status}</p>
          <label className="field">
            Depth
            <input
              data-testid="depth-input"
              type="number"
              min={1}
              max={12}
              value={depth}
              onChange={(e) => setDepth(Math.max(1, Number(e.target.value) || 1))}
            />
          </label>
          <label className="field">
            Max nodes (0 = uncapped)
            <input
              data-testid="nodes-input"
              type="number"
              min={0}
              value={maxNodes}
              onChange={(e) => setMaxNodes(Math.max(0, Number(e.target.value) || 0))}
            />
          </label>
          <div className="btn-row">
            <button data-testid="analyze-btn" onClick={() => void onAnalyze()} disabled={status === "loading" || status === "error"}>
              Analyze
            </button>
            <button data-testid="stop-btn" onClick={() => client()?.cancel()} disabled={!analyzing}>
              Stop
            </button>
            <button
              type="button"
              data-testid="pv-preview-btn"
              onClick={() => (pvPreview !== null ? setPvPreview(null) : void previewPv())}
              disabled={result === null || result.principalVariation.length === 0}
            >
              {pvPreview !== null ? "Hide PV preview" : "Preview PV"}
            </button>
          </div>
          {error !== null && (
            <p data-testid="engine-error" role="alert" className="err">
              Error: {error}
            </p>
          )}
          {shown !== null && (
            <div data-testid="analysis-output" aria-live="polite">
              <p data-testid="best-move">Best move: {shown.bestMove ?? "(none)"}</p>
              <p data-testid="eval-score">
                Evaluation: {formatEval(whiteEval?.cp ?? 0, whiteEval?.mate ?? null)} (white-relative)
              </p>
              <p data-testid="raw-score">
                Raw (side-to-move, material): {shown.mateInMoves !== null ? `mate ${shown.mateInMoves}` : `${shown.scoreCp} cp`}
              </p>
              <p data-testid="completed-depth">
                Depth: {result !== null ? result.completedDepth : progress?.depth ?? 0}
                {result?.cancelled ? " (stopped — last completed)" : ""}
              </p>
              <p data-testid="nodes">Nodes: {shown.nodes + shown.qnodes}</p>
              <p data-testid="nps">NPS: {shown.nps}</p>
              <p data-testid="pv">PV: {shown.principalVariation.join(" ")}</p>
            </div>
          )}
          <EvalGraph points={graphPoints} />
          <p className="note">
            Material-only evaluation (centipawns), side-to-move perspective from the engine;
            the bar converts to white-relative. Not positional/NNUE strength.
          </p>
        </section>

        <section className="panel" aria-label="Move history">
          <h2>Moves</h2>
          <MoveList sanMoves={sanAll} currentIndex={history.index} onNavigate={(i) => void navigate(goTo(history, i))} />
        </section>
      </aside>
    </main>
  );
}
