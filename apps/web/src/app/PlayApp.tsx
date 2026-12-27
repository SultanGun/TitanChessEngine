import { useCallback, useEffect, useRef, useState } from "react";
import { START_FEN } from "@titan/chess-types";
import {
  WorkerEngineClient,
  type AnalysisResult,
  type PositionView,
} from "@titan/engine-client";

import { Board, squareIndex } from "../components/board/Board";
import { PromotionDialog } from "../components/board/PromotionDialog";
import { MoveList } from "../components/history/MoveList";
import { EvalBar } from "../components/evaluation/EvalBar";
import { toWhiteScore } from "../lib/eval";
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
import { DIFFICULTY_PROFILES, profileById, profileSearchParams, type DifficultyId } from "../lib/difficulty";

type Phase =
  | "setup"
  | "player_turn"
  | "engine_thinking"
  | "finished"
  | "engine_error";

export function PlayApp(): React.JSX.Element {
  const clientRef = useRef<WorkerEngineClient | null>(null);
  const [history, setHistory] = useState<GameHistory>(() => initialHistory(START_FEN));
  const [view, setView] = useState<PositionView | null>(null);
  const [sanAll, setSanAll] = useState<readonly string[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [phase, setPhase] = useState<Phase>("setup");
  const [playerColor, setPlayerColor] = useState<"white" | "black">("white");
  const [difficulty, setDifficulty] = useState<DifficultyId>("pro");
  const [pendingPromo, setPendingPromo] = useState<{ from: string; to: string } | null>(null);
  const [lastEngine, setLastEngine] = useState<AnalysisResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [resultText, setResultText] = useState<string>("");
  const gameIdRef = useRef<number>(0);
  const busyRef = useRef<boolean>(false);

  const client = useCallback((): WorkerEngineClient | null => clientRef.current, []);

  const refresh = useCallback(
    async (h: GameHistory): Promise<PositionView | null> => {
      const c = client();
      if (!c) return null;
      const moves = h.moves.slice(0, h.index);
      const r = await c.applyMoves(h.rootFen, moves);
      if (!r.ok) {
        setError(r.error);
        return null;
      }
      setView(r.position);
      setSanAll(r.position.sanMoves.slice(0, h.index));
      return r.position;
    },
    [client],
  );

  useEffect(() => {
    const c = new WorkerEngineClient(
      () => new Worker(new URL("../workers/engine-worker.ts", import.meta.url), { type: "module" }),
      {},
    );
    clientRef.current = c;
    void c.init().then(() => refresh(initialHistory(START_FEN))).catch((e: unknown) => {
      setError(e instanceof Error ? e.message : "engine init failed");
      setPhase("engine_error");
    });
    return () => { c.dispose(); clientRef.current = null; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const fen = currentFen(history);

  async function engineMove(currentHistory: GameHistory, gameId: number): Promise<void> {
    const c = client();
    if (!c || busyRef.current) return;
    busyRef.current = true;
    setPhase("engine_thinking");
    setError(null);
    try {
      const profile = profileById(difficulty);
      const params = profileSearchParams(profile);
      const result = await c.analyze({ fen: currentFen(currentHistory), ...params });
      if (gameIdRef.current !== gameId) return; // stale game (reset/takeback)
      if (!result.bestMove) {
        finishByPosition(currentHistory);
        return;
      }
      // Validate bestmove against authoritative position before applying.
      const legal = await c.applyMoves(currentHistory.rootFen, [...currentHistory.moves.slice(0, currentHistory.index), result.bestMove]);
      if (!legal.ok || gameIdRef.current !== gameId) {
        setError("Engine returned an illegal move (rejected)");
        setPhase("engine_error");
        return;
      }
      const next = playMove(currentHistory, result.bestMove, legal.position.fen);
      setHistory(next);
      setView(legal.position);
      setSanAll(legal.position.sanMoves);
      setLastEngine(result);
      if (legal.position.isCheckmate) {
        setResultText(playerColor === "white" ? "Checkmate — TITAN wins" : "Checkmate — You win!");
        setPhase("finished");
      } else if (legal.position.isStalemate) {
        setResultText("Stalemate — Draw");
        setPhase("finished");
      } else {
        setPhase("player_turn");
      }
    } catch (e) {
      if (gameIdRef.current === gameId) {
        setError(e instanceof Error ? e.message : "engine failed");
        setPhase("engine_error");
      }
    } finally {
      busyRef.current = false;
    }
  }

  function finishByPosition(h: GameHistory): void {
    const f = currentFen(h);
    void f;
    setResultText("No legal moves — game finished");
    setPhase("finished");
  }

  async function startGame(): Promise<void> {
    gameIdRef.current += 1;
    const gid = gameIdRef.current;
    client()?.cancel();
    const h = initialHistory(START_FEN);
    setHistory(h);
    setResultText("");
    setLastEngine(null);
    setError(null);
    setSelected(null);
    const v = await refresh(h);
    if (!v) return;
    if (playerColor === "white") {
      setPhase("player_turn");
    } else {
      void engineMove(h, gid);
    }
  }

  async function tryPlay(uci: string): Promise<boolean> {
    const c = client();
    if (!c || phase !== "player_turn") return false;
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
    if (r.position.isCheckmate) {
      setResultText(playerColor === "white" ? "Checkmate — You win!" : "Checkmate — TITAN wins");
      setPhase("finished");
      return true;
    }
    if (r.position.isStalemate) {
      setResultText("Stalemate — Draw");
      setPhase("finished");
      return true;
    }
    void engineMove(next, gameIdRef.current);
    return true;
  }

  function handleSquareClick(sq: string): void {
    if (phase !== "player_turn" || pendingPromo !== null) return;
    if (selected === null) {
      const piece = view?.board[squareIndex(sq)] ?? "";
      const mine =
        (playerColor === "white" && piece !== "" && piece === piece.toUpperCase()) ||
        (playerColor === "black" && piece !== "" && piece === piece.toLowerCase());
      if (mine) setSelected(sq);
      return;
    }
    if (selected === sq) { setSelected(null); return; }
    attemptMove(selected, sq);
  }

  function attemptMove(from: string, to: string): void {
    const cands = (view?.legalMoves ?? []).filter((m) => m.startsWith(from) && m.slice(2, 4) === to);
    if (cands.length === 0) { setSelected(null); return; }
    if (cands.some((m) => m.length === 5)) {
      setPendingPromo({ from, to });
      return;
    }
    void tryPlay(cands[0] ?? "");
  }

  async function takeback(): Promise<void> {
    gameIdRef.current += 1;
    client()?.cancel();
    busyRef.current = false;
    let h = history;
    // Undo engine reply + preceding human move (one full turn) when possible.
    if (canUndo(h)) h = undo(h);
    if (canUndo(h) && h.moves.length > 0) {
      const moverOfLast = (h.moves.length % 2 === 1) ? "white" : "black";
      if (moverOfLast !== playerColor && canUndo(h)) h = undo(h);
    }
    setHistory(h);
    setResultText("");
    setLastEngine(null);
    setPhase("player_turn");
    setSelected(null);
    await refresh(h);
  }

  async function navigate(next: GameHistory): Promise<void> {
    // Navigation in play mode is view-only within played moves; it does not
    // alter the game (playing from a past index branches via the shared
    // history model when the player moves — only during player_turn).
    if (phase !== "player_turn") return;
    setHistory(next);
    setSelected(null);
    await refresh(next);
  }

  function resign(): void {
    gameIdRef.current += 1;
    client()?.cancel();
    busyRef.current = false;
    setResultText(playerColor === "white" ? "You resigned — TITAN wins" : "TITAN resigned — You win!");
    setPhase("finished");
  }

  const profile = profileById(difficulty);
  const whiteEval = lastEngine ? toWhiteScore(lastEngine.scoreCp, lastEngine.mateInMoves, playerColor === "white" ? "black" : "white") : null;
  const statusText =
    phase === "setup" ? "Choose a color and difficulty, then New Game."
    : phase === "player_turn" ? (view?.inCheck ? "Your turn — in check!" : "Your turn")
    : phase === "engine_thinking" ? "TITAN is thinking…"
    : phase === "finished" ? resultText || "Game finished"
    : error ?? "Engine error";

  return (
    <main className="layout">
      <section className="board-col" aria-label="Play board">
        <div className="board-row-wrap">
          <EvalBar whiteCp={whiteEval?.cp ?? 0} whiteMate={whiteEval?.mate ?? null} hasEval={lastEngine !== null} />
          <Board
            board={view?.board ?? []}
            legalMoves={view?.legalMoves ?? []}
            selected={selected}
            lastMove={history.index > 0 ? [history.moves[history.index - 1]?.slice(0, 2) ?? "", history.moves[history.index - 1]?.slice(2, 4) ?? ""] : null}
            checkedKingSquare={null}
            orientation={playerColor}
            previewBoard={null}
            onSquareClick={handleSquareClick}
            onDropMove={(from, to) => { if (phase === "player_turn") { setSelected(from); attemptMove(from, to); } }}
            onSelectPiece={(sq) => { if (phase === "player_turn") setSelected(sq); }}
          />
        </div>
        {pendingPromo !== null && (
          <PromotionDialog
            onPick={(p) => {
              const uci = `${pendingPromo.from}${pendingPromo.to}${p}`;
              setPendingPromo(null);
              void tryPlay(uci);
            }}
            onCancel={() => { setPendingPromo(null); setSelected(null); }}
          />
        )}
        <p className="status-line" role="status" aria-live="polite" data-testid="play-status">{statusText}</p>
        <p className="fen-current" data-testid="play-fen">{fen}</p>
      </section>

      <aside className="side-col">
        <section className="panel" aria-label="Game setup">
          <h2>Play vs TITAN</h2>
          <p data-testid="play-header">You play {playerColor} · {profile.label} ({profile.targetBand})</p>
          <label className="field">
            Your color
            <select data-testid="color-select" value={playerColor} onChange={(e) => setPlayerColor(e.target.value as "white" | "black")} aria-label="Player color">
              <option value="white">Play White</option>
              <option value="black">Play Black</option>
            </select>
          </label>
          <label className="field">
            Difficulty
            <select data-testid="difficulty-select" value={difficulty} onChange={(e) => setDifficulty(e.target.value as DifficultyId)} aria-label="Difficulty">
              {DIFFICULTY_PROFILES.map((p) => (
                <option key={p.id} value={p.id}>{p.label} — target {p.targetBand}</option>
              ))}
            </select>
          </label>
          <div className="btn-row">
            <button type="button" data-testid="new-game-btn" onClick={() => void startGame()}>New Game</button>
            <button type="button" data-testid="takeback-btn" onClick={() => void takeback()} disabled={phase === "setup"}>Takeback</button>
            <button type="button" data-testid="resign-btn" onClick={resign} disabled={phase === "setup" || phase === "finished"}>Resign</button>
          </div>
          <p className="note">
            Estimated bands are unverified targets from search budgets only (depth/nodes/time) —
            not measured Elo ratings.
          </p>
          {error !== null && (
            <p data-testid="play-error" role="alert" className="err">Error: {error}</p>
          )}
          {lastEngine !== null && (
            <div data-testid="play-engine-info">
              <p>Engine: {lastEngine.bestMove} · depth {lastEngine.completedDepth} · nodes {lastEngine.nodes + lastEngine.qnodes}</p>
              <p>Eval (side-to-move at search): {lastEngine.mateInMoves !== null ? `mate ${lastEngine.mateInMoves}` : `${lastEngine.scoreCp} cp`} · PV: {lastEngine.principalVariation.join(" ")}</p>
            </div>
          )}
        </section>

        <section className="panel" aria-label="Game moves">
          <h2>Moves</h2>
          <MoveList sanMoves={sanAll} currentIndex={history.index} onNavigate={(i) => void navigate(goTo(history, i))} />
          <div className="btn-row">
            <button type="button" data-testid="play-undo-btn" onClick={() => void navigate(undo(history))} disabled={!canUndo(history)}>Undo view</button>
            <button type="button" data-testid="play-redo-btn" onClick={() => void navigate(redo(history))} disabled={!canRedo(history)}>Redo view</button>
          </div>
        </section>
      </aside>
    </main>
  );
}
