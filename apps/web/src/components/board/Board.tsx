import type { DragEvent } from "react";

export type Orientation = "white" | "black";

export interface BoardProps {
  /** 64 entries a1..h8: FEN piece char or "". */
  readonly board: readonly string[];
  readonly legalMoves: readonly string[];
  readonly selected: string | null;
  readonly lastMove: readonly [string, string] | null;
  readonly checkedKingSquare: string | null;
  readonly orientation: Orientation;
  readonly previewBoard: readonly string[] | null;
  readonly onSquareClick: (square: string) => void;
  readonly onDropMove: (from: string, to: string) => void;
  readonly onSelectPiece: (square: string) => void;
}

export function squareName(index: number): string {
  const file = String.fromCharCode(97 + (index % 8));
  return `${file}${Math.floor(index / 8) + 1}`;
}

export function squareIndex(name: string): number {
  const file = name.charCodeAt(0) - 97;
  const rank = Number(name[1]) - 1;
  return rank * 8 + file;
}

const GLYPH: Record<string, string> = {
  K: "♔", Q: "♕", R: "♖", B: "♗", N: "♘", P: "♙",
  k: "♚", q: "♛", r: "♜", b: "♝", n: "♞", p: "♟",
};

export function pieceGlyph(ch: string): string {
  return GLYPH[ch] ?? "";
}

export function Board(props: BoardProps): React.JSX.Element {
  const { board, orientation } = props;
  const shown = props.previewBoard ?? board;
  const files = orientation === "white" ? [0, 1, 2, 3, 4, 5, 6, 7] : [7, 6, 5, 4, 3, 2, 1, 0];
  const ranks = orientation === "white" ? [7, 6, 5, 4, 3, 2, 1, 0] : [0, 1, 2, 3, 4, 5, 6, 7];

  const destinations = new Set<string>();
  if (props.selected !== null) {
    for (const m of props.legalMoves) {
      if (m.startsWith(props.selected) && m.length >= 4) destinations.add(m.slice(2, 4));
    }
  }

  function onDragStart(e: DragEvent, sq: string): void {
    e.dataTransfer.setData("text/plain", sq);
    props.onSelectPiece(sq);
  }

  function onDrop(e: DragEvent, to: string): void {
    e.preventDefault();
    const from = e.dataTransfer.getData("text/plain");
    if (from && from !== to) props.onDropMove(from, to);
  }

  return (
    <div className="board-wrap" role="grid" aria-label="Chess board">
      {ranks.map((rank) => (
        <div className="board-row" key={rank} role="row">
          <span className="coord coord-rank" aria-hidden="true">{rank + 1}</span>
          {files.map((file) => {
            const idx = rank * 8 + file;
            const sq = squareName(idx);
            const piece = shown[idx] ?? "";
            const dark = (file + rank) % 2 === 0;
            const classes = [
              "square",
              dark ? "sq-dark" : "sq-light",
              props.selected === sq ? "sq-selected" : "",
              destinations.has(sq) ? "sq-legal" : "",
              props.lastMove !== null && (props.lastMove[0] === sq || props.lastMove[1] === sq) ? "sq-last" : "",
              props.checkedKingSquare === sq ? "sq-check" : "",
            ].filter(Boolean).join(" ");
            return (
              <button
                key={sq}
                type="button"
                role="gridcell"
                data-square={sq}
                data-testid={`square-${sq}`}
                className={classes}
                aria-label={`${sq}${piece ? ` ${piece}` : ""}`}
                onClick={() => props.onSquareClick(sq)}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => onDrop(e, sq)}
              >
                <span
                  className={`piece piece-${piece.toUpperCase() === piece ? "white" : "black"}`}
                  draggable={piece !== ""}
                  onDragStart={(e) => onDragStart(e, sq)}
                >
                  {pieceGlyph(piece)}
                </span>
                {destinations.has(sq) && piece === "" && <span className="dot" aria-hidden="true" />}
              </button>
            );
          })}
        </div>
      ))}
      <div className="board-files" aria-hidden="true">
        <span className="coord-spacer" />
        {files.map((f) => (
          <span key={f} className="coord">{String.fromCharCode(97 + f)}</span>
        ))}
      </div>
    </div>
  );
}
