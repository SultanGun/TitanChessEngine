import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  WorkerEngineClient,
  type AnalysisResult,
  type PositionView,
  type ReplayView,
} from "@titan/engine-client";

import { Board } from "../components/board/Board";
import { EvalBar } from "../components/evaluation/EvalBar";
import { toWhiteScore } from "../lib/eval";
import { classifyMove, type QualityLabel } from "../lib/classify";
import { GameAnalysisRunner, type GameAnalysisSnapshot } from "../lib/gameAnalysis";

const SAMPLE_PGN = `[Event "TITAN Sample"]
[Site "Local"]
[Date "2026.01.01"]
[Round "1"]
[White "Alice"]
[Black "Bob"]
[Result "1-0"]

1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7# 1-0`;

type Filter = "all" | "inaccuracy" | "mistake" | "blunder" | "unanalysed";

export function ReviewApp(): React.JSX.Element {
  const clientRef = useRef<WorkerEngineClient | null>(null);
  const runnerRef = useRef<GameAnalysisRunner | null>(null);
  const [replay, setReplay] = useState<ReplayView | null>(null);
  const [pgnText, setPgnText] = useState<string>(SAMPLE_PGN);
  const [error, setError] = useState<string | null>(null);
  const [index, setIndex] = useState<number>(0);
  const [view, setView] = useState<PositionView | null>(null);
  const [depth, setDepth] = useState<number>(3);
  const [analysis, setAnalysis] = useState<GameAnalysisSnapshot>({
    phase: "idle", done: 0, total: 0, results: new Map(), error: null,
  });
  const [filter, setFilter] = useState<Filter>("all");
  const [copiedNote] = useState<string>("");

  const makeClient = useCallback(async (): Promise<WorkerEngineClient> => {
    if (!clientRef.current) {
      clientRef.current = new WorkerEngineClient(
        () => new Worker(new URL("../workers/engine-worker.ts", import.meta.url), { type: "module" }),
        {},
      );
    }
    await clientRef.current.init();
    return clientRef.current;
  }, []);

  useEffect(() => {
    const runner = new GameAnalysisRunner(makeClient);
    runnerRef.current = runner;
    const unsub = runner.subscribe(setAnalysis);
    void makeClient()
      .then(async (c) => {
        const r = await c.replayPgn(SAMPLE_PGN);
        if (r.ok) {
          setReplay(r.replay);
          setIndex(0);
          await showIndex(c, r.replay, 0);
        } else {
          setError(r.error);
        }
      })
      .catch((e: unknown) => setError(e instanceof Error ? e.message : "init failed"));
    return () => {
      unsub();
      runner.cancel();
      clientRef.current?.dispose();
      clientRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function showIndex(c: WorkerEngineClient, rep: ReplayView, idx: number): Promise<void> {
    const clamped = Math.max(0, Math.min(rep.steps.length, idx));
    const moves: string[] = [];
    for (let i = 0; i < clamped; i++) {
      const s = rep.steps[i];
      if (s) moves.push(s.uci);
    }
    const r = await c.applyMoves(rep.startFen, moves);
    if (r.ok) {
      setView(r.position);
      setIndex(clamped);
    } else {
      setError(r.error);
    }
  }

  async function importPgn(text: string): Promise<void> {
    setError(null);
    const c = await makeClient();
    const r = await c.replayPgn(text);
    if (!r.ok) {
      setError(r.error);
      return;
    }
    setReplay(r.replay);
    runnerRef.current?.cancel();
    setAnalysis({ phase: "idle", done: 0, total: 0, results: new Map(), error: null });
    await showIndex(c, r.replay, 0);
  }

  async function runAnalysis(): Promise<void> {
    if (!replay) return;
    const runner = runnerRef.current;
    if (!runner) return;
    await runner.run(replay.fens, { depth, maxNodes: 0 });
  }

  const labels = useMemo<QualityLabel[]>(() => {
    if (!replay) return [];
    return replay.steps.map((step, i) => {
      const before = analysis.results.get(i) ?? null;
      const after = analysis.results.get(i + 1) ?? null;
      return classifyMove({
        before: before ? { scoreCp: before.scoreCp, mateInMoves: before.mateInMoves } : null,
        after: after ? { scoreCp: after.scoreCp, mateInMoves: after.mateInMoves } : null,
        legalMoveCount: 2, // refined below via view when available at this index only display-side
        playedUci: step.uci,
        bestMoveUci: before?.bestMove ?? null,
      });
    });
  }, [replay, analysis.results]);

  const currentResult: AnalysisResult | null = analysis.results.get(index) ?? null;
  const side: "white" | "black" = view?.sideToMove ?? "white";
  const whiteEval = currentResult
    ? toWhiteScore(currentResult.scoreCp, currentResult.mateInMoves, side)
    : null;

  const graphPoints = useMemo(() => {
    if (!replay) return [];
    return replay.fens.map((_, i) => {
      const r = analysis.results.get(i);
      if (!r) return null;
      // fen i is side-to-move of position i; white-relative via its own side.
      const fenSide: "white" | "black" = i % 2 === 0 ? (replay.startFen.includes(" b ") ? "black" : "white") : (replay.startFen.includes(" b ") ? "white" : "black");
      const w = toWhiteScore(r.scoreCp, r.mateInMoves, fenSide);
      return { index: i, cp: w.mate !== null ? (w.mate > 0 ? 600 : -600) : w.cp, mate: w.mate, analysed: true as const };
    });
  }, [replay, analysis.results]);

  function download(name: string, content: string): void {
    const blob = new Blob([content], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = name;
    a.click();
    URL.revokeObjectURL(url);
  }

  function annotatedPgn(): string {
    if (!replay) return "";
    const headerLines = Object.entries(replay.headers).map(([k, v]) => `[${k} "${v}"]`).join("\n");
    let movetext = "";
    replay.steps.forEach((s, i) => {
      if (i % 2 === 0) movetext += `${i / 2 + 1}. `;
      movetext += `${s.san} `;
      const label = labels[i];
      if (label && label !== "Unanalysed") movetext += `{TITAN: ${label}} `;
      if (s.comment) movetext += `{${s.comment}} `;
    });
    movetext += replay.result;
    return `${headerLines}\n\n${movetext}\n`;
  }

  function summaryExport(): string {
    if (!replay) return "";
    const lines = [
      `TITAN game review summary`,
      `White: ${replay.headers["White"] ?? "?"}  Black: ${replay.headers["Black"] ?? "?"}  Result: ${replay.result}`,
      `Positions analysed: ${analysis.done}/${analysis.total} (depth ${depth})`,
      ``,
      ...replay.steps.map((s, i) => {
        const r = analysis.results.get(i);
        return `${i + 1}. ${s.san} — ${labels[i] ?? "Unanalysed"}${r ? ` best=${r.bestMove ?? "-"} eval=${r.mateInMoves !== null ? `mate ${r.mateInMoves}` : `${r.scoreCp}cp`}` : ""}`;
      }),
    ];
    return lines.join("\n");
  }

  const matchesFilter = (label: QualityLabel): boolean => {
    if (filter === "all") return true;
    if (filter === "unanalysed") return label === "Unanalysed";
    return label.toLowerCase() === filter;
  };

  return (
    <main className="layout">
      <section className="board-col" aria-label="Review board">
        <div className="board-row-wrap">
          <EvalBar whiteCp={whiteEval?.cp ?? 0} whiteMate={whiteEval?.mate ?? null} hasEval={currentResult !== null} />
          <Board
            board={view?.board ?? []}
            legalMoves={view?.legalMoves ?? []}
            selected={null}
            lastMove={index > 0 && replay ? [replay.steps[index - 1]?.uci.slice(0, 2) ?? "", replay.steps[index - 1]?.uci.slice(2, 4) ?? ""] : null}
            checkedKingSquare={null}
            orientation="white"
            previewBoard={null}
            onSquareClick={() => undefined}
            onDropMove={() => undefined}
            onSelectPiece={() => undefined}
          />
        </div>
        <p className="status-line" role="status" aria-live="polite">
          Position {index} of {replay?.steps.length ?? 0} · {replay?.steps[index - 1]?.san ?? "start"}
        </p>
        <div className="btn-row" aria-label="Navigation">
          <button type="button" data-testid="nav-first" onClick={() => replay && void showIndex(clientRef.current as WorkerEngineClient, replay, 0)}>|&lt;</button>
          <button type="button" data-testid="nav-prev" onClick={() => replay && clientRef.current && void showIndex(clientRef.current, replay, index - 1)}>&lt;</button>
          <button type="button" data-testid="nav-next" onClick={() => replay && clientRef.current && void showIndex(clientRef.current, replay, index + 1)}>&gt;</button>
          <button type="button" data-testid="nav-last" onClick={() => replay && clientRef.current && void showIndex(clientRef.current, replay, replay.steps.length)}>&gt;|</button>
        </div>
        <p className="fen-current" data-testid="review-fen">{view?.fen ?? replay?.startFen ?? ""}</p>
      </section>

      <aside className="side-col">
        <section className="panel" aria-label="PGN import">
          <h2>PGN import</h2>
          <label className="field">
            PGN text
            <textarea
              data-testid="pgn-input"
              value={pgnText}
              onChange={(e) => setPgnText(e.target.value)}
              rows={7}
              cols={48}
              aria-label="PGN text"
            />
          </label>
          <div className="btn-row">
            <button
              type="button"
              data-testid="pgn-import-btn"
              onClick={() => {
                const el = document.querySelector<HTMLTextAreaElement>('[data-testid="pgn-input"]');
                void importPgn(el?.value ?? pgnText);
              }}
            >
              Import PGN
            </button>
            <label className="file-btn">
              Open .pgn file
              <input
                type="file"
                accept=".pgn,text/plain"
                data-testid="pgn-file-input"
                onChange={(e) => {
                  const f = e.target.files?.[0];
                  if (!f) return;
                  void f.text().then((t) => { setPgnText(t); void importPgn(t); });
                }}
              />
            </label>
          </div>
          {error !== null && (
            <p data-testid="pgn-error" role="alert" className="err">PGN error: {error}</p>
          )}
          {replay !== null && (
            <div data-testid="game-meta">
              <p>{replay.headers["White"] ?? "?"} — {replay.headers["Black"] ?? "?"}</p>
              <p>Result: {replay.result} · Event: {replay.headers["Event"] ?? "—"} · Date: {replay.headers["Date"] ?? "—"}</p>
              {replay.variations.length > 0 && (
                <p className="note">{replay.variations.length} variation(s) preserved (not replayed): {replay.variations[0]}</p>
              )}
            </div>
          )}
        </section>

        <section className="panel" aria-label="Game analysis">
          <h2>Game analysis</h2>
          <p data-testid="analysis-progress">Progress: {analysis.done}/{analysis.total} · {analysis.phase}</p>
          <label className="field">
            Depth
            <input data-testid="review-depth-input" type="number" min={1} max={8} value={depth}
              onChange={(e) => setDepth(Math.max(1, Number(e.target.value) || 1))} />
          </label>
          <div className="btn-row">
            <button type="button" data-testid="analyze-game-btn" onClick={() => void runAnalysis()} disabled={replay === null}>Analyze game</button>
            <button type="button" data-testid="pause-btn2" onClick={() => runnerRef.current?.pause()}>Pause</button>
            <button type="button" data-testid="resume-btn2" onClick={() => runnerRef.current?.resume()}>Resume</button>
            <button type="button" data-testid="cancel-btn2" onClick={() => runnerRef.current?.cancel()}>Cancel</button>
          </div>
          {analysis.error !== null && (
            <p data-testid="analysis-error" role="alert" className="err">Error: {analysis.error}</p>
          )}
          <label className="field">
            Filter
            <select data-testid="filter-select" value={filter} onChange={(e) => setFilter(e.target.value as Filter)} aria-label="Filter moves">
              <option value="all">All moves</option>
              <option value="inaccuracy">Inaccuracies</option>
              <option value="mistake">Mistakes</option>
              <option value="blunder">Blunders</option>
              <option value="unanalysed">Unanalysed</option>
            </select>
          </label>
          <svg className="eval-graph wide" viewBox="0 0 320 80" role="img" aria-label="Evaluation graph" data-testid="review-graph">
            <line x1="0" y1="40" x2="320" y2="40" className="graph-zero" />
            {graphPoints.map((p, i) => {
              if (p === null) return <rect key={i} x={(i / Math.max(1, graphPoints.length)) * 312} y="36" width="4" height="8" className="graph-missing" />;
              const x = graphPoints.length <= 1 ? 160 : (i / (graphPoints.length - 1)) * 312 + 4;
              const y = 40 - (Math.max(-600, Math.min(600, p.cp)) / 600) * 36;
              return (
                <circle
                  key={i}
                  cx={x}
                  cy={y}
                  r="4"
                  className="graph-dot clickable"
                  data-graph-index={i}
                  onClick={() => replay && clientRef.current && void showIndex(clientRef.current, replay, i)}
                />
              );
            })}
          </svg>
          <p className="note">White-relative evaluation timeline; grey marks unanalysed. Click a point to navigate.</p>
        </section>

        <section className="panel" aria-label="Moves">
          <h2>Moves</h2>
          {replay === null ? (
            <p className="note">No game loaded</p>
          ) : (
            <ol className="movelist" aria-label="Game moves">
              {replay.steps.map((s, i) => {
                if (!matchesFilter(labels[i] ?? "Unanalysed")) return null;
                const num = Math.floor(i / 2) + 1;
                return (
                  <li key={i} className="mv-row">
                    {i % 2 === 0 && <span className="mv-num">{num}.</span>}
                    <button
                      type="button"
                      data-testid={`review-move-${i}`}
                      className={i + 1 === index ? "mv-current" : "mv-cell"}
                      aria-current={i + 1 === index ? "true" : undefined}
                      onClick={() => clientRef.current && void showIndex(clientRef.current, replay, i + 1)}
                    >
                      {s.san} <span className="label-chip">{labels[i]}</span>
                    </button>
                    {s.comment && <span className="mv-comment">{s.comment}</span>}
                  </li>
                );
              })}
            </ol>
          )}
          {currentResult !== null && (
            <div data-testid="review-current">
              <p>Best: {currentResult.bestMove ?? "(none)"} · Eval (side-to-move): {currentResult.mateInMoves !== null ? `mate ${currentResult.mateInMoves}` : `${currentResult.scoreCp} cp`}</p>
              <p>PV: {currentResult.principalVariation.join(" ")}</p>
            </div>
          )}
        </section>

        <section className="panel" aria-label="Export">
          <h2>Export</h2>
          <div className="btn-row">
            <button type="button" data-testid="export-original-btn" onClick={() => replay && download("game.pgn", replay.raw)}>Original PGN</button>
            <button type="button" data-testid="export-annotated-btn" onClick={() => download("game-annotated.pgn", annotatedPgn())}>Annotated PGN</button>
            <button type="button" data-testid="export-summary-btn" onClick={() => download("review-summary.txt", summaryExport())}>Review summary</button>
          </div>
          <p className="note">{copiedNote}</p>
          <p className="note">Evaluation is material+PST centipawns (M6), side-to-move from the engine; TITAN labels are its own heuristic, not any commercial platform equivalent.</p>
        </section>
      </aside>
    </main>
  );
}
