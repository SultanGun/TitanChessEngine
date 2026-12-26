# M8 review dashboard

`ReviewApp` (`#review` mode): board + white-relative eval bar, PGN
import (textarea + .pgn file), metadata (players/result/event/date),
numbered SAN move list with classification chips + comments + click
navigation, keyboard nav buttons (first/prev/next/last), analysis
controls (depth, analyze/pause/resume/cancel, progress), white-relative
eval graph (clickable points, grey = unanalysed, mate saturates),
filters (all/inaccuracy/mistake/blunder/unanalysed), exports (original
PGN byte-faithful from stored raw text, annotated PGN with TITAN labels
in comments, text summary). Original data and TITAN annotations are
visually distinct (labels in comments/chips). M5 manual + M7 sandbox
modes unchanged.
