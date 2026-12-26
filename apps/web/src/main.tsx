import { StrictMode, useState } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app/App";
import { SandboxApp } from "./sandbox/SandboxApp";
import "./styles/main.css";

function Root(): React.JSX.Element {
  const [sandbox, setSandbox] = useState<boolean>(
    () => typeof location !== "undefined" && location.hash === "#sandbox",
  );
  return (
    <>
      <nav className="mode-nav" aria-label="Application mode">
        <button
          type="button"
          data-testid="mode-manual-btn"
          aria-pressed={!sandbox}
          onClick={() => { setSandbox(false); location.hash = ""; }}
        >
          Manual analysis (M5)
        </button>
        <button
          type="button"
          data-testid="mode-sandbox-btn"
          aria-pressed={sandbox}
          onClick={() => { setSandbox(true); location.hash = "sandbox"; }}
        >
          Position intelligence sandbox (M7)
        </button>
      </nav>
      {sandbox ? <SandboxApp key="sandbox" /> : <App key="manual" />}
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
