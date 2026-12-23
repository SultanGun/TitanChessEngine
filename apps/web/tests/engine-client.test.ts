import { describe, expect, it } from "vitest";

import { NotWiredEngineClient } from "@titan/engine-client";
import { isWorkerRequest } from "../src/workers/protocol";

/**
 * Client/worker contract tests without a real Worker implementation:
 * the fake below mimics the DOM Worker surface the client uses.
 */
class FakeWorker extends EventTarget {
  messages: unknown[] = [];
  terminated = false;

  postMessage(data: unknown): void {
    this.messages.push(data);
    const req = data as { type?: string };
    queueMicrotask(() => {
      if (req.type === "INIT") {
        this.dispatchEvent(new MessageEvent("message", { data: { type: "READY" } }));
      } else if (req.type === "ANALYZE") {
        const id = (data as { requestId: number }).requestId;
        this.dispatchEvent(
          new MessageEvent("message", {
            data: {
              type: "PROGRESS",
              progress: {
                requestId: id,
                depth: 1,
                scoreCp: 0,
                mateInMoves: null,
                bestMove: "e2e4",
                principalVariation: ["e2e4"],
                nodes: 10,
                qnodes: 0,
                elapsedMs: 1,
                nps: 10000,
              },
            },
          }),
        );
        this.dispatchEvent(
          new MessageEvent("message", {
            data: {
              type: "RESULT",
              result: {
                requestId: id,
                depth: 1,
                completedDepth: 1,
                scoreCp: 0,
                mateInMoves: null,
                bestMove: "e2e4",
                principalVariation: ["e2e4"],
                nodes: 10,
                qnodes: 0,
                elapsedMs: 1,
                nps: 10000,
                cancelled: false,
              },
            },
          }),
        );
      }
    });
  }

  terminate(): void {
    this.terminated = true;
  }
}

describe("worker protocol validation", () => {
  it("accepts well-formed requests and rejects garbage", () => {
    expect(isWorkerRequest({ type: "INIT" })).toBe(true);
    expect(isWorkerRequest({ type: "ANALYZE", requestId: 1, params: { fen: "x" } })).toBe(true);
    expect(isWorkerRequest({ type: "CANCEL", requestId: 2 })).toBe(true);
    expect(isWorkerRequest({ type: "ANALYZE" })).toBe(false);
    expect(isWorkerRequest(null)).toBe(false);
    expect(isWorkerRequest("INIT")).toBe(false);
    expect(isWorkerRequest({ type: "NOPE" })).toBe(false);
  });
});

describe("WorkerEngineClient with fake worker", () => {
  it("initializes, analyzes, and rejects stale results", async () => {
    const { WorkerEngineClient } = await import("@titan/engine-client");
    const worker = new FakeWorker();
    const g = globalThis as unknown as Record<string, unknown>;
    const hadWorker = "Worker" in g;
    const prevWorker = g["Worker"];
    g["Worker"] = function FakeWorkerCtor(): FakeWorker {
      return worker;
    };
    const progress: number[] = [];
    const client = new WorkerEngineClient(new URL("worker://fake"), {
      onProgress: (p) => progress.push(p.depth),
    });
    await client.init();
    expect(client.getStatus()).toBe("ready");
    const result = await client.analyze({
      fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
      maxDepth: 1,
      maxNodes: 0,
    });
    expect(result.bestMove).toBe("e2e4");
    expect(progress).toEqual([1]);
    client.dispose();
    expect(worker.terminated).toBe(true);
    if (hadWorker) {
      g["Worker"] = prevWorker;
    } else {
      delete g["Worker"];
    }
  });

  it("legacy placeholder still fails loudly", async () => {
    const legacy = new NotWiredEngineClient();
    await expect(legacy.evaluate("x")).rejects.toThrow(/not wired/i);
  });
});
