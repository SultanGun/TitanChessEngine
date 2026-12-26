export interface EvalPoint {
  readonly depth: number;
  /** White-relative clamped cp for plotting (mate saturates). */
  readonly cp: number;
  readonly mate: number | null;
}

export interface EvalGraphProps {
  readonly points: readonly EvalPoint[];
}

/** Lightweight SVG graph of completed-iteration scores (white-relative). */
export function EvalGraph(props: EvalGraphProps): React.JSX.Element {
  const pts = props.points;
  if (pts.length < 1) {
    return <p className="graph-empty" data-testid="eval-graph-empty">No search data yet</p>;
  }
  const W = 280;
  const H = 64;
  const xs = (i: number): number => (pts.length === 1 ? W / 2 : (i / (pts.length - 1)) * (W - 8) + 4);
  const ys = (cp: number): number => {
    const clamped = Math.max(-600, Math.min(600, cp));
    return H / 2 - (clamped / 600) * (H / 2 - 4);
  };
  const line = pts.map((p, i) => `${xs(i).toFixed(1)},${ys(p.cp).toFixed(1)}`).join(" ");
  return (
    <svg
      className="eval-graph"
      viewBox={`0 0 ${W} ${H}`}
      role="img"
      aria-label="Evaluation by depth"
      data-testid="eval-graph"
    >
      <line x1="0" y1={H / 2} x2={W} y2={H / 2} className="graph-zero" />
      <polyline points={line} className="graph-line" fill="none" />
      {pts.map((p, i) => (
        <circle key={p.depth} cx={xs(i)} cy={ys(p.cp)} r="2.5" className="graph-dot" />
      ))}
    </svg>
  );
}
