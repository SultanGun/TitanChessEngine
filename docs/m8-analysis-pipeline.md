# M8 analysis pipeline

`GameAnalysisRunner`: sequential bounded queue (one position at a time
through WorkerEngineClient), configurable depth/nodes, pause/resume/
cancel, results keyed by ply index, cache on (fen,depth,nodes).
Terminal roots return bestMove null from the engine itself. M6 TT is
enabled in production paths; scores are side-to-move cp (mate separate);
the UI converts to white-relative for bar/graph via lib/eval and shows
the raw value alongside. Stale protection inherits M4/M7 (monotonic
requestIds + position change invalidates).
