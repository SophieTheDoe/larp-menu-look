# AGENTS.md — notes for AI agents porting `menu_look`

This repo is a drop-in module (`menu_look/`) plus docs for giving a
larp-family fork the painted F10 menu look. If you are an agent doing the
port, read `README.md` first — the fork edits are deliberately small.

## Before you start: ask about themes

`menu_look/theme.rs` ships **three** `Theme` presets (`larpcity`,
`graphite`, `midnight`) as templates. Ask the implementer which they
want **before** wiring the menu:

- **Multiple themes** — keep `THEMES` as shipped (or add their own
  `Theme` literals). `view::ensure_theme_row` then shows a "Theme" row
  in the Display tab's Menu section automatically; the fork only needs
  the two documented hooks.
- **One theme** — trim `THEMES` to a single literal (keep `larpcity` at
  index 0 as the default). The Theme row disappears on its own; do not
  add theme-switching UI by hand.

Do not decide this silently — it changes what the fork's users see.

## Port checklist

1. Copy `menu_look/` into the fork's settings sources; `mod menu_look;`.
   Fix the `larp_gpu` crate name in `mod.rs` if the fork names it
   differently.
2. Apply `overlay-painted.patch` to the fork's `overlay.rs` (or splice
   by hand per README §"Applying to a fork"; skip `mod painted;` and any
   existing `panels` module).
3. One "Menu style" row in the fork's existing menu → `set_active`;
   `load`/`save` the ini the fork picks.
4. `view::ensure_theme_row(&mut tabs)` before every `view::build`;
   `row_activated(&row.label)` first in the value-changed path.
5. `show_if_active(&view)` before the fork's classic panel.
6. `cargo check` both crates; verify in game (F10 → tabs, help pane,
   foot buttons; `see` slider needs the blend pass — check the log for
   "overlay: no blend pass").

## Rules

- GPL-3.0 like every larp fork — keep the copyright headers and the
  in-menu credit line (`View.credit` / `DEFAULT_CREDIT`) unless the
  implementer explicitly asks otherwise.
- Never commit `.exe`/`.dll`/game assets; this repo is source + docs only.
- The module assumes larp's input contract — read `CONTROLS.md` before
  wiring pad/keyboard handling.
