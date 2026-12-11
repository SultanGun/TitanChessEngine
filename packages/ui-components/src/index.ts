/**
 * Shared UI component types. Concrete components land with the board UI in
 * M2+ (see `docs/roadmap.md`); this package currently only pins the props
 * contract so `apps/web` and future components agree.
 */

export interface BoardTheme {
  readonly lightSquare: string;
  readonly darkSquare: string;
  readonly highlight: string;
}

export const DEFAULT_BOARD_THEME: BoardTheme = {
  lightSquare: "#f0d9b5",
  darkSquare: "#b58863",
  highlight: "#829769",
};
