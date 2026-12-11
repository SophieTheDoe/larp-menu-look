# larp-look — portable Larpcity/larp F10 menu look

The F10 settings menu's **painted look** (tabs, sections, gradient
background, switches, choice arrows, help pane, foot buttons, see-through
background) as a fork-agnostic module that lives entirely in its own
files. Ported from `larpcity/larp` commits `1a56107` ("new look with
tabs") + `151bcaf` ("Darner's look, blended") — GPL-3.0, same license as
every larp fork.

**License:** GPL-3.0-or-later, same as larpcity/larp — `LICENSE` is
included. Files derived from upstream (`paint.rs`, `view.rs`,
`theme.rs`, `layout.rs`) carry both copyright headers; the in-menu
credit line is the author's ask on top of the license.

**What it is not:** it does not bring larp's menu *structure*. Your fork
keeps its own tabs, sections, rows, settings table, input handling and
apply logic. You translate your menu state into a `View` and the painter
draws it — reorder or rename freely, the look follows.

> **Porting with an AI agent?** See `AGENTS.md` — it tells the agent to
> ask two things before wiring: (1) one theme or multiple (the three
> `THEMES` presets are templates — trim to a single literal for one), and
> (2) whether to customize the colours, and if so what the theme should
> look like (brand colours, mood, a reference) before writing custom
> `Theme` literals.
>
> **Theme examples:** see [Theme examples](#theme-examples) at the bottom —
> screenshots of the three shipped presets.
>
> **Changelog:** `CHANGELOG.md` tracks module changes per release.

## Contents

| File | Goes to | What it is |
|---|---|---|
| `menu_look/` | `crates/larp-hle/src/settings/menu_look/` (+ `mod menu_look;`) | **The whole look.** `mod.rs` (API), `view.rs` (View types + Tab/Section/Row spec + `build`), `theme.rs` (colours + presets), `style.rs` (active toggle + ini), `paint.rs` (GDI painter), `layout.rs` (larpcity's tab layout, to copy). |
| `overlay-painted.patch` | `crates/larp-gpu/src/overlay.rs` | Adds painted-picture support to the overlay: `Painter`, `Content`, `show_painted`, RGBA `Picture`, alpha `blend` pass, `squeeze` for aspect. |
| `overlay/panels.rs` | `crates/larp-gpu/src/overlay/panels.rs` (new file) | Corner-placement + panel-style settings the patched overlay references (`panels::place`). Self-contained. |
| `overlay-before.rs` | reference only | larp's `overlay.rs` at the commit before the look — the patch's pre-image, for manual splicing. |
| `glue-example.rs` | reference only | Skeleton showing how a fork builds a `View` and wires the toggle. |
| `PORTING.md` | reference only | Edge cases and pitfalls from real ports (cursor index spaces, tab splits, look-row targeting, foot buttons, see-through fallback, ...). |

## The fork edits (small, on purpose)

1. `mod menu_look;` beside the fork's settings module.
2. One row in the fork's **existing** menu — "Menu style" cycling
   `[<fork name>, "Larpcity"]` — whose apply calls `menu_look::set_active`.
   `menu_look::load`/`save` persist it (plus `menu_theme` and `menu_see`)
   to one ini the fork picks. The look's own rows need no fork code:
   `view::ensure_look_rows` + `view::row_activated` (see *Theming*).
3. In the fork's show path: `if menu_look::show_if_active(&view) { return; }`
   before the fork's classic panel — `show` returns false when painting
   is unavailable, so the classic look is always the fallback.

The fork's menu layout, sections, settings and input are untouched; the
painted look only takes over drawing while `set_active(true)`.

**They never draw on top of each other.** Both looks share the overlay's
one middle slot: `overlay::show(panel)` and `show_painted` write the same
`Content` cell, so each show replaces the other — switching styles takes
effect on the next show, and `overlay::hide()` clears both on close.
Call `show_if_active` every frame while the menu is open, at the same
cadence as the fork's classic `overlay::show` — the `View` is a snapshot,
so each call is also what refreshes the picture (cursor moves, value
changes, tab switches all show up on the next frame).

## Theming

`menu_look::theme::Theme` covers every colour: the four-corner
`background` gradient, `accent` (help rule, pending dot, notes, switch-on
track, reset line), `selection` (picked-row gradient), `on_selection`,
`text`/`text_dim`, `arrow` (the "<" ">" chevrons), `scrollbar` (the
list's scroll bar), `tab`/`tab_text`/`tab_active`/`tab_active_text` (idle
block + letters, shown block + letters), the switch
track colours, `knob`, `reset_background`.

Shipped presets (`menu_look::theme_names()`): `larpcity` (the reference
plum look), `graphite` (dark grey background, reddish-pink accent, pink
tab selection and arrows), `midnight` (navy/cyan). A fork adds a theme by
appending a `Theme` literal to `THEMES`; `set_theme("name")` selects by
name, `cycle_theme()` steps through. The choice persists as
`menu_theme = <name>` in the same ini as `menu_look`.

**The rows are built in.** `view::ensure_look_rows(&mut tabs)` pins the
Display tab's Menu section to the **bottom** of the tab (created if
missing) and puts the built-in rows on top of it, in this order:

1. **Background transparency** — *always* present, whatever the theme
   count: `Default` (the fork's own `see`), `50%`, `Clear`.
   `view::build` applies the pick to `View.see` itself — the fork's
   `see` argument only shows through on "Default". Persisted as
   `menu_see`.
2. **Theme** — only when `theme_names()` has more than one entry; cycles
   the presets. Persisted as `menu_theme`.

then the fork's own look rows ("Menu style", text size, ...). Call it
each frame before `view::build`, then in the value-changed path check
`menu_look::row_activated(&row.label)` before normal dispatch: a hit
cycles the built-in setting, anything else falls through. Two lines and
every fork gets user-facing theme switching *and* background
transparency for free.

**Want only one theme?** Trim `THEMES` in `theme.rs` to a single `Theme`
literal (and keep `larpcity` as index 0 — it is the default). With one
entry `theme_names()` has length 1, the Theme row is never injected,
`cycle_theme` is inert, and `menu_theme` in the ini is harmless — the
Background transparency row and everything else is unchanged. The three
shipped presets are templates: keep the ones you like, delete the rest,
or write your own `Theme` literals.

## See-through background

`View.see` (0–100) is the percent of the **background gradient** that
lets the game show through — rows, text, tabs and panels always stay
opaque. The painter emits it as the picture's alpha; everything else is
alpha 255.

**It only works where the fork's overlay composites RGBA with alpha.**
An opaque blit (alpha dropped) draws the menu solid and `see` is
silently ignored — not an error, just no see-through. The reference
implementation is the `blend` module inside `overlay-painted.patch`:

- straight-alpha blend (`SRC_ALPHA` / `INV_SRC_ALPHA`) reading the RGBA
  straight from the upload buffer — no texture or descriptor needed;
- per-back-buffer-format pipelines, with linear-light and PQ/HDR
  handling in the pixel shader;
- graceful fallback: if the pass or pipeline cannot be made, the picture
  is drawn **solid** and the log says
  `overlay: no blend pass, the menu is drawn solid` — check for that
  line when see-through does not appear.

The built-in **Background transparency** row (Display → Menu, always
present) rides `View.see`: `view::build` applies its pick over the
fork's `see` argument automatically, so a fork needs nothing extra —
on a fork without the blend pass the row still works, it just has no
visible effect. Forks on a different overlay stack need their own
alpha-compositing path for the same result.

## Populating tabs and settings

`menu_look::layout` carries larpcity's own arrangement as the reference:

- `LARPCITY_LAYOUT` — `(tab, [(section, [setting keys])])` in English:
  Display (Output/Image/Language/Menu), Controls (Mouse/Camera/Vehicle/Pad),
  HUD (Indicators/Panels), Memory, Upscaling (Upscaler/Detail), Frames
  (Generation/Compatibility/Latency/Blur).
- `untested_tab(key)` + `UNTESTED_TABS` — larpcity's classifier sorting
  experimental settings into Quality / Shadows / Textures / Water.

A fork copies the table (or parts), renames freely, and lists *its own*
settings' keys where they make sense; tested settings that fit nowhere
can go under an "Other" section like larpcity does.
`TABS-EXAMPLE.md` is a worked example: a complete 8-tab arrangement
for a ~100-option fork, including how untested settings were placed.
`CONTROLS.md` specifies the larpcity input map (which action each key
and pad button drives), `DESCRIPTIONS.md` how to write `about` texts
and choice names, `AT-LAUNCH.md` how to make start-only settings
(e.g. resolution) selectable in the menu and file.

`view::build(title, tabs, tab, cursor, options, choosing, notes,
foot_note, pad, ask_reset, see, text)` flattens a `Tab`/`Section`/`Row`
spec into the `View` — `Row::choice`/`Row::switch` constructors,
`.help(title, text)` per row, `.flags(dim, pending)`.

## Credit

While the painted look is drawn, a small dim line at the top right
reads **"Menu look by larpcity — edits by SophieTheDoe"** — it is part of the look, so it
only ever shows when the look is actually in use. `View.credit` carries
it: `view::build` fills `DEFAULT_CREDIT` automatically; a fork building
`View` by hand or wanting different wording sets the field itself, and
an empty string hides it. The module is GPL-3.0 like every larp fork —
the credit is the author's ask, not a license condition.

## Input devices and the foot buttons

The look supports keyboard, mouse and gamepad through one flag:
`View::pad` (the `pad` argument of `view::build`).

- **`pad = false`** — keyboard/mouse column: foot keys draw as boxed text
  (ENTER, SPACE, F, ESC, and "Q / E" on the tab strip's turn keys).
- **`pad = true`** — gamepad column: single letters draw in a button ring
  (A, B, X, Y), the tab turn keys become "LB" / "RB".

The fork sets it from **whichever device produced the last menu input** —
your input path already knows (pad state vs key state); keep a "last used"
flag and pass it. Mouse clicks run the same actions as the keyboard, so
they take the keyboard column — there is no third set of glyphs.

The button *slots* are larp's semantic ones — `words.buttons` is
`[(word, key); 5]` where the char picks the glyph: `'Y'` reset-all,
`'X'` reset, `'T'` tab turn, `'A'` select, `'B'` back. The painter maps
each to its per-device label. Forks can rename the *words* and drop or
reorder entries only by replacing `Words` (it is plain data), but the
key glyphs themselves assume larp's bindings — a fork whose menu binds
different keys will show larp's names. If that matters, the honest fix
is a small `Words`/painter change per fork, not a patch-level one.

## Applying to a fork

1. **Overlay patch.** `git apply overlay-painted.patch` (or `patch -p1`)
   from the repo root it targets (`crates/larp-gpu/src/overlay.rs`).
   - Forks whose `overlay.rs` predates the look will take it cleanly or
     with minor fuzz.
   - Heavily diverged forks: use `overlay-before.rs` as reference and
     splice the same pieces by hand — the additions are: `Painter`/`Content`
     types + `put_content`/`show_painted`, `Picture.rgba`, the `picture()`
     `Content` match, generic `resample` in `squeeze`, `mod blend`, the
     `Drawn.blend` plumbing in `mod copy`, and `blended()`.
   - If the fork already has `pub mod panels` or its own `overlay/panels.rs`,
     skip that hunk/file.
   - **Do not** apply the `mod painted;` line if absent — it belongs to the
     F9 small perf panel, a different feature (this patch excludes it).
   - `panels.rs` uses only `std::sync::atomic` — drops in standalone.
   - The `blend` pass needs `crate::host::compile`, `host.rtv`,
     `host.upload_buffer`, `crate::hostmem::Pool::Upload`,
     `crate::hdr::{hdr_active, paper_white}` and `host::transition`. If a
     fork lacks the HDR helpers, stub `hdr_active() -> false` /
     `paper_white() -> 0.0` — the shader paths just won't trigger.

2. **The module.** Copy `menu_look/` into the fork's settings sources and
   add `mod menu_look;`. `mod.rs` calls `larp_gpu::overlay::show_painted`
   — crate name may differ per fork (`larp_gpu` in Rust).

3. **Glue + the menu toggle** (see `glue-example.rs`):
   - *Toggle row*: one row in the fork's existing menu calling
     `set_active`; persist with `load`/`save` on an ini path the fork
     picks. Built-in rows: `view::ensure_look_rows(&mut tabs)` before
     `view::build`, `row_activated(&row.label)` in the value-changed path.
   - *Show path*: `menu_look::show_if_active(&view)` before the fork's
     classic panel; both looks share `overlay::hide()` on close.
   - *View*: `view::build` from the fork's tab/section/row state, or fill
     `View` directly for unusual layouts.

   Upstream larp's own version of this pattern (for reference): a
   `style = new|classic` key in `menu_style.ini`, a "Menu style" row in
   BOTH looks (Display tab → Menu section in the painted look; end of
   the first page in the classic panel), M key toggles live, and the
   show path falls back to classic when painting fails.

4. **Verify.** `cargo check -p <gpu-crate>` then `-p <hle-crate>`. In game:
   F10 → tabs across the top, rows with switches/choices, help pane on the
   right, foot buttons. `see` slider gives see-through only where the blend
   pass compiled (check log for "overlay: no blend pass" warnings).
   `PORTING.md` lists the edge cases real forks hit — read it before
   wiring input or splitting pages into tabs.

## Verified against

- Source: larpcity/larp `9b3d8db` (v1.2.6-rc.1 era), overlay.rs pre-image =
  parent of `1a56107`.
- Excluded from upstream diff on purpose: `Panel::fit` label-widening
  (needs `larp_core::i18n::display_width`, separate fix), `mod painted`
  (F9 small panel), `overlay/perf.rs` changes, all locale/menu-structure
  changes.

## Theme examples

The shipped presets and a fork's own theme, screenshotted in
[TableFlip](https://github.com/lewic03/TableFlip). Click a picture for
the full size.

**Plum** — a fork's custom theme (TableFlip's default): dark plum
gradient, pink accent.

<a href="docs/theme-examples/plum.png"><img src="docs/theme-examples/plum.png" width="640"></a>

**Graphite** — `graphite` preset: dark grey gradient, pink-red accent.

<a href="docs/theme-examples/theme-graphite.png?v=2"><img src="docs/theme-examples/theme-graphite.png?v=2" width="640"></a>

**Midnight** — `midnight` preset: navy gradient, ice-blue accent.

<a href="docs/theme-examples/theme-midnight.png?v=2"><img src="docs/theme-examples/theme-midnight.png?v=2" width="640"></a>
