import { START_FEN, squareName } from "@titan/chess-types";

/**
 * M0/M1 placeholder shell. The interactive board, worker wiring and analysis
 * UI are M2+ work (see `docs/roadmap.md`); this component only proves the
 * workspace, strict TS and Vite pipeline end to end.
 */
export function App() {
  return (
    <main>
      <h1>TITAN Chess Engine</h1>
      <p>Workspace scaffold — engine analysis UI arrives in M2.</p>
      <p>
        Start position: <code>{START_FEN}</code>
      </p>
      <p>Square 28 is {squareName(28)}.</p>
    </main>
  );
}
