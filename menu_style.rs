//! menu_style.rs — the fork-menu toggle for the Larpcity look.
//!
//! Drop-in module: keeps whether the settings menu wears the fork's own
//! look or the Larpcity painted look, persisted to a small ini file the
//! fork chooses (larp uses `menu_style.ini` beside `settings.ini`).
//!
//! Wiring (see glue-example.rs):
//!   - add ONE row to the fork's existing settings menu, e.g.
//!     "Menu style" with values [<fork's name>, "Larpcity"] (or an on/off
//!     switch) — the fork's own settings system stores nothing new;
//!     the row's apply calls `menu_style::set_larpcity(on)`.
//!   - in the fork's menu show path: `if menu_style::larpcity()` try
//!     `lookpaint::show(&view)` first, fall back to the fork's classic
//!     panel when it returns false; otherwise show the classic panel.
//!   - call `menu_style::load(&path)` once at startup and
//!     `menu_style::save(&path)` after `set_larpcity` (or on exit).
//!
//! Nothing here touches the fork's menu layout — the toggle is just a
//! value the fork's own row reads and writes.

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 = the fork's own look, 1 = the Larpcity painted look.
static LARPCITY: AtomicU8 = AtomicU8::new(0);

/// Whether the Larpcity look is selected.
pub fn larpcity() -> bool {
    LARPCITY.load(Ordering::Relaxed) != 0
}

/// Selects the look: `true` = Larpcity painted menu, `false` = the fork's own.
pub fn set_larpcity(on: bool) {
    LARPCITY.store(u8::from(on), Ordering::Relaxed);
}

/// Flips the look (e.g. bound to a key while the menu is open).
pub fn toggle() {
    set_larpcity(!larpcity());
}

/// Reads `menu_look = larpcity|classic` (or `menu_style = ...`) from `path`.
/// Missing file or key keeps the current value (default: the fork's look).
pub fn load(path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    for line in text.lines() {
        let line = line.trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if matches!(key.trim(), "menu_look" | "menu_style") {
            set_larpcity(value.trim().eq_ignore_ascii_case("larpcity"));
        }
    }
}

/// Writes the current look to `path` as `menu_look = ...`.
pub fn save(path: &Path) -> std::io::Result<()> {
    let text = format!(
        "menu_look = {}\n",
        if larpcity() { "larpcity" } else { "classic" }
    );
    std::fs::write(path, text)
}
