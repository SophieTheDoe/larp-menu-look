# Porting edge cases — notes from real integrations

Things that bit us porting this module into forks that only had a
classic menu (vodka, and earlier TableFlip). The checklist in `AGENTS.md`
covers the happy path; this doc is the sharp edges. If you hit one of
these, the fix is usually a few lines of fork-side mapping — the module
itself stays untouched.

## Menu state → spec mapping

- **Cursor index spaces differ.** The fork's cursor counts *rows only*;
  `View.picked` counts flattened `Line`s, which include section and tab
  headings. Build the spec, count where headings land, and map — don't
  feed the fork's row index straight into `build`.
- **Splitting one classic page into several painted tabs.** When the
  fork's classic menu has one long page but you want larpcity-style tabs
  (see `TABS-EXAMPLE.md`), keep the classic cursor *global* and derive
  the painted tab from which group the cursor's row belongs to. Then:
  - UP/DOWN must step only within the current tab's member rows
    (compute the member list each frame, wrap inside it);
  - Q/E / LB/RB tab turns should land on the *first row* of the target
    tab, not try to preserve a relative offset;
  - guard `total == 0` before any `% total` — an all-filtered page
    panics otherwise.
- **Section grouping can reorder rows vs the list.** The natural way
  to build a tab — bucket rows into sections by first-appearance —
  pulls a repeated section's later rows ahead of an earlier section's
  (list order A→sec1, B→sec2, C→sec1 flattens as A,C,B). Any cursor→
  `picked` math that counts "same-group rows before the cursor in list
  order" then highlights the wrong row, and UP/DOWN ordered by the list
  makes the highlight appear to jump. Fix both sides: compute `picked`
  as the row's *flattened spec position* (sections in first-appearance
  order, rows in list order within each), and order the UP/DOWN member
  list by that same position — see `spec_index` in vodka's `menu.rs`.
- **LEFT/RIGHT wrap at the ends.** Stepping wraps through
  `default` + choices per `CONTROLS.md`, so LEFT on the first value
  jumps to the last (looks like a big increase) and on a two-value row
  LEFT and RIGHT do the same thing (toggle). That's the contract, not
  a direction bug — but combined with a wrong `picked` it reads as
  "both buttons increase".
- **`ensure_look_rows` targets by name.** It finds the tab whose name
  equals `"display"` (ASCII case-insensitive) and falls back to the
  *last* tab — so a fork whose first tab isn't named Display gets the
  look rows on the wrong tab. Inside that tab it finds or creates a
  section titled `"menu"` and pins it last. Name things accordingly, or
  accept the fallback deliberately.
- **Built-in row count is data-dependent.** The injected rows are
  "Background transparency" always, "Theme" only when
  `theme_names().len() >= 2`. Any fork-side index math over the look
  rows (e.g. "row N of the Display tab is the style switch") must be
  derived from `theme_names().len()`, not hardcoded.
- **`at_launch` options.** Decide explicitly: hide them
  (`!def.at_launch()` in the page filter) or show them as
  pick-now/apply-next-start rows — `AT-LAUNCH.md` has the recipe. Don't
  let them silently appear with `When::Now` semantics.

## Rows and values

- **Env-fixed rows must be fully dead.** Block CONFIRM *and*
  LEFT/RIGHT stepping, never open the chooser, and show the fixed text
  as the only value. `Row::flags(dim, pending)` carries the dim.
- **Hidden choices ≠ absent choices.** Forks that hide a choice from
  *stepping* (e.g. Native on Series S) can still list it in the
  value list — stepping skips it, listing shows it. Pick one behaviour
  and keep it consistent between the row's value cycle and the
  right-pane options.
- **Chooser index spaces differ per row kind.** A settings chooser
  indexes `default + choices` (0..=n); a controls/bind chooser indexes
  the bare choice list. Map each before comparing to a stored index.
- **Two-value rows want `Row::switch` — except while editing.** A
  switch can't show a tentative pick, so while the chooser/edit state
  is open on that row, emit `Row::choice` with the same two values.
- **Single-value rows (binds, resets, actions).** LEFT/RIGHT must be a
  no-op; CONFIRM is the only action. Emit them as one-value
  `Row::choice`s so the painter doesn't draw switch/arrow chrome that
  implies stepping.
- **Rebind/listening state lives in fork state.** The spec is rebuilt
  every frame, so a "press a key..." listening flag on the fork's menu
  state can swap the row's value text and help *while listening* —
  that's how the classic panel's `[ Press key... ]` gets mirrored. Also
  write the instructions into the row's `help` (idle *and* listening
  variants), not just `foot_note`.
- **Resolution-aware values (`DESCRIPTIONS.md`).** When a choice is a
  fraction of the output, annotate **every** place the value appears:
  the row's displayed value, every chooser/options entry — *including
  the `default`/`title` entry* (compute its size from the title's own
  current value, not the pick) — and add the one-line "Output: WxH;
  each value shows the render size it gives." note to the row's help.
  You need an output-size accessor with real precedence
  (env → file → running → fallback); a settings-file-only value lies
  until the first apply.
- **`options`/`choosing` are per-frame data.** They don't have to be
  empty outside edit mode — filling them every frame gives the
  always-on value list under the help pane; `choosing = Some(i)` only
  while the chooser is open marks the tentative pick.

## Look and feel

- **Theme = the fork's classic palette, not the shipped presets.** The
  three `THEMES` are templates; for a fork whose classic menu has its
  own colours, write one `Theme` literal from *those* values (bg
  gradient, accent, selection band + `on_selection`, switch colours).
  Don't ship larpcity's plum look under a fork's name.
- **Check every ink pair, not just selection.** The painter reuses
  theme fields in pairs that must contrast: picked-row ink
  (`on_selection` on `selection`), tab-chip box (`text`) vs letter
  (`background[0]` — fixed in 0.2.1; older copies used `on_selection`,
  which vanishes when it matches `text` on dark-selection themes),
  foot-button outline (`text`) vs glyph (`on_selection`) on the dark
  ground. A dark-selection theme makes `on_selection` light — audit
  anywhere it lands on a light field.
- **Selection contrast is the classic gotcha.** If the classic menu
  highlights rows with a *dark* band and light text, the theme's
  `selection`/`on_selection` pair must be dark+light — copying the
  reference theme's light-cream selection gives dark-on-light or
  light-on-light depending on which half you copied.
- **Foot buttons are honest or absent.** `words.buttons` has five
  fixed slots keyed by glyph char (`'Y'` reset-all, `'X'` reset,
  `'T'` tab, `'A'` select, `'B'` back). A fork without reset bindings
  leaves the word empty — the painter skips empty words, so the foot
  just shows fewer buttons. Never label a button for a binding the
  fork doesn't have.
- **Glyph chars assume larp's bindings.** `'T'` draws "Q / E" (kb) or
  "LB / RB" (pad); on keyboard `'A'`→"ENTER", `'X'`→"SPACE",
  `'Y'`→"F", anything else→"ESC"; on pad every char draws its letter
  in a button ring (A/B/X/Y). If the fork bound different keys, the
  *words* can be renamed (plain data) but the glyphs still come from
  the painter's larp map — that's a known cosmetic limitation,
  document it rather than patch per fork.
- **`pad` flag = last device used, keyboard wins ties.** Larpcity's
  rule is "pad glyphs while the pad produced the last input and no
  keys are held"; mouse clicks run keyboard actions, so they take the
  keyboard column — there is no third glyph set. Track last-input in
  the fork's input path and pass it every frame; it can flip live
  mid-menu.
- **`View.see` needs the blend pass.** Without `overlay`'s `blend`
  module the picture composites opaque and see-through silently does
  nothing — check the log for `overlay: no blend pass, the menu is
  drawn solid`.
- **`text` scale**: `1.0` is the 1920x1080 reference; the painter
  scales from there. Pass your fork's UI-scale setting if it has one.
- **`notes` lines split at `\t`** — left accent warning, right plain.
  `foot_note` is for menu notes only ("takes effect at next start"),
  never control hints — the foot buttons already show them.

## Plumbing and lifecycle

- **Live style toggle needs a key in *both* looks.** If the fork's
  classic panel has no style row, add one (the module docs suggest one
  row in the existing menu) *and* a hotkey — the hotkey is the only
  way back if the painted look's own rows are unreachable. Keep the
  classic cursor valid across the toggle: the painted `picked` index
  space is larger, so clamping on return matters.
- **`menu_style.ini` lives beside `settings.ini`.** `load` at startup,
  `save` on change and/or exit — pick the fork's settings dir, not the
  exe dir.
- **Overlay splice on a diverged `overlay.rs`.** The patch's pieces:
  `Painter`/`Content`/`put_content`/`show_painted`, `Picture.rgba`,
  `picture()` Content match, generic `resample` in `squeeze`, `mod
  blend`, `Drawn.blend` plumbing in `mod copy`, `blended()`. Skip
  `mod painted` (that's the F9 perf panel, a different feature) and
  skip `overlay/panels.rs` if the fork already has `panels`. Stub
  `hdr::{hdr_active -> false, paper_white -> 0.0}` if the fork lacks
  HDR.
- **Paint cost is real.** The painter GDI-rasterizes the whole `View`
  every present at output resolution. Larpcity accepts this; on a fork
  with a different present cadence (frame-gen presents, etc.) watch
  frametime with the menu open before shipping.
- **Fonts degrade silently.** The painter wants
  Bahnschrift SemiBold Condensed → Verdana → Microsoft YaHei UI; a
  machine missing all of them falls back and the menu still draws —
  just check it isn't ugly on a bare Windows install.
- **`cargo check` both crates.** `menu_look` calls
  `larp_gpu::overlay::show_painted` — the gpu crate must be checked
  first or the hle errors are noise.
