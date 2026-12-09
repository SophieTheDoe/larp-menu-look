# Writing settings descriptions and value names

Guidance for forks filling in `label`, `about` and `choices` — with
real examples from larpcity/larp and our forks. The menu shows `about`
as the help text of the hovered row and `choices[].text` as the value
names; both should read like they were written for a player, not a
programmer.

## `about` — one line, what it does and when it applies

Good examples (verbatim from the forks):

- `"Frames a second the title aims for: the frame interval it asks for and the least step of its game clock."` — `frame_rate`
- `"Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it)."` — `resolution`
- `"Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the panel, F9)."` — `texture_detail`
- `"The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards."` — `reflex`
- `"Quality of the sun's screen-space shadows."` — `directional_screen_space_shadow_quality`

Pattern: **what it is → what changing it does → caveat/when it matters**.
Honest uncertainty is fine and encouraged for unverified options:
`"...; no reader of it was found."` (`desired_fps`, `texture_quality`,
`graphics_quality_preset`, `sharpen_intensity`).

Avoid: restating the label ("Quality of particles." for "Particle
quality" is the accepted floor, but add the *what* when known); jargon
without payoff; promises the fork can't keep.

## `choices[].text` — name the meaning, keep the unit when it's the point

**Name them** when the number is an enum or a mode:

| Key | Choices |
|---|---|
| `texture_detail` | `full`, `1 level down`, `2 levels down` |
| `upscaler_mode` | `native`, `ultra quality`, `quality`, `balanced`, `performance`, `ultra performance` |
| quality presets | `low`, `medium`, `high`, `ultra` |
| switches | `off`, `on` |
| `frame_generation` | `off`, `2x`, `3x`, `4x` |
| `reflex` | `off`, `on`, `boost` |
| `resolution` | `1920x1080`, `2560x1440`, ... (the size IS the name) |

**Keep numbers** when the value is a real scalar the user tunes —
the number *is* the information:

- `frame_rate`: `30`, `40`, `60` (fps)
- `gamma`: `0`–`30` (the title's gamma index; its `about` gives the formula)
- `motion_blur`: `4`, `8`, `12`, `16`, `24`, `32` (blur length)
- `lod_scale` / `tex_lod_scale_*`: `0.25`–`4` (distance multipliers)
- `upscaler_sharpening`: `off`, `0.1`–`1` (a 0–1 strength)
- `manual_mip_bias`: `-2`–`1` (bias; `about` explains sign)

Rule of thumb: if two choices would be indistinguishable without the
number (`0.5` vs `0.75` of what?), the `about` must carry the unit —
or rename (`"half"`, `"normal"`, `"double"` for a distance scale works
too, larp chose numbers + a clear `about` instead).

## Resolution-aware values — show the render size next to the name

For options whose value is *a fraction of the output*, a bare name
hides the consequence: `quality` could be 1080p or 720p depending on
the resolution. Larpcity appends the computed size to the choice text:
`quality · 1280 × 720`. The fork computes the strings — `View` just
receives them — so this is fork-side logic, but worth copying:

```rust
// Output size the sizes are figured from, in precedence order:
// env var -> settings file -> title's current -> a sane fallback.
fn output_size(s: &State) -> (u32, u32) { /* ... */ }

// "text · W × H" for the keys that are parts of the output.
fn with_size(s: &State, key: &str, value: f64, text: String) -> String {
    let (w, h) = output_size(s);
    let size = match key {
        // Render scale: choice text is a fraction "a/b".
        "scaling_mode" => fraction_size(w, h, text),
        // Upscaler mode: value is a 0..1 scale, sides round to 16.
        "upscaler_mode" => {
            let side = |x: u32| (((x as f64 * value) / 16.0).round() as u32 * 16).max(16);
            Some((side(w), side(h)))
        }
        _ => None,
    };
    match size {
        Some((a, b)) => format!("{text} · {a} × {b}"),
        None => text,
    }
}
```

Apply it to **every** value of those rows — the row's current value,
each chooser entry, and the `default` entry (compute from the *current*
value for `None` picks, like larp does with `opt.title`).

Pair it with a help note so the math is explained once, not per row:

```
Output: 1920 × 1080. Each value shows the render size it gives.
```

And mark the row that's dead because of another setting — larp's
pattern: `scaling_mode` is unused while an upscaler is on (the
upscaler's mode sets the size instead), `upscaler_mode` is unused
while the upscaler is off. Our forks go further and **lock** the row —
dimmed, value actions and RESET blocked with the reason as a note,
chooser never opens (full contract: `CONTROLS.md` "Locked rows").
Notes either way:

```
Not used: DLSS or FSR is on and its mode sets the render size.
Only used with DLSS or FSR on; the render scale sets the size otherwise.
```

## Don't

- Don't invent names for values whose effect is unknown — a bare
  number plus an honest `about` beats a confident wrong name.
- Don't label env-var-fixed options as changeable; the menu shows a
  note instead (`CONTROLS.md`).
- Match the file's stored text exactly — `choices[].text` is what
  `settings.ini` writes; renaming changes the file format.
