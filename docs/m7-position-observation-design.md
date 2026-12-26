# M7 position observation design

`PositionSource` interface (`start/stop/subscribe/getCurrentPosition/
dispose`) emits `{revision, fen, observedAt}` events with per-source
monotonic revisions. Only implementation: `SimulatorSource` (controlled,
in-app, authorized inputs only — see product boundary in the audit doc).
React components never touch the source directly; the sandbox App wires
source → synchronizer → scheduler in one effect with full unsubscribe/
dispose cleanup (StrictMode-safe: single subscription set, disposed on
unmount, worker terminated).

Duplicate suppression happens at two layers: synchronizer revision +
canonical-FEN dedup (after WASM validation), and scheduler
positionId dedup.
