# RepoPulse — Design Checklist (v0.3.1, Tailwind CSS v4)

Numeric rules every page must pass before release. The UI is Tailwind CSS v4:
tokens live in `@theme` in `assets/input.css`, repeated primitives in
`@layer components` (`@apply`), and templates compose layout/spacing/
typography from utilities with logical properties. Regenerate the committed
`assets/tailwind.css` with `npm run build:css` after any template change;
`cargo run` itself needs no Node. No ad-hoc spacing values.

## Grid & safe areas
- [ ] Spacing only from the 8px scale: 4 / 8 / 12 / 16 / 24 / 32 / 40 / 48 / 64.
- [ ] Page padding = `--page-pad` (clamp 16–40px) via `px-(--page-pad)`; content max 1120px, centered.
- [ ] Sidebar 272px; nav rows 56px; nav labels single line (ellipsis, never wrap).
- [ ] Card padding = `--card-pad` (clamp 20–32px) via `p-(--card-pad)`; grid gap 24px (`gap-6`).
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

## Tailwind discipline
- [ ] Utilities in templates, primitives in `@layer components`; complex
      behaviour (off-canvas sidebar, stacked tables, gauge) as token-driven
      CSS in the components layer — never per-page style patches.
- [ ] Custom accents reach utilities via `@theme inline`
      (`--color-primary: var(--violet)`, `--color-accent: var(--teal)`).
- [ ] Grids always `minmax(0,1fr)`, flex children `min-w-0`.
- [ ] Generated `assets/tailwind.css` regenerated and committed with any
      template change; `node_modules/` never committed.

## Responsive (verify 1440 / 1024 / 768 / 420 / 360)
- [ ] Zero horizontal scroll at every width, in Arabic and English (spot-check zh/ko).
- [ ] Sidebar off-canvas ≤960px with overlay; menu button 48px; touch targets ≥40px.
- [ ] Sub-score cards 3 → 2 (≤1280px) → 1 (≤760px) columns, `minmax(0,1fr)` always.
- [ ] Search/compare forms stack ≤560/760px; buttons full width.
- [ ] Gauge 232px (208px ≤560px), centered, score never clipped.

## App header & language select
- [ ] Sticky glass header inside the content column only — it never covers the
      sidebar in RTL or LTR; fixed height 72px (64px ≤560px), bottom border,
      soft glow shadow, backdrop blur.
- [ ] One alignment line, in order: mobile menu button (≤960px), page icon
      tile (hidden ≤560px), page title + one-line truncated subtitle
      (subtitle hidden ≤560px), then version badge (hidden ≤760px), GitHub
      link (hidden ≤1100px), language select. No wrap, no overlap, title
      truncates before anything crowds; remove elements, never shrink all.
- [ ] Language is a professional select dropdown, not a row of links: button
      shows globe icon + current native name + chevron (rotates when open);
      glass menu (232px, aligned to the inline-end edge) lists English,
      العربية, 简体中文, 한국어 with language codes and a check on the current
      one; hover/focus/active states on every option, rows ≥44px.
- [ ] Dropdown accessibility: `aria-haspopup="listbox"`, `aria-expanded`,
      `role="listbox"/"option"` + `aria-selected`, closes on Escape (focus
      returns to the button), outside click, and Tab; ArrowUp/ArrowDown/
      Home/End move between options. Choosing a language keeps the current
      page and parameters and persists via the language cookie.

## Languages & direction
- [ ] Arabic RTL, English/Chinese/Korean LTR; `lang` attribute correct per language.
- [ ] Latin names isolated (`unicode-bidi:isolate`) inside Arabic text; one start edge.
- [ ] Every new string exists in all four languages before release.
- [ ] Language select verified by actually choosing each language in a browser
      and landing back on the same page (cookie + parameters preserved).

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
