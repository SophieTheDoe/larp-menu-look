# Changelog

All notable changes to `menu_look` — the portable Larpcity/larp F10 menu
look — are documented here. Fork implementers: entries under **Added**
may need new wiring; **Fixed** entries need nothing.

## [0.2.3] — 2026-12-11

### Fixed

- **Picked tab went transparent at high see-through** — the active
  tab block was the only chrome drawn with `solid = false`, so `put`
  tinted its RGB but never wrote alpha; it inherited the background's
  alpha and vanished as `see` cleared. It now composites solid like
  every other chrome piece — no visible change at the default `see`.

## [0.2.2] — 2026-12-11

### Fixed

- **Tab strip dissolved at high see-through** — inactive tab blocks
  always drew at 0.16 alpha; over a cleared (`see` ≈ 100) background
  they all but vanished into the game, leaving floating letters.
  Inactive-tab alpha now scales with `see` (0.16 → ~0.85), so the
  strip stays readable while the ground stays see-through. No visible
  change at the default `see`.

## [0.2.1] — 2026-12-11

### Fixed

- **Tab turn-key chips invisible on dark-selection themes** — the Q/E
  (LB/RB) chips drew `theme.text`'s box with `theme.on_selection`'s
  letter; themes whose selection is dark (e.g. a classic-menu match)
  have light `on_selection` ≈ light `text`, so the glyph vanished.
  The letter now takes `theme.background[0]` — text vs background is
  the pair every theme keeps contrasting. Light-selection themes see
  no visible change (dark ink on the same light chip).
- **Empty foot-button word still drew its key glyph** — `CONTROLS.md`
  documents "empty word hides the button", but the painter drew the
  key box anyway; forks without reset bindings got stray "F"/"SPACE"
  (or Y/X ring) buttons with no word. Empty words are now skipped.

### Added

- **`PORTING.md`** — edge cases and pitfalls collected from real fork
  ports: cursor/`picked` index spaces, splitting one classic page into
  painted tabs, `ensure_look_rows` tab/section name targeting,
  theme-count-dependent look rows, env-fixed/hidden/locked row
  semantics, chooser index spaces, switch-vs-choice while editing,
  rebind listening state, resolution-aware value annotation (row value,
  every chooser entry incl. `default`, help note), theme colours matched
  to the fork's classic palette, honest foot buttons and glyph limits,
  `pad` last-device tracking, `menu_style.ini` placement, overlay splice
  pieces for diverged `overlay.rs`, blend fallback, paint cost, fonts.

## [0.2.0] — 2026-12-09

### Added

- **Background transparency row** — `view::ensure_look_rows` (renamed
  from `ensure_theme_row`) injects a "Background transparency" row
  (`Default` / `50%` / `Clear`) at the top of the Display tab's Menu
  section, always present regardless of theme count. Applied to
  `View.see` automatically inside `view::build`; persisted as `menu_see`
  in the fork's ini.
- **Built-in Theme row** — `view::ensure_look_rows` also injects a
  "Theme" row (only when `theme_names().len() > 1`) cycling the presets
  in `theme::THEMES`; persisted as `menu_theme`.
- **Unified row hook** — `view::row_activated(label) -> bool` covers
  both built-in rows; `theme::row_activated`/`cycle_theme` kept for
  compatibility.
- **`Theme.scrollbar` field** — the list's scroll bar no longer borrows
  `text`; each preset sets its own value.
- **`Theme.tab_text` field** — idle tab letters no longer borrow `text`;
  idle and selected tabs are now fully independent
  (`tab`/`tab_text` vs `tab_active`/`tab_active_text`).
- **Menu section pinned to bottom** — the Display tab's Menu section is
  moved to the bottom of the tab with Theme on top, fork rows below.
- **See-through background docs** — README "See-through background"
  section documents `View.see` semantics, the alpha-compositing
  requirement, the `blend` module in `overlay-painted.patch`, and the
  `overlay: no blend pass` fallback log line.
- **Theme example screenshots** — `docs/theme-examples/` (plum, graphite,
  midnight) linked from the README.

### Fixed

- **Clear transparency rendered opaque** — `Canvas::finish` reads alpha
  0 as "GDI-touched" and forces it solid, so `see=100` came out opaque.
  The background alpha now clamps to a minimum of 1 (visually identical,
  still distinguishable from text pixels).
- **List showed ~9 rows** — viewport extended by one row height (68px)
  to ten rows; the `n / m` counter moved down with it.

## [0.1.2] — 2026-12-08

### Added

- **`AGENTS.md` porting guide** — tells agents to ask the implementer
  (1) one theme or multiple, (2) whether to customize colours and what
  the theme should look like; plus port checklist, View contract
  cheat-sheet and pitfalls.
- Docs: resolution-aware value text, launch-time options, locked rows,
  size-aware values; larpcity input contract; tab layout ordering;
  `foot_note` usage.

## [0.1.1] — 2026-12-08

### Added

- GPL-3.0 license and upstream copyright headers; in-menu credit line
  (moved to top right).
- `DESCRIPTIONS.md`, `TABS-EXAMPLE.md`, worked fork tab-layout example.

## [0.1.0] — 2026-12-08

### Added

- Initial release: `menu_look` module (`mod.rs`, `view.rs`, `theme.rs`,
  `style.rs`, `paint.rs`, `layout.rs`), `overlay-painted.patch`,
  `overlay/panels.rs`, `overlay-before.rs`, `glue-example.rs`,
  `CONTROLS.md`.
- Three `Theme` presets: `larpcity` (default), `graphite`, `midnight`.
- `View.see` see-through background (0–100%).
