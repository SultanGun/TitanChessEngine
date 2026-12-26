# M7 performance report (measured, Chrome 159 headless, this machine)

Pipeline latencies observed in the bounded CDP E2E (wall-clock incl.
polling granularity; engine-reported numbers are tighter):

- Observation → validated: positionId advances within one poll cycle
  (~200–700 ms in probes incl. worker round-trip).
- Validation → search start: debounce 150 ms + worker queueing; search
  itself at depth 4 startpos completes in ~0.2 s end-to-end (M6 native
  node counts identical: 3623 nodes startpos d4).
- Cancellation: 214 ms – 3 s depending on the in-flight depth slice
  (documented bound, not instant).
- Duplicate/stale handling: rapid e4→e5 settles on the newest revision;
  stale validations dropped (unit-proven) and superseded analyses
  invalidated (positionId) — see m7-test-report.
- Main thread: responsiveness probes 1–5 ms during analysis (search is
  in the worker); no re-render loops observed (single subscription set,
  dispose on unmount; repeated start/stop cycles verified in E2E).

No worker leaks observed across restart cycles/refresh in E2E (single
worker per engine client, terminated on dispose). Memory behaviour not
instrumented beyond lifecycle correctness.
