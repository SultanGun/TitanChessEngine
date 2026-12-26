import { formatEval, whiteFill } from "../../lib/eval";

export interface EvalBarProps {
  readonly whiteCp: number;
  readonly whiteMate: number | null;
  readonly hasEval: boolean;
}

/** Vertical white-relative evaluation bar (white fill from bottom). */
export function EvalBar(props: EvalBarProps): React.JSX.Element {
  const fill = props.hasEval ? whiteFill(props.whiteCp, props.whiteMate) : 0.5;
  return (
    <div className="evalbar-wrap">
      <div
        className="evalbar"
        role="meter"
        aria-label="Evaluation (material, white-relative)"
        aria-valuemin={-100}
        aria-valuemax={100}
        aria-valuenow={Math.round((fill - 0.5) * 200)}
        data-testid="eval-bar"
      >
        <div className="evalbar-white" style={{ height: `${fill * 100}%` }} />
      </div>
      <span className="evalbar-label" data-testid="eval-bar-label">
        {props.hasEval ? formatEval(props.whiteCp, props.whiteMate) : "—"}
      </span>
    </div>
  );
}
