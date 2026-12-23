import { useEffect, useRef, useState } from "react";
import { START_FEN } from "@titan/chess-types";
import {
  WorkerEngineClient,
  type AnalysisProgress,
  type AnalysisResult,
  type EngineStatus,
} from "@titan/engine-client";

function formatScore(r: { scoreCp: number; mateInMoves: number | null }): string {
  if (r.mateInMoves !== null) return `mate ${r.mateInMoves > 0 ? "+" : ""}${r.mateInMoves}`;
  const pawns = (r.scoreCp / 100).toFixed(2);
  return `${r.scoreCp > 0 ? "+" : ""}${pawns} (material, side-to-move)`;
}

/**
 * Minimal analysis screen (M4). Engine runs in a Web Worker over WASM;
 * the main thread only renders state. Evaluation is material-only
 * centipawns from the side-to-move perspective — labelled as such.
 */
export function App() {
  const clientRef = useRef<WorkerEngineClient | null>(null);
  const [status, setStatus] = useState<EngineStatus>("idle");
  const [fen, setFen] = useState<string>(START_FEN);
  const [fenError, setFenError] = useState<string | null>(null);
  const [depth, setDepth] = useState<number>(4);
  const [maxNodes, setMaxNodes] = useState<number>(0);
  const [progress, setProgress] = useState<AnalysisProgress | null>(null);
  const [result, setResult] = useState<AnalysisResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const client = new WorkerEngineClient(
      () =>
        new Worker(new URL("../workers/engine-worker.ts", import.meta.url), {
          type: "module",
        }),
      {
        onStatus: setStatus,
        onProgress: setProgress,
        onResult: setResult,
        onError: (e) => setError(e.message),
      },
    );
    clientRef.current = client;
    void client.init().catch((e: unknown) => {
      setError(e instanceof Error ? e.message : "init failed");
    });
    return () => client.dispose();
  }, []);

  const analyzing = status === "analyzing" || status === "stopping";

  async function onAnalyze(): Promise<void> {
    const client = clientRef.current;
    if (!client) return;
    setError(null);
    setFenError(null);
    setResult(null);
    setProgress(null);
    const validation = await client.validateFen(fen.trim());
    if (!validation.ok) {
      setFenError(validation.error);
      return;
    }
    try {
      const r = await client.analyze({ fen: validation.fen, maxDepth: depth, maxNodes });
      setResult(r);
    } catch (e) {
      setError(e instanceof Error ? e.message : "analysis failed");
    }
  }

  function onStop(): void {
    clientRef.current?.cancel();
  }

  const shown = result ?? progress;

  return (
    <main>
      <h1>TITAN Chess Engine</h1>
      <p data-testid="engine-status">Engine: {status}</p>

      <label>
        FEN{" "}
        <input
          data-testid="fen-input"
          value={fen}
          onChange={(e) => setFen(e.target.value)}
          size={72}
        />
      </label>
      {fenError !== null && (
        <p data-testid="fen-error" role="alert">
          Invalid FEN: {fenError}
        </p>
      )}

      <label>
        Depth{" "}
        <input
          data-testid="depth-input"
          type="number"
          min={1}
          max={12}
          value={depth}
          onChange={(e) => setDepth(Number(e.target.value))}
        />
      </label>
      <label>
        Max nodes (0 = uncapped){" "}
        <input
          data-testid="nodes-input"
          type="number"
          min={0}
          value={maxNodes}
          onChange={(e) => setMaxNodes(Number(e.target.value))}
        />
      </label>

      <button data-testid="analyze-btn" onClick={() => void onAnalyze()} disabled={status === "loading" || status === "error"}>
        Analyze
      </button>
      <button data-testid="stop-btn" onClick={onStop} disabled={!analyzing}>
        Stop
      </button>

      {error !== null && (
        <p data-testid="engine-error" role="alert">
          Error: {error}
        </p>
      )}

      {shown !== null && (
        <section data-testid="analysis-output">
          <p data-testid="best-move">Best move: {shown.bestMove ?? "(none)"}</p>
          <p data-testid="eval-score">Evaluation: {formatScore(shown)}</p>
          <p data-testid="completed-depth">
            Depth: {result !== null ? result.completedDepth : progress?.depth ?? 0}
          </p>
          <p data-testid="nodes">Nodes: {shown.nodes + shown.qnodes}</p>
          <p data-testid="nps">NPS: {shown.nps}</p>
          <p data-testid="pv">PV: {shown.principalVariation.join(" ")}</p>
          <p data-testid="eval-note">
            Material-only evaluation in centipawns from the side-to-move perspective —
            not positional or NNUE evaluation.
          </p>
        </section>
      )}
    </main>
  );
}
