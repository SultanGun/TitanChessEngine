/**
 * Background service worker (MV3): minimal, validated runtime messages.
 * Holds no engine state and performs no network I/O. No content scripts
 * are registered anywhere in this extension.
 */

interface PingMessage {
  readonly type: "PING";
}

function isPing(value: unknown): value is PingMessage {
  return (
    typeof value === "object" &&
    value !== null &&
    (value as Record<string, unknown>)["type"] === "PING"
  );
}

type RuntimeSender = unknown;
type RuntimeSendResponse = (response: unknown) => void;

interface SwGlobal {
  chrome?: {
    runtime?: {
      onMessage?: {
        addListener(fn: (msg: unknown, sender: RuntimeSender, sendResponse: RuntimeSendResponse) => boolean): void;
      };
    };
    sidePanel?: {
      setPanelBehavior?: (options: { openPanelOnActionClick: boolean }) => Promise<void>;
    };
  };
}

const sw = globalThis as unknown as SwGlobal;

sw.chrome?.sidePanel?.setPanelBehavior?.({ openPanelOnActionClick: true }).catch(() => undefined);

sw.chrome?.runtime?.onMessage?.addListener((message: unknown, _sender: RuntimeSender, sendResponse: RuntimeSendResponse) => {
  if (isPing(message)) {
    sendResponse({ type: "PONG", ok: true });
    return false;
  }
  sendResponse({ type: "ERROR", message: "unsupported message" });
  return false;
});

export {};
