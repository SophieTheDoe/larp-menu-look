# Launch-time options — making `at_launch` settings menu-editable

Some settings can only take effect at the next start (the title reads
them once, to create its window/back buffers/etc.). Upstream forks
usually hide them from the menu AND the file entirely — a choice that
does nothing until restart, with nothing naming what sets it. Our forks
instead **show them as normal rows that apply at next start**: the
player picks a value, it lands in `settings.ini`, and the next launch
honours it. Worked example: `resolution` in our TableFlip fork.

## The recipe (fork settings layer, not the look)

1. **Menu** — drop the `at_launch` filter so the row appears. Keep its
   `When::Start(why)` tag: the row's status reads "at the next start
   (why)" and help notes say the same.
2. **File** — accept the key in `settings.ini` (remove the
   `at_launch → ignore + warn` branch in the loader) and emit it in the
   generated template with its `when()` doc text
   ("Takes effect at the next start (...).").
3. **Effective value = env → file → default.** Introduce one accessor —
   our forks call it `written()` — returning `env` if the launch
   environment sets the option, else the file/menu value, else `None`.
   Everything that needs "what will actually be used" reads through it:
   - the menu's shown value,
   - `output_size()` (so `with_size` render sizes and the overlay's
     resolution readout see the *pending* value, not the running one),
   - the startup log line ("2560x1440 from the file" vs "from
     VICTORY_RESOLUTION").
4. **Env still wins.** When the env var is set the row shows
   env-fixed (dimmed, note-only) exactly like any other env option —
   the file value must never override it. The env check stays first in
   the precedence chain; only the *file* path was added.

## What the player sees

- Row is selectable; stepping/chooser works normally.
- Status/help: "at the next start (the title makes its window and
  back buffers once)" — reuse the option's existing `When::Start(why)`
  text, don't invent new wording.
- After changing: a transient note can say it applies next start —
  but the persistent status already says it, so a note is optional.

## Gotchas

- **Don't apply it live.** If the title truly reads the value once at
  init, writing it mid-run is a lie — the whole point of `When::Start`
  is the delay. Anything that *can* apply live should be `When::Now`.
- **`output_size()` consumers**: anything computing render sizes,
  overlay resolution readouts or scissor math must use `written()`, or
  the menu will show sizes for the *old* resolution until restart.
- **File round-trip**: `settings.ini` stores the text form
  (`2560x1440`); parse must accept exactly what the menu writes —
  `choices[].text` is the file format (see DESCRIPTIONS.md "Don't").
- **Env-fixed detection** is unchanged: `env.is_some()` → locked row,
  regardless of file contents.
