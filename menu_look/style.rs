//! Whether the settings menu wears the fork's own look or this painted
//! one, plus the persisted choices (`menu_look`, `menu_theme`) — one
//! small ini file the fork picks (larp uses `menu_style.ini` beside
//! `settings.ini`).
//!
//! Wiring (see glue-example.rs):
//!   - add ONE row to the fork's existing settings menu, e.g.
//!     "Menu style" with values [<fork's name>, "Larpcity"] — the fork's
//!     own settings system stores nothing new; the row's apply calls
//!     [`set_active`]. Theme switching needs no row of the fork's own:
//!     `view::ensure_theme_row` adds a "Theme" row to the painted spec
//!     whenever more than one theme exists, and `theme::row_activated`
//!     consumes its changes (both persisted here as `menu_theme`).
//!   - in the fork's menu show path: `menu_look::show_if_active(&view)`
//!     tries the painted look and returns true; on false (painting
//!     failed) show the fork's classic panel, unchanged.
//!   - call [`load`] once at startup and [`save`] after a change (or on exit).
//!
//! Nothing here touches the fork's menu layout — the choices are just
//! values the fork's own rows read and write.

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 = the fork's own look, 1 = the Larpcity painted look.
static ACTIVE: AtomicU8 = AtomicU8::new(0);

/// Whether the painted look is selected.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed) != 0
}

/// Selects the look: `true` = painted menu, `false` = the fork's own.
pub fn set_active(on: bool) {
    ACTIVE.store(u8::from(on), Ordering::Relaxed);
}

/// Flips the look (e.g. bound to a key while the menu is open).
pub fn toggle() {
    set_active(!active());
}

/// Reads `menu_look = larpcity|classic` and `menu_theme = <name>` from
/// `path`. Missing file or keys keep the current values (defaults: the
/// fork's look, the first theme).
pub fn load(path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    for line in text.lines() {
        let line = line.trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "menu_look" | "menu_style" => set_active(value.trim().eq_ignore_ascii_case("larpcity")),
            "menu_theme" => {
                super::theme::set_theme(value.trim());
            }
            _ => {}
        }
    }
}

/// Writes the current choices to `path` as `menu_look = ...` and
/// `menu_theme = ...`.
pub fn save(path: &Path) -> std::io::Result<()> {
    let text = format!(
        "menu_look = {}\nmenu_theme = {}\n",
        if active() { "larpcity" } else { "classic" },
        super::theme::theme_name(),
    );
    std::fs::write(path, text)
}
