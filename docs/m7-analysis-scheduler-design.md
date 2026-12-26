# M7 analysis scheduler design

`AnalysisScheduler` consumes synchronizer `validated` emissions:
debounce (150 ms default, timer reset per new position) → run newest
job only. Previous running search is cancelled first; stale-drop is
enforced by positionId checks plus the client's monotonic requestIds.
Phases: idle/pending/running/stopping/completed/failed/paused — the
dashboard pipeline label distinguishes received/validating/validated/
pending/running/completed/cancelled(stopped result)/failed explicitly.

Cancellation honesty: WASM search is synchronous per depth slice, so
CANCEL between slices bounds latency to one slice (measured 0.2–3 s at
depth 12 in Chrome; ~0.6 s in E2E). Worker failure: client disposed and
recreated via factory on next job (recovery tested in unit + E2E
refresh/restart cycles). Pause stops scheduling (running search keeps
going until it finishes or is stopped explicitly); resume schedules the
pending position. Metrics: validation→start ms, search ms, cancel
latency ms, duplicate/stale counters, searches started.
