//! Transposition table. **Not implemented in M2** (deliberately deferred):
//! search results must stay reproducible without hash-table effects, and the
//! M2 acceptance criteria do not require a TT. A future TT will be keyed on
//! `Position::zobrist_key` and must preserve the exact-score/PV semantics
//! documented in `docs/m2-search-design.md` before it can land.
