# Worked example: a complete tab layout

A production tab arrangement for a fork with ~100 settings — the one
running in our TableFlip fork. Use it as a reference for how to group a
large flat option list into `menu_look` tabs: tested options get their
own tabs first, untested ones are grouped by *what they are*, and
anything genuinely unknowable falls into a final "Untested" tab.

The pattern is fork-independent: `TESTED_TABS` + `GROUP_TABS` key lists,
options keep the settings file's declaration order inside their tab,
and `def.page` (the ini section) is untouched — tabs are a view-only
grouping. Tab order follows larpcity's `LAYOUT`/`UNTESTED_TABS`: tested
tabs first in larp's order, then the untested groups in larp's order
(Quality, Shadows, Textures, Water and volumetrics).

## Display (tested)

| Option | Key |
|---|---|
| Resolution | `resolution` |
| Frame-rate cap | `frame_rate` |
| Sync interval | `sync_interval` |
| Gamma | `gamma` |
| Variable-rate shading | `vrs_enabled` |
| Map multisampling | `map_msaa` |

## Upscaling (tested)

| Option | Key |
|---|---|
| Upscaler | `upscaler` |
| Upscaler mode | `upscaler_mode` |
| Upscaler sharpening | `upscaler_sharpening` |
| Render scale (title's) | `scaling_mode` |
| Temporal anti-aliasing | `taa` |
| Texture detail | `texture_detail` |

## Frames (tested)

| Option | Key |
|---|---|
| Frame generation | `frame_generation` |
| Frame generator | `frame_generator` |
| NVIDIA Reflex | `reflex` |
| Motion blur | `motion_blur` |
| Motion blur limit | `motion_blur_limit` |
| Motion blur scale | `motion_blur_scale` |

## Ray tracing (tested)

| Option | Key |
|---|---|
| Ray-tracing structure quality | `bvh_quality` |
| Ray-traced sun shadows | `rt_directional_shadows` |
| Ray-traced local shadows | `rt_local_shadows` |
| Ray-traced distant lights | `rt_lod_light_shadows` |
| Ray-traced moving shadows | `rt_dynamic_shadows` |

## Quality (untested)

| Option | Key |
|---|---|
| Global illumination quality | `global_illumination_quality` |
| Lighting quality | `lighting_quality` |
| Mirror quality | `mirror_quality` |
| Particle quality | `particle_quality` |
| Reflection quality | `reflection_quality` |
| Subsurface scattering | `subsurface_scatter_quality` |
| Decal quality | `decal_quality` |
| Deep surface quality | `deepsurface_quality` |
| Fur display quality | `fur_display_quality` |
| Hair memory budget | `hair_gpu_memory_budget` |
| Hair simulation quality | `hair_simulation_quality` |
| Tree quality | `tree_quality` |
| Tree tessellation | `tree_tessellation_enabled` |
| Tessellation | `tessellation` |
| Time-of-day quality | `timecycle_quality` |
| Damage models | `damage_models_enabled` |
| Light through thin surfaces | `alpha_transmission` |
| Screen-space samples | `ssro_sample_count` |
| Lens flare resolution shift | `lens_flares_screen_res_div_exponent` |
| Imposter quality | `imposter_quality` |
| Vehicle detail bias | `vehicle_lod_bias` |
| High-detail vehicles | `vehicle_hd_count` |
| Grass detail distance | `grass_lod` |
| Small object cull size | `small_cull_threshold` |
| Desired frame rate | `desired_fps` |
| Graphics quality preset | `graphics_quality_preset` |
| Sharpening strength (adv.) | `sharpen_intensity` |
| Asynchronous compute | `async_compute_enabled` |
| Transfer queues | `transfer_queues_enabled` |

## Shadows (untested)

| Option | Key |
|---|---|
| Sun shadow quality | `directional_shadow_quality` |
| Local shadow quality | `local_shadow_quality` |
| Sun screen-space shadows | `directional_screen_space_shadow_quality` |
| Height-map shadow quality | `world_height_shadow_quality` |
| See-through shadow quality | `shadow_alpha_shadow_quality` |
| Tinted see-through shadows | `shadow_alpha_tinted_shadows` |
| Grass shadows | `shadow_grass_shadows` |
| Long shadows | `shadow_long_shadows` |
| Particle shadows | `shadow_particle_shadows` |
| Soft shadows | `shadow_soft_shadows` |

## Textures (untested)

| Option | Key |
|---|---|
| Texture streaming quality | `texture_streaming_quality` |
| Texture upgrades a frame | `max_tex_upgrades_per_frame` |
| Decoration texture shift | `decoration_resolution_shift` |
| People texture limit | `ped_max_texture_quality` |
| People props texture limit | `ped_prop_max_texture_quality` |
| Parallax occlusion quality | `pom_quality` |
| Vehicle texture limit | `vehicle_max_texture_quality` |
| Weapon texture limit | `weapon_max_texture_quality` |
| Texture distance, all | `tex_lod_scale_global` |
| Texture distance, high mat. | `tex_lod_scale_mat_high` |
| Texture distance, medium mat. | `tex_lod_scale_mat_med` |
| Texture distance, low mat. | `tex_lod_scale_mat_low` |
| Texture distance, buildings | `tex_lod_scale_buildings` |
| Texture distance, objects | `tex_lod_scale_objects` |
| Texture distance, HD models | `tex_lod_scale_hd` |
| Texture distance, lone HD | `tex_lod_scale_orphan_hd` |
| Texture distance, distant | `tex_lod_scale_lod` |
| Texture distance, far 1 | `tex_lod_scale_slod1` |
| Texture distance, far 2 | `tex_lod_scale_slod2` |
| Texture distance, far 3 | `tex_lod_scale_slod3` |
| Texture distance, far 4 | `tex_lod_scale_slod4` |
| Object detail distance | `lod_scale` |
| Texture level bias | `manual_mip_bias` |
| Texture quality | `texture_quality` |

## Water and volumetrics (untested)

| Option | Key |
|---|---|
| Water quality | `water_quality` |
| Water lighting quality | `water_lighting_quality` |
| Water reflection width | `water_reflection_res_x` |
| Water reflection height | `water_reflection_res_y` |
| Water screen-space reflection | `water_reflection_ssr` |
| Water simulation quality | `water_simulation_quality` |
| Water wave simulation | `water_surface_wave_sim_quality` |
| Water tessellation | `water_tessellation_quality` |
| Volumetrics quality | `volumetrics_quality` |
| Volumetric lighting quality | `volumetrics_lighting_quality` |
| Volumetric full resolution | `volumetrics_raymarch_resolution_unclamped` |

## Placement notes

- **Tested tabs first** (Display / Upscaling / Frames / Ray tracing) —
  these are the options verified in the title's code; they get the
  prominent left-hand tabs.
- **Untested grouped by meaning, not by key prefix.** Shadows collects
  every shadow quality including screen-space and heightmap ones;
  Textures collects all `tex_lod_scale_*` plus per-asset texture limits
  and mip bias; Water and volumetrics keeps fog/light shafts with water.
- **Quality is the honest catch-all** — GI, lighting, materials,
  foliage, tessellation, and the engine toggles (`async_compute_enabled`,
  `transfer_queues_enabled`) whose host effect is unknown but whose
  category is clear. This matches larpcity's `untested_tab` default
  bucket.
- **Borderline calls made deliberately:** `vrs_enabled`/`map_msaa` sit
  in Display though untested (display tech, self-describing);
  `texture_quality` sits in Textures though its reader was never found
  (the name says where it belongs); `desired_fps`,
  `graphics_quality_preset`, `sharpen_intensity` sit in Quality as the
  least-wrong home.
- **"Untested" tab:** any option no tab names lands there automatically
  — currently empty, so it never renders. Keep the fallback; new options
  added to the settings table will appear there until placed.
