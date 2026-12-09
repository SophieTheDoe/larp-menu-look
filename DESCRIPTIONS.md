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

## Don't

- Don't invent names for values whose effect is unknown — a bare
  number plus an honest `about` beats a confident wrong name.
- Don't label env-var-fixed options as changeable; the menu shows a
  note instead (`CONTROLS.md`).
- Match the file's stored text exactly — `choices[].text` is what
  `settings.ini` writes; renaming changes the file format.
