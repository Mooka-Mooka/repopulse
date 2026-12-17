# Contributing to RepoPulse

Thanks for your interest in RepoPulse! Issues and pull requests are welcome.

Documentation is available in [English](README.md), [العربية](README.ar.md),
[简体中文](README.zh-CN.md), and [한국어](README.ko.md). You may open issues
and pull requests in any of these four languages — English is preferred for
code review, but it is not required.

## Getting started

Requirements: a stable Rust toolchain via [rustup](https://rustup.rs).

```bash
git clone <this-repository>
cd repopulse
cargo run --release        # http://localhost:8080
cargo test                 # unit tests
```

Optionally set `GITHUB_TOKEN` to raise the GitHub API rate limit while
developing (60 → 5,000 requests/hour); no special scopes are needed for
public data.

## Project layout

- `src/main.rs` — server, routes, language resolution
- `src/scoring.rs` — scoring logic and rules (with unit tests)
- `src/i18n.rs` — all UI/scoring texts in Arabic, English, Simplified
  Chinese, and Korean
- `src/github.rs` — GitHub REST API client
- `src/db.rs` — SQLite history and cache
- `src/views.rs` — server-rendered HTML
- `assets/input.css` — Tailwind CSS v4 source: `@theme` design tokens and
  `@layer components` primitives (MOOKA visual identity)
- `assets/tailwind.css` — generated CSS, committed and embedded in the
  binary; regenerate with `npm install && npm run build:css` after editing
  templates (running the app needs no Node)

## Guidelines

- **Keep the methodology honest.** Scoring changes must update the README
  methodology tables in all four languages and explain the reasoning with
  evidence (example repositories before/after are ideal).
- **All four languages stay in sync.** New or changed user-facing text goes
  into `src/i18n.rs` for Arabic, English, Simplified Chinese, and Korean;
  README changes should be mirrored across the four README files. If you can
  only write one language, say so in the pull request and we will help with
  the rest.
- **Arabic is RTL; the other languages are LTR.** Use Tailwind logical
  utilities (`ms/me/ps/pe`, `text-start`, …) so layouts work in both
  directions, and check your change in at least one RTL and one LTR language.
- **UI changes follow `docs/DESIGN-CHECKLIST.md`**: tokens and components
  first, utilities in templates, 8px spacing, equal-height card rows, and a
  responsive check at 1440/1024/768/420/360px before submitting. Always
  commit the regenerated `assets/tailwind.css` with template changes.
- **Tests:** add or update unit tests for scoring, parsing, or i18n changes,
  and make sure `cargo test` passes before opening a pull request.
- **No binary assets.** The repository is text-only by design; the MOOKA
  logo lives in `src/logo.rs` as a byte array. Please do not add image or
  font files.
- Keep dependencies minimal; the single small binary is a feature.

## Reporting bugs

Please include: the repository you analyzed (if relevant), the language you
used, what you expected, what happened, and any error message shown. For
scoring disagreements, the sub-scores you saw help a lot.

## License

By contributing, you agree that your contributions will be licensed under
the [MIT License](LICENSE).
