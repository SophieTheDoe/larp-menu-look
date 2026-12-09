//! glue-example.rs — how a fork feeds its own menu state into `menu_look`,
//! and the three small edits that let the painted look take over and hand
//! back. This is a skeleton: your menu already knows its tabs, sections,
//! rows, current values and help text — translate that into a
//! `menu_look::View` and call `menu_look::show_if_active(&view)`.
//!
//! THE MODULE: drop `menu_look/` into the fork's settings sources and add
//! `mod menu_look;`. Nothing else of the fork's menu is replaced.

use menu_look::{view, Control, Line, Row, Section, Tab, View};

// ---------------------------------------------------------------------------
// 1. Your menu state, however your fork already models it. The example below
//    assumes something shaped like larp's: tabs of sections of items.
// ---------------------------------------------------------------------------

struct YourMenuState;

// ---------------------------------------------------------------------------
// 2. Describe the shown tab as menu_look's spec — Row/Section/Tab are plain
//    data; reorder, rename, add or drop rows freely. `layout::LARPCITY_LAYOUT`
//    shows where larpcity puts each kind of setting (Display/Controls/HUD/
//    Memory/Upscaling/Frames + the four untested tabs via `layout::untested_tab`).
// ---------------------------------------------------------------------------

fn tabs(state: &YourMenuState) -> Vec<Tab> {
    let _ = state;
    vec![
        Tab {
            name: "Display".into(),
            sections: vec![
                Section {
                    title: "Output".into(),
                    rows: vec![
                        Row::choice("Resolution", vec!["1280x720".into(), "1920x1080".into()], 1)
                            .help("Resolution", "The output size the picture is drawn at."),
                        Row::switch("Frame rate cap", true)
                            .help("Frame rate cap", "Limits the title's frame rate."),
                    ],
                },
                // The look's own rows live in Display → Menu, like larpcity's
                // LAYOUT (style/see/text/...); ensure_look_rows puts the
                // built-in "Background transparency" + "Theme" rows on top
                // of this same section:
                Section {
                    title: "Menu".into(),
                    rows: vec![Row::choice(
                        "Menu style",
                        vec!["<fork name>".into(), "Larpcity".into()],
                        usize::from(menu_look::active()),
                    )
                    .help(
                        "Menu style",
                        "The fork's own menu, or the Larpcity painted look.",
                    )],
                },
            ],
        },
        Tab {
            name: "Controls".into(),
            sections: vec![Section {
                title: "Pad".into(),
                rows: vec![Row::switch("Invert Y", false)],
            }],
        },
    ]
}

// ---------------------------------------------------------------------------
// 3. Build the View and offer it — one call. `view::build` flattens the
//    spec into `Line`s and finds the picked row's help; fill `cursor` with
//    your menu's row index (headings excluded).
//
//    THE INPUT DEVICE: `pad` below picks the foot buttons' labels — gamepad
//    glyphs (A/B/X/Y, LB/RB, Q/E→LB/RB on the tab strip) vs keyboard names
//    (ENTER/SPACE/F/ESC, Q/E). Set it from whichever device produced the
//    last menu action: your input path already knows (pad state vs key
//    state); remember the last one used and pass it here. Mouse clicks run
//    the same actions as the keyboard, so they take the keyboard labels —
//    there is no third column.
// ---------------------------------------------------------------------------

fn pad_used(state: &YourMenuState) -> bool {
    let _ = state; // your fork's "last menu input came from a pad" flag
    false
}

pub fn show_menu(state: &YourMenuState, cursor: usize) -> bool {
    let mut tabs = tabs(state);
    // Built-in look rows: pins the Display tab's Menu section to the
    // bottom and puts "Background transparency" (always) + "Theme" (when
    // the fork ships >1 theme) on top of it. Call it every frame before
    // `view::build` — the spec is rebuilt per frame anyway, and this
    // keeps the rows' values (the active theme, the see-through pick)
    // fresh. `view::build` applies the transparency pick to `see`
    // itself, so the `see` argument below only matters on "Default".
    let _themed = view::ensure_look_rows(&mut tabs);
    let v: View = view::build(
        "SETTINGS", // the look's title
        &tabs,
        0,      // shown tab
        cursor, // cursor row within the tab
        &[],    // (label, current) options under the help — may be empty
        None,   // Some(i) while picking from `options`
        vec![], // notes: "warning\tplain help" per line
        None,   // foot note: menu notes only, e.g. "takes effect
        // at next start" — never control hints (the
        // buttons already show them)
        pad_used(state), // last input was a gamepad (else keyboard/mouse)
        false,           // the "reset the tab?" overlay is up
        0,               // see-through 0..=100
        1.0,             // text scale (1.0 = the 1080p reference)
    );
    if menu_look::show_if_active(&v) {
        return true; // painted look is up
    }
    classic_show(state) // the fork's own panel, unchanged
}

// `classic_show` is whatever the fork already does today
// (`overlay::show(panel)` etc.) — not part of this patch.
// Call `show_menu` every frame while the menu is open, at the same
// cadence as the classic show: the View is a snapshot, so each call
// refreshes the picture — and because both looks write the overlay's
// single middle slot, switching styles swaps them with no overlap.
fn classic_show(_state: &YourMenuState) -> bool {
    true
}

// ---------------------------------------------------------------------------
// 4. The fork's own menu gets the switch — added to the fork's EXISTING
//    settings list, stored by the fork's own settings system (or just
//    menu_look::style's ini):
//
//      Row { label: "Menu style", values: ["<fork>", "Larpcity"], ... }
//      on change: menu_look::set_active(value == "Larpcity")
//
//    The built-in rows are automatic — in the fork's value-changed path,
//    BEFORE normal dispatch, intercept them by label:
//
//      if menu_look::row_activated(&row.label) {
//          // a built-in row ("Background transparency" or "Theme") just
//          // cycled — persist and stop; they are not fork settings, so
//          // nothing else should run for them.
//          menu_look::save(&menu_look_ini_path);
//          return;
//      }
//
//    Startup:   menu_look::load(&menu_look_ini_path);
//    On change: menu_look::save(&menu_look_ini_path);   // or on exit
//
// Hiding: `larp_gpu::overlay::hide()` clears the middle place, same as the
// classic panel path — call it when the menu closes. Both looks share it.
//
// Key toggle while the menu is open (larp uses M): `menu_look::toggle()`.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 5. INPUT — the larpcity control map (full contract: CONTROLS.md). The
//    painted look assumes these actions and nothing else:
//
//      keyboard          pad
//      -------           ---------------------------
//      Up/Down           D-pad / left stick   -> move row
//      Left/Right        D-pad / left stick   -> step the value
//      Enter             A                    -> chooser (>2 values) / step
//      Esc               B                    -> back / close
//      Q, E, PgUp, PgDn  LB, RB                -> previous / next tab
//      Space             X                    -> reset row to default
//      F                 Y                    -> "reset the tab?" overlay
//      F10               View+Menu chord      -> open / close
//
//    Semantics that matter:
//      - LEFT/RIGHT never switch tabs — they step the hovered value,
//        wrapping through `default` + every choice.
//      - CONFIRM opens the chooser only when the row has >2 values
//        (default + choices) and is not env-fixed; inside it UP/DOWN move,
//        CONFIRM takes, BACK cancels — LEFT/RIGHT do nothing there.
//      - RESET_ALL shows `ask_reset`; CONFIRM=yes, BACK=no, nothing else.
//      - A locked row (env-fixed, or dead because another option took
//        over — CONTROLS.md "Locked rows") ignores value actions and
//        shows a note; the chooser never opens for it.
//      - `pad` (above) follows the last device used so foot buttons
//        draw pad glyphs vs keyboard names.
//
//    Plumbing (CONTROLS.md has the full contract):
//      - Feed act_on pressed EDGES (`held & !held_last`), not levels;
//        only UP/DOWN/LEFT/RIGHT auto-repeat (350 ms, then every 90 ms).
//      - Swallow the closing press so it can't leak into the game.
//      - While the menu is open the game gets no pad/keys at all.
// ---------------------------------------------------------------------------

// The menu's action bits, however your fork names them — keep the same
// nine actions: UP, DOWN, LEFT, RIGHT, CONFIRM, BACK, PREV_PAGE,
// NEXT_PAGE, RESET, RESET_ALL, TOGGLE.
//
// fn act_on(state: &mut YourMenuState, act: u32) {
//     // 1. ask_reset up? CONFIRM resets the tab's non-env rows, BACK cancels.
//     // 2. choosing (edit) open? UP/DOWN cycle picks, CONFIRM apply, BACK cancel.
//     // 3. UP/DOWN -> cursor; PREV/NEXT_PAGE -> tab;
//     //    RESET_ALL -> ask_reset = true;
//     //    CONFIRM && values > 2 && !locked -> open chooser;
//     //    LEFT|RIGHT|CONFIRM|RESET -> step (LEFT back, others forward;
//     //      RESET -> default; locked -> note instead);
//     //    BACK -> close.
// }

// Suppress dead-code noise for the skeleton.
#[allow(dead_code)]
fn unused(_: Control, _: Line) {}
