import { useEffect, useRef, useState } from "react";
import { START_FEN } from "@titan/chess-types";
import {
  WorkerEngineClient,
  type AnalysisProgress,
  type AnalysisResult,
  type PositionView,
} from "@titan/engine-client";

import { Board } from "../components/board/Board";
import { EvalBar } from "../components/evaluation/EvalBar";
import { formatEval, toWhiteScore } from "../lib/eval";
import { SimulatorSource, type PositionEvent } from "./PositionSource";
import { PositionSynchronizer, type SyncState, type Validator } from "./synchronizer";
import { AnalysisScheduler, type SchedulerSnapshot } from "./scheduler";

/**
 * M7 sandbox dashboard: controlled simulator → observation → WASM
 * validation → synchronization → debounced auto-analysis.
 * Authorized simulator inputs only (no external sites/games).
 */
export function SandboxApp(): React.JSX.Element {
  const [observing, setObserving] = useState<boolean>(false);
  const [sync, setSync] = useState<SyncState>({
    status: "idle", currentFen: null, positionId: 0, lastRevision: 0,
    error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0,
  });
  const [view, setView] = useState<PositionView | null>(null);
  const [snap, setSnap] = useState<SchedulerSnapshot>({
    phase: "idle", positionId: null, fen: null, result: null, progress: null, error: null,
    metrics: { validationsToSearchStartMs: null, searchMs: null, cancelLatencyMs: null, duplicateRequests: 0, staleRejected: 0, searchesStarted: 0 },
  });
  const [manualFen, setManualFen] = useState<string>("");

  const sourceRef = useRef<SimulatorSource | null>(null);
  const syncRef = useRef<PositionSynchronizer | null>(null);
  const schedulerRef = useRef<AnalysisScheduler | null>(null);
  const clientRef = useRef<WorkerEngineClient | null>(null);

  useEffect(() => {
    const makeClient = async (): Promise<WorkerEngineClient> => {
      if (!clientRef.current) {
        clientRef.current = new WorkerEngineClient(
          () => new Worker(new URL("../workers/engine-worker.ts", import.meta.url), { type: "module" }),
          {},
        );
      }
      await clientRef.current.init();
      return clientRef.current;
    };
    const validator: Validator = {
      async validate(fen: string) {
        const c = await makeClient();
        const ok = await c.validateFen(fen);
        if (!ok.ok) return { ok: false, error: ok.error };
        const applied = await c.applyMoves(ok.fen, []);
        if (!applied.ok) return { ok: false, error: applied.error };
        setView(applied.position);
        return { ok: true, fen: applied.position.fen, sideToMove: applied.position.sideToMove };
      },
    };
    const synchronizer = new PositionSynchronizer(validator);
    const scheduler = new AnalysisScheduler({ makeClient, debounceMs: 150 });
    syncRef.current = synchronizer;
    schedulerRef.current = scheduler;
    const unsubSync = synchronizer.subscribe((s) => {
      setSync(s);
      scheduler.onSync(s);
    });
    const unsubSched = scheduler.subscribe(setSnap);
    const source = new SimulatorSource(START_FEN);
    sourceRef.current = source;
    const unsub = source.subscribe((ev: PositionEvent) => {
      synchronizer.submit(ev.revision, ev.fen);
    });
    return () => {
      unsub();
      unsubSync();
      unsubSched();
      source.dispose();
      scheduler.dispose();
      clientRef.current?.dispose();
      clientRef.current = null;
    };
  }, []);

  const shown: AnalysisProgress | AnalysisResult | null = snap.result ?? snap.progress;
  const side = view?.sideToMove ?? "white";
  const whiteEval = shown ? toWhiteScore(shown.scoreCp, shown.mateInMoves, side) : null;

  const pipeline =
    sync.status === "rejected" ? "rejected"
    : snap.phase === "failed" ? "failed"
    : snap.phase === "completed" ? "completed"
    : snap.phase === "running" || snap.phase === "stopping" ? "analysis running"
    : snap.phase === "pending" || snap.phase === "paused" ? "analysis pending"
    : sync.status === "validating" ? "validating"
    : sync.status === "validated" ? "validated"
    : sync.status === "received" ? "received"
    : "idle";

  return (
    <main className="layout">
      <section className="board-col" aria-label="Sandbox board">
        <div className="board-row-wrap">
          <EvalBar whiteCp={whiteEval?.cp ?? 0} whiteMate={whiteEval?.mate ?? null} hasEval={shown !== null} />
          <Board
            board={view?.board ?? []}
            legalMoves={view?.legalMoves ?? []}
            selected={null}
            lastMove={null}
            checkedKingSquare={null}
            orientation="white"
            previewBoard={null}
            onSquareClick={() => undefined}
            onDropMove={() => undefined}
            onSelectPiece={() => undefined}
          />
        </div>
        <p className="status-line" role="status" aria-live="polite">
          Pipeline: {pipeline} · Position ID: {sync.positionId}
        </p>
      </section>

      <aside className="side-col">
        <section className="panel" aria-label="Observation controls">
          <h2>Sandbox observation</h2>
          <p data-testid="source-status">Source: {observing ? "observing (simulator)" : "stopped"}</p>
          <p data-testid="position-id">Position ID: {sync.positionId}</p>
          <p data-testid="pipeline-status">Pipeline: {pipeline}</p>
          <div className="btn-row">
            <button
              type="button"
              data-testid="obs-start-btn"
              onClick={() => { sourceRef.current?.start(); setObserving(true); }}
              disabled={observing}
            >
              Start observation
            </button>
            <button
              type="button"
              data-testid="obs-stop-btn"
              onClick={() => { sourceRef.current?.stop(); setObserving(false); }}
              disabled={!observing}
            >
              Stop observation
            </button>
            <button
              type="button"
              data-testid="reset-btn"
              onClick={() => sourceRef.current?.setPosition(START_FEN)}
            >
              Reset position
            </button>
            <button type="button" data-testid="sim-e4-btn" onClick={() => sourceRef.current?.setPosition("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1")}>
              Simulator: 1. e4
            </button>
            <button type="button" data-testid="sim-e5-btn" onClick={() => sourceRef.current?.setPosition("rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2")}>
              Simulator: 1…e5
            </button>
          </div>
          <label className="field">
            Inject FEN (validated by WASM)
            <input data-testid="sim-fen-input" value={manualFen} onChange={(e) => setManualFen(e.target.value)} />
          </label>
          <button type="button" data-testid="sim-inject-btn" onClick={() => sourceRef.current?.setPosition(manualFen)}>
            Inject position
          </button>
          {sync.error !== null && (
            <p data-testid="sync-error" role="alert" className="err">Sync error: {sync.error}</p>
          )}
          <p className="note" data-testid="sync-fen">FEN: {sync.currentFen ?? "—"}</p>
          <p className="note">
            Duplicates dropped: {sync.duplicatesDropped} · Stale dropped: {sync.staleDropped} · Rejected: {sync.rejected}
          </p>
        </section>

        <section className="panel" aria-label="Sandbox analysis">
          <h2>Auto-analysis</h2>
          <p data-testid="scheduler-phase">Phase: {snap.phase}</p>
          <div className="btn-row">
            <button type="button" data-testid="pause-btn" onClick={() => schedulerRef.current?.pause()}>Pause</button>
            <button type="button" data-testid="resume-btn" onClick={() => schedulerRef.current?.resume()}>Resume</button>
            <button type="button" data-testid="stop-analysis-btn" onClick={() => schedulerRef.current?.stop()}>Stop analysis</button>
          </div>
          {snap.error !== null && (
            <p data-testid="scheduler-error" role="alert" className="err">Error: {snap.error}</p>
          )}
          {shown !== null && (
            <div data-testid="sandbox-output" aria-live="polite">
              <p data-testid="sb-best">Best move: {shown.bestMove ?? "(none)"}</p>
              <p data-testid="sb-eval">Evaluation: {formatEval(whiteEval?.cp ?? 0, whiteEval?.mate ?? null)} (white) · raw side-to-move {shown.mateInMoves !== null ? `mate ${shown.mateInMoves}` : `${shown.scoreCp} cp`}</p>
              <p data-testid="sb-depth">Depth: {snap.result?.completedDepth ?? shown.depth}</p>
              <p data-testid="sb-nodes">Nodes: {shown.nodes + shown.qnodes}</p>
              <p data-testid="sb-nps">NPS: {shown.nps}</p>
              <p data-testid="sb-pv">PV: {shown.principalVariation.join(" ")}</p>
            </div>
          )}
          <p className="note" data-testid="sb-metrics">
            Validation→search: {snap.metrics.validationsToSearchStartMs ?? "—"} ms · Search: {snap.metrics.searchMs ?? "—"} ms · Cancel: {snap.metrics.cancelLatencyMs ?? "—"} ms · Searches: {snap.metrics.searchesStarted} · Stale rejected: {snap.metrics.staleRejected}
          </p>
          <p className="note">Material+PST evaluation (M6), centipawns side-to-move; bar is white-relative. Cancel latency ≤ one depth slice.</p>
        </section>
      </aside>
    </main>
  );
}
