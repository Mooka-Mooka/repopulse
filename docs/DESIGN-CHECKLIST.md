# RepoPulse — Design Checklist (v0.2.1)

Numeric rules every page must pass before release. All layout derives from the
tokens at the top of `assets/style.css`; no ad-hoc spacing values.

## Grid & safe areas
- [ ] Spacing only from the 8px scale: 4 / 8 / 12 / 16 / 24 / 32 / 40 / 48 / 64.
- [ ] Page padding = `--page-pad` (clamp 16–40px); content max 1120px, centered.
- [ ] Sidebar 272px; nav rows 56px; nav labels single line (ellipsis, never wrap).
- [ ] Card padding = `--card-pad` (clamp 20–32px); grid gap 24px (16px ≤560px).
- [ ] No element touches a card edge: minimum inner safe area 16px everywhere.
- [ ] Logo small (44px tall), clear space ≥16px on all sides, never stretched.

## Cards & alignment
- [ ] One alignment edge per group: start edge in RTL and LTR alike (logical properties only).
- [ ] Cards in a row share top and bottom edges (equal heights via grid stretch).
- [ ] Inner rows on fixed lines: icon tile 56px (40px small), title, bar, text,
      weight pinned to card bottom (`margin-top:auto`).
- [ ] Stat panels: equal height, value row fixed min-height, label pinned to bottom.
- [ ] Action buttons: equal-width grid cells (3 → 2 → 1 columns), min-height 52px.
- [ ] Long repository names break safely (`overflow-wrap:anywhere`, `<wbr>` after `/`
      in compare headers); nothing escapes its card, nothing is clipped.
- [ ] Tables never overflow: compare table is `table-layout:fixed` (40/22/22/16%);
      history hides verdict/date columns ≤760px; API table stacks ≤760px.

## Responsive (verify 1440 / 1024 / 768 / 420 / 360)
- [ ] Zero horizontal scroll at every width, in Arabic and English (spot-check zh/ko).
- [ ] Sidebar off-canvas ≤960px with overlay; menu button 48px; touch targets ≥40px.
- [ ] Sub-score cards 3 → 2 (≤1280px) → 1 (≤760px) columns, `minmax(0,1fr)` always.
- [ ] Search/compare forms stack ≤560/760px; buttons full width; language switcher
      never crowds the topbar (top chip hidden ≤1280px, sidebar chip is the canonical one).
- [ ] Gauge 232px (208px ≤560px), centered, score never clipped.

## Languages & direction
- [ ] Arabic RTL, English/Chinese/Korean LTR; `lang` attribute correct per language.
- [ ] Latin names isolated (`unicode-bidi:isolate`) inside Arabic text; one start edge.
- [ ] Every new string exists in all four languages before release.

## Visual identity (MOOKA)
- [ ] Navy→violet gradient, glowing glass cards (never flat), teal/violet neon edges.
- [ ] Vector line icons only, uniform stroke, inside dark rounded tiles; no AI icons.
- [ ] Breathing room over density: if crowded, remove an element, don't shrink all.
- [ ] Text contrast ≥ 4.5:1; `:focus-visible` outline on every interactive element;
      `prefers-reduced-motion` respected.

## Functional gate
- [ ] Every route/form/button exercised: analyze, compare, watchlist add/remove/re-analyze,
      history search/sort/delete/clear, export JSON/CSV (invalid format → 400),
      branding logo/name/colors/reset (fake logo and bad color → 400),
      language switch keeps the current page, favicon 200, unknown path → styled 404.
- [ ] Zero console errors on normal pages; empty states rendered for watchlist/history/stats.
