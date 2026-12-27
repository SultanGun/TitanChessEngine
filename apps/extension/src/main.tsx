import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

import "../../web/src/styles/main.css";

import { App } from "../../web/src/app/App";
import { PlayApp } from "../../web/src/app/PlayApp";
import { ReviewApp } from "../../web/src/app/ReviewApp";
import { DEFAULT_STATE, loadState, saveState, type ExtState } from "./storage";

type Screen = "home" | "training" | "review" | "settings" | "play";

function ExtensionRoot(): React.JSX.Element {
  const [screen, setScreen] = useState<Screen>("home");
  const [state, setState] = useState<ExtState>(DEFAULT_STATE);
  const [ready, setReady] = useState<boolean>(false);

  useEffect(() => {
    let alive = true;
    void loadState().then((s) => {
      if (alive) {
        setState(s);
        setReady(true);
      }
    });
    return () => { alive = false; };
  }, []);

  async function persist(next: ExtState): Promise<void> {
    setState(next);
    await saveState(next);
  }

  return (
    <>
      <nav className="mode-nav ext-nav" aria-label="TITAN extension screens">
        <strong>TITAN</strong>
        <button type="button" data-testid="ext-home-btn" aria-pressed={screen === "home"} onClick={() => setScreen("home")}>Home</button>
        <button type="button" data-testid="ext-training-btn" aria-pressed={screen === "training"} onClick={() => setScreen("training")}>Training</button>
        <button type="button" data-testid="ext-review-btn" aria-pressed={screen === "review"} onClick={() => setScreen("review")}>PGN Review</button>
        <button type="button" data-testid="ext-play-btn" aria-pressed={screen === "play"} onClick={() => setScreen("play")}>Play vs TITAN</button>
        <button type="button" data-testid="ext-settings-btn" aria-pressed={screen === "settings"} onClick={() => setScreen("settings")}>Settings</button>
      </nav>

      {screen === "home" && (
        <main className="layout ext-home">
          <section className="panel">
            <h1>TITAN Chess — Training &amp; Review</h1>
            <p data-testid="ext-status">{ready ? "Ready. Engine loads on demand in the training workspace." : "Loading local settings…"}</p>
            <p>
              Standalone workspace for authorized training and post-game review.
              This extension never accesses web pages or chess sites, and all
              analysis runs locally in your browser.
            </p>
            <div className="btn-row">
              <button type="button" data-testid="ext-home-training" onClick={() => setScreen("training")}>Open training board</button>
              <button type="button" data-testid="ext-home-review" onClick={() => setScreen("review")}>Review a PGN</button>
              <button type="button" data-testid="ext-home-settings" onClick={() => setScreen("settings")}>Settings</button>
            </div>
            {state.recentGames.length > 0 && (
              <p className="note">
                Recent: {state.recentGames[0]?.white} vs {state.recentGames[0]?.black} ({state.recentGames[0]?.result})
              </p>
            )}
          </section>
        </main>
      )}

      {screen === "training" && <App key="ext-training" />}
      {screen === "play" && <PlayApp key="ext-play" />}

      {screen === "review" && <ReviewApp key="ext-review" />}

      {screen === "settings" && (
        <main className="layout ext-settings">
          <section className="panel" aria-label="Settings">
            <h2>Settings (local only)</h2>
            <label className="field">
              Default search depth
              <input
                data-testid="set-depth"
                type="number" min={1} max={12}
                value={state.settings.depth}
                onChange={(e) => {
                  const v = Math.max(1, Math.min(12, Number(e.target.value) || 4));
                  void persist({ ...state, settings: { ...state.settings, depth: v } });
                }}
              />
            </label>
            <label className="field">
              Saved positions ({state.savedPositions.length})
              <span className="note">{state.savedPositions[0] ?? "none saved yet"}</span>
            </label>
            <button
              type="button"
              data-testid="set-reset-btn"
              onClick={() => void persist(DEFAULT_STATE)}
            >
              Reset local data
            </button>
            <p className="note">
              Stored locally in this browser only (schema v{state.schema}). Nothing is
              transmitted anywhere.
            </p>
          </section>
        </main>
      )}
    </>
  );
}

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("missing #root element");
}

createRoot(rootEl).render(
  <StrictMode>
    <ExtensionRoot />
  </StrictMode>,
);
