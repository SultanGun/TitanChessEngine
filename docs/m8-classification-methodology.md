# M8 classification methodology

For move i by side S: loss = evalBefore(S) − evalAfter(S→flipped), cp.
Mate scores use proxy 100000−100·plies (sign aware). Thresholds
(configurable): Best ≤10 (and equals engine best), Excellent ≤25,
Good ≤60, Inaccuracy ≤150, Mistake ≤400, else Blunder. Forced when only
one legal move. Unanalysed when before/after/best missing — never
guessed. Deterministic for identical inputs. These are TITAN's own
transparent heuristics over a material+PST evaluator — explicitly NOT
equivalent to any commercial platform's labels.
