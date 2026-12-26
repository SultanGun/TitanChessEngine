import { describe, expect, it, vi } from "vitest";

import { SimulatorSource } from "../src/sandbox/PositionSource";
import { PositionSynchronizer, type Validator } from "../src/sandbox/synchronizer";
import { AnalysisScheduler } from "../src/sandbox/scheduler";

const START = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const E4 = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";

function fakeValidator(ok: (fen: string) => boolean): Validator {
  return {
    async validate(fen: string) {
      return ok(fen)
        ? { ok: true, fen, sideToMove: fen.includes(" b ") ? "black" : "white" }
        : { ok: false, error: "invalid FEN (fake)" };
    },
  };
}

describe("SimulatorSource", () => {
  it("emits monotonically increasing revisions and dedupes via sync layer", async () => {
    const src = new SimulatorSource(START);
    const seen: number[] = [];
    src.subscribe((e) => seen.push(e.revision));
    src.start();
    src.setPosition(E4);
    src.setPosition(E4);
    expect(seen).toEqual([1, 2, 3]);
    expect(src.getCurrentPosition()?.fen).toBe(E4);
    src.dispose();
  });
});

describe("PositionSynchronizer", () => {
  it("validates, dedupes, rejects invalid, preserves state", async () => {
    const sync = new PositionSynchronizer(fakeValidator((f) => f !== "bad"));
    const states: string[] = [];
    sync.subscribe((s) => states.push(s.status));
    sync.submit(1, START);
    await vi.waitFor(() => expect(sync.getState().status).toBe("validated"));
    expect(sync.getState().positionId).toBe(1);
    // duplicate FEN with newer revision: validated, then canonically deduped
    // (positionId does not advance; duplicatesDropped increments).
    expect(sync.submit(2, START)).not.toBeNull();
    await new Promise((r) => setTimeout(r, 30));
    expect(sync.getState().duplicatesDropped).toBeGreaterThan(0);
    expect(sync.getState().positionId).toBe(1);
    // out-of-order revision: dropped
    expect(sync.submit(1, E4)).toBeNull();
    // invalid: rejected, previous FEN preserved
    sync.submit(3, "bad");
    await vi.waitFor(() => expect(sync.getState().status).toBe("rejected"));
    expect(sync.getState().currentFen).toBe(START);
    expect(sync.getState().rejected).toBe(1);
  });

  it("drops stale validation results (newer submission wins)", async () => {
    let release: (() => void) | undefined = undefined;
    const slow: Validator = {
      async validate(fen: string) {
        if (fen === START) {
          await new Promise<void>((r) => { release = r; });
        }
        return { ok: true, fen, sideToMove: "white" as const };
      },
    };
    const sync = new PositionSynchronizer(slow);
    sync.submit(1, START);
    sync.submit(2, E4);
    await vi.waitFor(() => expect(sync.getState().currentFen).toBe(E4));
    (release as (() => void) | undefined)?.();
    await new Promise((r) => setTimeout(r, 50));
    expect(sync.getState().currentFen).toBe(E4);
    expect(sync.getState().staleDropped).toBeGreaterThan(0);
  });

  it("reset clears synchronization", async () => {
    const sync = new PositionSynchronizer(fakeValidator(() => true));
    sync.submit(1, START);
    await vi.waitFor(() => expect(sync.getState().status).toBe("validated"));
    sync.reset();
    expect(sync.getState()).toMatchObject({ status: "idle", currentFen: null, positionId: 0 });
  });
});

describe("AnalysisScheduler", () => {
  function fakeClient() {
    const client = {
      init: vi.fn(async () => undefined),
      analyze: vi.fn(async (p: { fen: string }) => ({
        requestId: 1, depth: 2, completedDepth: 2, scoreCp: 10, mateInMoves: null,
        bestMove: "e2e4", principalVariation: ["e2e4"], nodes: 100, qnodes: 0,
        elapsedMs: 1, nps: 1000, cancelled: false,
        fen: p.fen,
      })),
      cancel: vi.fn(),
      dispose: vi.fn(),
    };
    return client;
  }

  it("debounces and analyzes the newest validated position once", async () => {
    const client = fakeClient();
    const sched = new AnalysisScheduler({ makeClient: async () => client as never, debounceMs: 20 });
    sched.onSync({ status: "validated", currentFen: START, positionId: 1, lastRevision: 1, error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0 });
    sched.onSync({ status: "validated", currentFen: E4, positionId: 2, lastRevision: 2, error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0 });
    await vi.waitFor(() => expect(sched.getSnapshot().phase).toBe("completed"));
    expect(client.analyze).toHaveBeenCalledTimes(1);
    expect(client.analyze).toHaveBeenCalledWith(expect.objectContaining({ fen: E4 }));
    expect(sched.getSnapshot().metrics.searchesStarted).toBe(1);
    sched.dispose();
  });

  it("recovers from worker failure by recreating the client", async () => {
    const bad = {
      init: vi.fn(async () => undefined),
      analyze: vi.fn(async () => { throw new Error("worker died"); }),
      cancel: vi.fn(), dispose: vi.fn(),
    };
    const good = fakeClient();
    let calls = 0;
    const sched = new AnalysisScheduler({
      makeClient: async () => {
        calls += 1;
        return (calls === 1 ? bad : good) as never;
      },
      debounceMs: 5,
    });
    sched.onSync({ status: "validated", currentFen: START, positionId: 1, lastRevision: 1, error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0 });
    await vi.waitFor(() => expect(sched.getSnapshot().phase).toBe("failed"));
    expect(bad.dispose).toHaveBeenCalled();
    sched.onSync({ status: "validated", currentFen: E4, positionId: 2, lastRevision: 2, error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0 });
    await vi.waitFor(() => expect(sched.getSnapshot().phase).toBe("completed"));
    sched.dispose();
  });

  it("pause blocks scheduling until resume", async () => {
    const client = fakeClient();
    const sched = new AnalysisScheduler({ makeClient: async () => client as never, debounceMs: 10 });
    sched.pause();
    sched.onSync({ status: "validated", currentFen: START, positionId: 1, lastRevision: 1, error: null, duplicatesDropped: 0, staleDropped: 0, rejected: 0 });
    await new Promise((r) => setTimeout(r, 60));
    expect(client.analyze).not.toHaveBeenCalled();
    sched.resume();
    await vi.waitFor(() => expect(sched.getSnapshot().phase).toBe("completed"));
    sched.dispose();
  });
});
