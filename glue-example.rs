//! glue-example.rs — how a fork feeds its own menu state into `lookpaint`,
//! and how the fork's own menu gets the switch between the two looks.
//!
//! This is NOT larp's glue (larp's `settings/look.rs::view()` is ~350 lines
//! tied to its settings table, i18n catalogs and start-options system).
//! It is a skeleton showing the contract: your menu already knows its tabs,
//! sections, rows, current values and help text — translate that into a
//! `lookpaint::View` and call `lookpaint::show(&view)` instead of (or beside,
//! behind a style toggle) your classic `overlay::show(panel)` call.
//!
//! Forks keep their own layout: reorder tabs, rename sections, add rows,
//! drop rows — the painter only sees `View` data.
//!
//! THE TOGGLE (menu_style.rs): nothing of the fork's menu is replaced. The
//! fork adds ONE row to its existing settings list — e.g. "Menu style" with
//! values [<fork name>, "Larpcity"] — whose apply calls
//! `menu_style::set_larpcity(on)`. The fork's normal show path then branches:
//! Larpcity selected -> `lookpaint::show(&view)` (classic panel as fallback);
//! otherwise -> the fork's own panel, exactly as before. The choice persists
//! via `menu_style::load/save` on a small ini the fork picks.

use lookpaint::{show as show_look, Control, Line, View};

// ---------------------------------------------------------------------------
// 1. Your menu state, however your fork already models it. The example below
//    assumes something shaped like larp's: tabs of sections of items.
// ---------------------------------------------------------------------------

struct Row_ {
    label: String,
    /// All values the row cycles through, in order.
    values: Vec<String>,
    /// Index of the current value.
    at: usize,
    /// True for a boolean row (drawn as a switch).
    on_off: bool,
    /// Unavailable (e.g. fixed by an env var or another setting).
    dim: bool,
    /// Change waits for a restart — draws the pink dot.
    pending: bool,
    help_title: String,
    help_text: String,
}

struct Section {
    title: String,
    rows: Vec<Row_>,
}

struct Tab {
    name: String,
    sections: Vec<Section>,
}

// ---------------------------------------------------------------------------
// 2. Build the View from your state. `picked` is the index into `lines` of
//    the cursor's row (headings count). `choosing` is Some(i) while the user
//    picks from `options`.
// ---------------------------------------------------------------------------

fn build_view(
    title: &str,
    tabs: &[Tab],
    tab: usize,
    cursor_row: usize, // row index within the tab, headings excluded
    help: &(String, String),
    options: &[(String, bool)],
    choosing: Option<usize>,
    notes: Vec<String>,
    foot_note: Option<String>,
    pad: bool,
    ask_reset: bool,
    see: u8,
    text: f32,
) -> View {
    let mut lines = Vec::new();
    let mut picked = 0;
    let mut n = 0;
    for section in &tabs[tab].sections {
        lines.push(Line::Heading(section.title.clone()));
        for row in &section.rows {
            if n == cursor_row {
                picked = lines.len();
            }
            n += 1;
            lines.push(Line::Row {
                label: row.label.clone(),
                value: row.values[row.at].clone(),
                values: row.values.clone(),
                control: if row.on_off {
                    Control::Switch(row.at != 0)
                } else {
                    Control::Choice
                },
                dim: row.dim,
                pending: row.pending,
            });
        }
    }
    View {
        chinese: false, // set from your i18n when CJK is active
        title: title.into(),
        tabs: tabs.iter().map(|t| t.name.clone()).collect(),
        tab,
        lines,
        picked,
        help_title: help.0.clone(),
        help_text: help.1.clone(),
        options: options.to_vec(),
        choosing,
        notes,
        foot_note,
        pad,
        ask_reset,
        see,
        text,
        words: View::english_words(), // or your localized Words
    }
}

// ---------------------------------------------------------------------------
// 3. The fork's own menu row — added to the fork's EXISTING settings list,
//    stored by the fork's own settings system (or just menu_style.rs):
//
//      Row { label: "Menu style", values: ["<fork>", "Larpcity"], ... }
//      on change: menu_style::set_larpcity(value == "Larpcity")
//
//    Startup:   menu_style::load(&menu_style_ini_path);
//    On change: menu_style::save(&menu_style_ini_path);   // or on exit
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 4. Show it — branch on the toggle inside the fork's existing show path:
// ---------------------------------------------------------------------------

pub fn show_menu(state: &YourMenuState) -> bool {
    if menu_style::larpcity() {
        let view = build_view(/* ...from state... */);
        if show_look(&view) {
            return true; // painted look is up
        }
        // Painting failed (no GDI / headless): fall through to classic.
    }
    classic_show(state) // the fork's own panel, unchanged
}

// `classic_show` is whatever the fork already does today
// (`overlay::show(panel)` etc.) — not part of this patch.
fn classic_show(_state: &YourMenuState) -> bool {
    true
}

// Hiding: `larp_gpu::overlay::hide()` clears the middle place, same as the
// classic panel path — call it when the menu closes. Both looks share the
// same hide.

// ---------------------------------------------------------------------------
// Notes for the fork author:
// - `see` (0..=100) is background see-through; it needs the overlay's alpha
//   `blend` pass (in overlay-painted.patch). Without it the picture still
//   shows, just opaque.
// - `text` is the text scale (1.0 = 1080p reference); larp derives it from
//   its UI-scale setting — any f32 works.
// - `ask_reset` swaps the whole picture for the "reset this tab?" overlay;
//   your input handler still owns what Y/RESET actually does.
// - The painter runs on GDI (Windows only). On non-Windows or if GDI is
//   unavailable, `show` returns false and you keep your classic panel.
// ---------------------------------------------------------------------------

// Suppress dead-code noise for the skeleton.
#[allow(dead_code)]
struct YourMenuState;
#[allow(dead_code)]
mod menu_style {
    pub fn larpcity() -> bool {
        false
    }
}
