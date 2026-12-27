# M10 accessibility report

- All interactive elements are native `<button>`/`<input>`/`<select>`
  (keyboard reachable), with visible `:focus-visible` outlines.
- Board squares carry `aria-label` including piece identity ("e2 P");
  legal destinations also get a non-color dot marker; selection uses
  ring + state, not color alone.
- Status regions use `aria-live="polite"`; eval bar is `role=meter`
  with numeric value; errors use `role=alert`.
- Contrast: text #e8eaee on #14161a (high), muted #9aa3b2 on panels
  checked acceptable for secondary text; focus ring #ffd166 visible on
  both themes.
- Limitation: piece glyphs rely on system fonts (screen readers get
  FEN-letter labels from aria-labels regardless).
