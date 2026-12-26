export interface PromotionDialogProps {
  readonly onPick: (piece: "q" | "r" | "b" | "n") => void;
  readonly onCancel: () => void;
}

export function PromotionDialog(props: PromotionDialogProps): React.JSX.Element {
  const options = [
    { key: "q" as const, label: "Queen", glyph: "♕" },
    { key: "r" as const, label: "Rook", glyph: "♖" },
    { key: "b" as const, label: "Bishop", glyph: "♗" },
    { key: "n" as const, label: "Knight", glyph: "♘" },
  ];
  return (
    <div className="promo-backdrop" role="dialog" aria-modal="true" aria-label="Choose promotion piece">
      <div className="promo-box">
        <p>Promote to:</p>
        <div className="promo-row">
          {options.map((o) => (
            <button
              key={o.key}
              type="button"
              data-testid={`promo-${o.key}`}
              aria-label={o.label}
              onClick={() => props.onPick(o.key)}
            >
              {o.glyph} {o.label}
            </button>
          ))}
          <button type="button" data-testid="promo-cancel" onClick={props.onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
}
