export interface MoveListProps {
  /** SAN for each played move (from authoritative apply). */
  readonly sanMoves: readonly string[];
  readonly currentIndex: number;
  readonly onNavigate: (index: number) => void;
}

/** Numbered pairs; index 0 = root position (before any move). */
export function MoveList(props: MoveListProps): React.JSX.Element {
  const rows: { n: number; white?: string | undefined; black?: string | undefined }[] = [];
  for (let i = 0; i < props.sanMoves.length; i += 2) {
    rows.push({ n: i / 2 + 1, white: props.sanMoves[i], black: props.sanMoves[i + 1] });
  }
  const cell = (text: string | undefined, moveIndex: number, key: string): React.JSX.Element => (
    <button
      key={key}
      type="button"
      data-testid={`movelist-${moveIndex}`}
      className={moveIndex === props.currentIndex ? "mv-current" : "mv-cell"}
      aria-current={moveIndex === props.currentIndex ? "true" : undefined}
      onClick={() => props.onNavigate(moveIndex)}
      disabled={text === undefined}
    >
      {text ?? "…"}
    </button>
  );
  return (
    <ol className="movelist" aria-label="Move history">
      {rows.map((r) => (
        <li key={r.n} className="mv-row">
          <span className="mv-num">{r.n}.</span>
          {cell(r.white, (r.n - 1) * 2 + 1, `w${r.n}`)}
          {cell(r.black, (r.n - 1) * 2 + 2, `b${r.n}`)}
        </li>
      ))}
      {rows.length === 0 && <li className="mv-empty">No moves yet</li>}
    </ol>
  );
}
