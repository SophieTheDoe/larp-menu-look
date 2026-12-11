# AGENTS.md — notes for AI agents porting `menu_look`

This repo is a drop-in module (`menu_look/`) plus docs for giving a
larp-family fork the painted F10 menu look. If you are an agent doing the
port, read `README.md` first — the fork edits are deliberately small —
and `CONTROLS.md` before wiring input.

## Before you start: ask about themes

`menu_look/theme.rs` ships **three** `Theme` presets (`larpcity`,
`graphite`, `midnight`) as templates. Ask the implementer which they
want **before** wiring the menu:

- **Multiple themes** — keep `THEMES` as shipped (or add their own
  `Theme` literals). `view::ensure_look_rows` then shows a "Theme" row
  in the Display tab's Menu section (below the always-present
  "Background transparency" row) and pins that section to the bottom of
  the tab — the look's own options always come last; the fork only
  needs the two documented hooks.
- **One theme** — trim `THEMES` to a single literal (keep `larpcity` at
  index 0 as the default). The Theme row disappears on its own; do not
  add theme-switching UI by hand.

Then ask a second question: **do they want to customize the colours?**
The presets are starting points, not finals. If yes, ask what they want
the theme to look like before writing anything — brand/favourite colours,
a mood (dark/light, neon/muted), a game or site to match, or an existing
preset to nudge. Every colour the painter uses is a field on `Theme`
(`background` 4-corner gradient, `accent`, `selection`, `on_selection`,
`text`/`text_dim`, `arrow`, `scrollbar`, `tab`/`tab_text`/`tab_active`/`tab_active_text`,
`switch_off`/`switch_off_picked`, `knob`, `reset_background`), so their
colours can replace or join the shipped presets as new `Theme` literals.
If they only want the shipped looks, change nothing.

Do not decide either silently — they change what the fork's users see.

## Port checklist

1. Copy `menu_look/` into the fork's settings sources; `mod menu_look;`.
   Fix the `larp_gpu` crate name in `mod.rs` if the fork names it
   differently (it is the only external path the module calls:
   `larp_gpu::overlay::show_painted`).
2. Apply `overlay-painted.patch` to the fork's `overlay.rs` (or splice
   by hand per README §"Applying to a fork"; skip `mod painted;` and any
   existing `panels` module). The `blend` pass needs `host::compile`,
   `host.rtv`, `host.upload_buffer`, `hostmem::Pool::Upload`,
   `hdr::{hdr_active, paper_white}`, `host::transition` — stub the HDR
   helpers (`-> false` / `-> 0.0`) if the fork lacks them.
3. One "Menu style" row in the fork's existing menu → `set_active`;
   `load`/`save` the ini the fork picks (larp uses `menu_style.ini` beside
   `settings.ini`).
4. `view::ensure_look_rows(&mut tabs)` before every `view::build`;
   `row_activated(&row.label)` first in the value-changed path.
   **The Theme row exists only when `theme_names()` has more than one
   entry** — with a single `Theme` literal it injects nothing and returns
   false. The "Background transparency" row is always injected (it is
   not theme-dependent). Never add either row by hand; the count check
   is the whole rule for Theme.
5. `show_if_active(&view)` before the fork's classic panel, every frame
   while the menu is open — the `View` is a snapshot, each call refreshes
   the picture.
6. `cargo check -p <gpu-crate>` then `-p <hle-crate>`; verify in game.
   For see-through: set "Background transparency" to 50% — if the menu
   stays solid, check the log for `overlay: no blend pass` (the blend
   module failed to build; the menu still works, just opaque).

## View contract cheat-sheet

`View` is paint-only data — the fork fills it from its own menu state:

- `lines` is flattened by `view::build` from `Tab`/`Section`/`Row`;
  `picked` is an index into `lines` (headings count there), while the
  fork's `cursor` counts **rows only, headings excluded**.
- `Row.values` must be non-empty — `build` indexes `values[at]`.
- `notes` lines split at `\t`: left = accent warning, right = plain text.
- `foot_note` is for menu notes only ("takes effect at next start",
  env-fixed hints) — never control hints; the foot buttons already show
  every control.
- `options`/`choosing` drive the value-picker list under the help pane;
  `ask_reset` swaps the whole picture for the "reset the tab?" overlay.
- `see` 0..=100 = background see-through (background gradient only —
  rows/text stay opaque) **and only where the overlay composites alpha**:
  the patch's `blend` module does it; without it the menu draws solid
  and `see` is ignored. `view::build` overrides the fork's `see`
  argument with the "Background transparency" row's pick unless that
  row is on "Default"; `text` 1.0 = the 1920x1080 reference size.
- `chinese` flips font fallback + disables uppercasing — set it from the
  fork's i18n when CJK is active.
- `pad` picks foot-button glyphs: keyboard/mouse column vs pad letters —
  set from whichever device produced the *last* menu input.
- `credit` defaults to `DEFAULT_CREDIT` via `view::build`; keep it.

## Common pitfalls

- **Read `PORTING.md` before wiring** — it collects the edge cases real
  ports hit (cursor index spaces, splitting one classic page into tabs,
  `ensure_look_rows` name targeting, built-in row counts, foot-button
  honesty, the blend fallback, paint cost).

- **Do not draw both looks at once** — they share the overlay's single
  middle slot; `show_if_active` returning false means show the classic
  panel, never both.
- **`ensure_look_rows` is per-frame** — the spec is rebuilt each frame;
  skipping it leaves stale row values and can drop the built-in rows.
- **The built-in rows are not fork settings** — their values live in
  `menu_look::style`/`menu_look::theme`; `row_activated` must run
  *before* the fork's own value dispatch or the fork will write bogus
  settings.
- **`Words.buttons` glyphs assume larp's bindings** (Y reset-all, X
  reset, T tab, A select, B back). Forks with different keys see larp's
  labels — renaming words is data, changing glyphs is a painter change.
- **Mouse = keyboard column** — clicks run keyboard actions; there is no
  third glyph set.
- **`overlay-before.rs` is the patch pre-image**, not a file to ship;
  `overlay/panels.rs` is needed only if the fork lacks `overlay::panels`.
- **See-through needs the alpha path** — `View.see` and the
  "Background transparency" row only show the game through where the
  overlay blends the picture's alpha (the patch's `blend` module). A
  fork that skipped or failed that part gets a solid menu; that is
  expected degradation, not a bug to fix in `menu_look`.

## Rules

- GPL-3.0 like every larp fork — keep the copyright headers and the
  in-menu credit line (`View.credit` / `DEFAULT_CREDIT`) unless the
  implementer explicitly asks otherwise.
- Never commit `.exe`/`.dll`/game assets; this repo is source + docs only.
- Do not run repo-wide `cargo fmt` inside a fork for this module — it is
  plain data/painter code; match the surrounding style instead.
