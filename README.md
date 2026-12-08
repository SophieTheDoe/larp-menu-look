# larp-look — portable Larpcity/larp F10 menu look

The F10 settings menu's **painted look** (tabs, sections, plum gradient,
switches, choice arrows, help pane, foot buttons, see-through background)
as a fork-agnostic patch. Ported from `larpcity/larp` commits `1a56107`
("new look with tabs") + `151bcaf` ("Darner's look, blended") — GPL-3.0,
same license as every larp fork.

**What it is not:** it does not bring larp's menu *structure*. Your fork
keeps its own tabs, sections, rows, settings table, input handling and
apply logic. You only translate your menu state into a `View` and the
painter draws it — reorder or rename freely, the look follows.

## Contents

| File | Goes to | What it is |
|---|---|---|
| `lookpaint.rs` | `crates/larp-hle/src/settings/lookpaint.rs` (+ `mod lookpaint;`) | The view types (`View`/`Line`/`Control`/`Words`), the GDI painter, `show(&View)`. Self-contained: raw GDI FFI, no windows-crate dep. |
| `menu_style.rs` | `crates/larp-hle/src/settings/menu_style.rs` (+ `mod menu_style;`) | The look toggle: `larpcity()`/`set_larpcity()`/`toggle()` + ini `load`/`save`. Nothing of the fork's menu is replaced — the fork adds one row that calls `set_larpcity`. |
| `overlay-painted.patch` | `crates/larp-gpu/src/overlay.rs` | Adds painted-picture support to the overlay: `Painter`, `Content`, `show_painted`, RGBA `Picture`, alpha `blend` pass, `squeeze` for aspect. |
| `overlay/panels.rs` | `crates/larp-gpu/src/overlay/panels.rs` (new file) | Corner-placement + panel-style settings the patched overlay references (`panels::place`). Self-contained. |
| `overlay-before.rs` | reference only | larp's `overlay.rs` at the commit before the look — the patch's pre-image, for manual splicing. |
| `glue-example.rs` | reference only | Skeleton showing how a fork builds a `View` from its own menu state. |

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

2. **Painter module.** Copy `lookpaint.rs` into the fork's settings module
   and declare it. It calls `larp_gpu::overlay::show_painted` — crate name
   may differ per fork (`larp_gpu`, `larp-gpu` → `larp_gpu` in Rust).

3. **Glue + the menu toggle.** Two parts, both small and fork-side
   (see `glue-example.rs`):
   - *Toggle row*: add ONE row to the fork's existing settings menu —
     e.g. "Menu style" cycling [fork name → "Larpcity"] — whose change
     calls `menu_style::set_larpcity(on)`; persist with
     `menu_style::load`/`save` on an ini path the fork picks. The fork's
     menu layout, sections and settings are untouched; this is just a
     new value in its own list.
   - *Show path*: where the fork currently calls its classic panel show,
     branch on `menu_style::larpcity()` — try `lookpaint::show(&view)`
     (built from the fork's own state) and fall back to the classic
     panel when it returns false; otherwise show the classic panel as
     today. Both looks share `overlay::hide()` on close.

   Upstream larp's own version of this pattern (for reference): a
   `style = new|classic` key in `menu_style.ini`, a "Menu style" row in
   BOTH looks (Display tab → Menu section in the painted look; end of
   the first page in the classic panel), M key toggles live, and the
   show path falls back to classic when painting fails. `menu_style.rs`
   here is the fork-agnostic equivalent of that file.

4. **Verify.** `cargo check -p <gpu-crate>` then `-p <hle-crate>`. In game:
   F10 → tabs across the top, rows with switches/choices, help pane on the
   right, foot buttons. `see` slider gives see-through only where the blend
   pass compiled (check log for "overlay: no blend pass" warnings).

## Verified against

- Source: larpcity/larp `9b3d8db` (v1.2.6-rc.1 era), overlay.rs pre-image =
  parent of `1a56107`.
- Excluded from upstream diff on purpose: `Panel::fit` label-widening
  (needs `larp_core::i18n::display_width`, separate fix), `mod painted`
  (F9 small panel), `overlay/perf.rs` changes, all locale/menu-structure
  changes.
