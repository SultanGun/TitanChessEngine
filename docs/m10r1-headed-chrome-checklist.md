# M10.R1 headed Chrome manual verification — MANUAL VERIFICATION REQUIRED

The agent cannot perform the physical side-panel interaction.
A human must execute this exact procedure in a headed Chrome
(159.0.8154.113 here) and record PASS/FAIL per item with screenshots
(redact unrelated browser info). Until then this gate is OPEN.

A. Installation
1. Build: `pnpm --filter @titan/extension run build` (dist/ fresh).
2. chrome://extensions → Developer mode ON → Load unpacked →
   select `apps/extension/dist`. Screenshot the card.
3. Verify permissions shown are only sidePanel/storage, no hosts.

B. Side panel
4. Click TITAN action icon → side panel opens. Screenshot home.
5. Training tab → board shows startpos. Play e2→e4 (click-click).
6. FEN paste a custom legal FEN → Load → board updates.
7. Analyze → bestmove/PV appear. Start deep analysis → Stop →
   status returns cleanly (≤ one depth slice later).

C. PGN review
8. Review tab: import the sample PGN from ReviewApp default text.
9. Navigate next/prev; board+FEN match moves.
10. Analyze game → progress completes; labels + graph visible.
11. Export annotated PGN → file downloads.

D. Persistence & recovery
12. Settings: set depth 7 → reload extension (chrome://extensions
    reload button) → reopen panel → depth still 7.
13. Inject invalid PGN → error shown, previous game remains.
14. Corrupt test (optional): DevTools → Application → clear
    extension storage key → reload → defaults, no crash.

E. Permission boundary
15. chrome://extensions → TITAN → Details: confirm no host
    permissions, no content scripts listed.

Record: date, Chrome version, extension version (action tooltip),
per-item PASS/FAIL, screenshots. Reply with the filled checklist to
close this gate. Do NOT claim it was done by the agent.
