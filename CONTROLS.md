# Larpcity menu controls — the reference map

The painted F10 menu's input contract, as `larpcity/larp` implements it
(`crates/larp-hle/src/settings/look.rs` + `modules/gameinput.rs`). Wire
your fork's menu input to this exactly — the look assumes these actions
and nothing else.

## Actions (bit flags)

| Action | Bit | Keyboard | Pad |
|---|---|---|---|
| `UP` / `DOWN` | — | ↑ / ↓ | D-pad or left stick |
| `LEFT` / `RIGHT` | — | ← / → | D-pad or left stick |
| `CONFIRM` | — | Enter | A |
| `BACK` | — | Esc | B |
| `PREV_PAGE` / `NEXT_PAGE` | — | Q / E, PgUp / PgDn | LB / RB |
| `RESET` | — | Space | X |
| `RESET_ALL` | — | F | Y |
| `TOGGLE` | — | F10 | View+Menu or LB+RB+View chord |

Left stick counts as a d-pad (threshold ~0.5). Q/E and LB/RB are the
*only* tab turn — d-pad Left/Right never switches tabs in the painted
look.

## Semantics (what each press does)

- **UP / DOWN** — move the row cursor (wraps; auto-scrolls).
- **LEFT / RIGHT** — step the hovered option one value on, wrapping
  through `default` + every choice. LEFT steps back, RIGHT forward.
  No edit mode needed — this is the primary value control.
- **CONFIRM (A/Enter)** — on an option with more than two values
  (default + choices), opens the chooser list: UP/DOWN move, CONFIRM
  takes, BACK cancels. On a two-value option it just steps forward
  (same as RIGHT).
- **RESET (X/Space)** — the hovered option back to `default`.
- **RESET_ALL (Y/F)** — asks "Reset settings to default?" overlay for
  the whole tab; CONFIRM resets every non-env option in the tab,
  BACK cancels. While the overlay is up, nothing else acts.
- **PREV_PAGE / NEXT_PAGE** — previous/next tab (wraps).
- **BACK (B/Esc)** — close the menu (or cancel the chooser / the
  reset overlay first).
- **TOGGLE** — open/close the menu.

## Plumbing the fork's input layer must do

- **Edge-trigger, not level.** `pressed = held & !held_last_poll`. Every
  action fires once per press; holding a button does nothing — except
  directions, which auto-repeat: first repeat after **350 ms**, then every
  **90 ms** (larp's `REPEAT_AFTER`/`REPEAT_EVERY`). Non-direction actions
  (CONFIRM, RESET, tab turns, TOGGLE) never repeat.
- **Post-close swallow.** The press that closes the menu (or the pad
  chord that opened it) must not leak into the game on the same/next
  polls. Larpcity swallows input while the closing keys stay held, bounded
  by a 2 s deadline (`SWALLOW_MAX`) so a stuck key can't wedge input.
- **While the menu is open the title gets nothing** — pads at rest, no
  keys — and every poll still runs the menu's share so held state and
  repeats stay correct.
- An option fixed by the launch environment (`env` set) ignores
  LEFT/RIGHT/CONFIRM/RESET and shows a note instead — never let the
  menu write over an env-provided value. CONFIRM on an env-fixed row
  shows the note too; the chooser never opens for it.
- **Locked rows behave identically however they got locked.** A row can
  also be dead because *another option* took over (the title's render
  scale while DLSS/FSR upscales; the upscaler's mode while neither
  does). Treat it exactly like env-fixed: dimmed, every value action
  (step, CONFIRM, RESET) shows the reason as a note, chooser never
  opens, help notes carry the same reason text. Fork-side predicate:

  ```rust
  fn locked(s: &State, key: &str) -> bool {
      env_fixed(key) || dead_by_override(s, key)
  }
  fn dead_by_override(s: &State, key: &str) -> bool {
      match key {
          "scaling_mode" => upscaler_on(s),   // upscaler's mode wins
          "upscaler_mode" => !upscaler_on(s), // render scale wins
          _ => false,
      }
  }
  // upscaler_on reads the CURRENT value of the controlling option —
  // flip `upscaler` itself and the dead/live rows swap immediately.
  ```

  Keep one reason-string per dead row and reuse it for both the
  transient note and the help notes, so they never disagree. Candidates
  to audit: any option whose own `about` says "none with X" / "needs X"
  (e.g. sharpening with the title's upscaler, frame generation without
  upscaling) — verify it truly no-ops before locking it.
- Per-tab cursor and scroll position are kept independently.
- `View.pad` follows the last device used (`pad && no keys`) so the
  foot buttons draw pad glyphs (A/B/X/Y/LB/RB) vs keyboard ones
  (ENTER/SPACE/Q/E...).
- `View.ask_reset` swaps the whole picture for the reset overlay;
  CONFIRM=yes, BACK=no.
- Foot buttons come from `View::english_words().buttons` — five slots:
  `(word, key-char)` right-to-left: `'Y'` reset-all, `'X'` reset,
  `'T'` tab turn, `'A'` select, `'B'` back. Empty word hides the button.
- `View.foot_note` is for the menu's **note line only** — transient
  messages ("set by the launch environment", "takes effect at next
  start"). Never put control hints there: the foot buttons already
  show every control, and a hint string duplicates them.

## Minimal `act_on` skeleton

```rust
// `act` is pressed edges + repeating directions only — see "Plumbing".
// choosing (edit) mode: UP/DOWN cycle, CONFIRM apply, BACK cancel —
// LEFT/RIGHT do nothing here.
if let Some(e) = menu.edit { /* ... */ return; }
match act {
    UP => cursor = cursor.prev(),
    DOWN => cursor = cursor.next(),
    PREV_PAGE => tab = tab.prev(),
    NEXT_PAGE => tab = tab.next(),
    RESET_ALL => ask_reset = true,
    CONFIRM if values > 2 && !locked => edit = Some(current),
    LEFT | RIGHT | CONFIRM | RESET => {
        if locked { show_note(why_locked) }
        else if act & RESET != 0 { set_default() }
        else { step(back: act & LEFT != 0) }  // CONFIRM steps forward
    }
    BACK => close(),
}
```
