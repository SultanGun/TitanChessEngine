import { StrictMode, useState } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app/App";
import { PlayApp } from "./app/PlayApp";
import { ReviewApp } from "./app/ReviewApp";
import { SandboxApp } from "./sandbox/SandboxApp";
import "./styles/main.css";

function Root(): React.JSX.Element {
  const [mode, setMode] = useState<"manual" | "sandbox" | "review" | "play">(() => {
    if (typeof location === "undefined") return "manual";
    if (location.hash === "#sandbox") return "sandbox";
    if (location.hash === "#review") return "review";
    if (location.hash === "#play") return "play";
    return "manual";
  });
  const sandbox = mode === "sandbox";
  const review = mode === "review";
  const play = mode === "play";
  return (
    <>
      <nav className="mode-nav" aria-label="Application mode">
        <button
          type="button"
          data-testid="mode-manual-btn"
          aria-pressed={mode === "manual"}
          onClick={() => { setMode("manual"); location.hash = ""; }}
        >
          Manual analysis (M5)
        </button>
        <button
          type="button"
          data-testid="mode-sandbox-btn"
          aria-pressed={sandbox}
          onClick={() => { setMode("sandbox"); location.hash = "sandbox"; }}
        >
          Position intelligence sandbox (M7)
        </button>
        <button
          type="button"
          data-testid="mode-review-btn"
          aria-pressed={review}
          onClick={() => { setMode("review"); location.hash = "review"; }}
        >
          Game review (M8)
        </button>
        <button
          type="button"
          data-testid="mode-play-btn"
          aria-pressed={play}
          onClick={() => { setMode("play"); location.hash = "play"; }}
        >
          Play vs TITAN (M11)
        </button>
      </nav>
      {play ? <PlayApp key="play" /> : review ? <ReviewApp key="review" /> : sandbox ? <SandboxApp key="sandbox" /> : <App key="manual" />}
    </>
  );
}

const rootEl = document.getElementById("root");
if (!rootEl) {
  throw new Error("missing #root element");
}

createRoot(rootEl).render(
  <StrictMode>
    <Root />
  </StrictMode>,
);
