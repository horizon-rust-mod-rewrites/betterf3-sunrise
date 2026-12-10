# BetterF3 Sunrise — Feature Parity Roadmap

This document tracks everything needed for `betterf3-sunrise` to reach full feature parity with upstream [TreyRuffy/BetterF3](https://github.com/TreyRuffy/BetterF3) on Sunrise (Minecraft: Java Edition 26.3, SDK `814d486a`).

Items marked **[Mixin]** are powered by the minimal native mixin bridge (`ClientGame::finish_render_frame`) rather than `sunrise-mod-api`. Items marked **[Sunrise API]** still depend on capabilities not yet exposed or replaceable in Sunrise `814d486a`.

---

## 1. Debug Overlay, Shortcuts & Core Behavior

- [x] Exponential slide-in (ease-out, `200 -> 0`) and slide-out (ease-in, `0 -> 300`) animation matching `DebugMixin`
- [x] Hide boss bar (`minecraft:boss_overlay`) and scoreboard sidebar (`minecraft:scoreboard_sidebar`) while HUD is visible
- [x] `auto_f3`, `disable_mod`, `space_modules`, `shadow_text`, `enable_animations`, `animation_speed`, `font_scale`, `background_color`, `background_opacity`
- [x] Suppress vanilla F3 overlay on non-chord F3 toggle (`input_key` + **[Mixin]** `game.client.debug = false` backstop)
- [x] Respect `F1` HUD hiding (`ClientHost::hud_mode()`) so BetterF3 hides when the HUD is hidden
- [x] Respect `reducedDebugInfo` (**[Mixin]** `game.reduced_debug_info()` hides coordinates, chunks, target, biome, light, highest block, and local difficulty)
- [x] `always_enable_tps` (FPS/TPS graph) and `always_enable_ping` (ping/bandwidth chart) options (**[Mixin]** `game.client.debug_charts`)
- [ ] `always_enable_profiler` (pie chart) option **[Sunrise API]**
- [ ] `F3 + M` shortcut to open the in-game BetterF3 config screen
- [ ] `F3 + F` / `F3 + Shift + F` to cycle render distance and `F3 + Ctrl + F` / `F3 + Ctrl + Shift + F` to cycle simulation distance with chat feedback (using `ClientHost::apply_vanilla_video_options`)
- [ ] `hide_debug_crosshair` option to hide vanilla's 3D RGB axis crosshair when F3 is active **[Sunrise API]**
- [ ] `enable_performance_optimizations` — dirty-flag / throttled `HudSnapshot` caching instead of rebuilding every frame

---

## 2. In-Game Configuration GUI

- [x] Core general toggles, sliders, color picker, chart prefs, and module enable toggles in Sunrise `Options > Mods`
- [x] JSON persistence in `config/betterf3.json` (module order, per-module colors, `disabled_lines`)
- [ ] Custom in-game `ModConfigScreen` (via Sunrise's `ModScreen` + widgets API) accessible from `F3 + M` and `Options > Mods`:
  - [ ] Left and right column module list editors (add, remove, duplicate, reorder up/down, insert `Empty` spacers)
  - [ ] Per-module editor screen: enable toggle, `name_color`, `value_color`, accent colors (`color_x/y/z`, `color_high/med/low`, `enabled_color`/`disabled_color`, `total_color`), and per-line enable/disable toggles (`disabled_lines`)
  - [ ] Full `GeneralOptionsScreen` exposing all remaining general options
- [ ] Configurable `empty_lines` count on `EmptyModule`

---

## 3. Module & Telemetry Parity

### Already at Parity
- [x] **MinecraftModule**: `minecraft` version/branding line
- [x] **FpsModule**: `fps` with high/medium/low color thresholds (`>= 60` / `>= 20` / `< 20`)
- [x] **CoordsModule**: `player_coords`, `block_coords`, `chunk_relative_coords`, `chunk_coords`, `velocity`, `absolute_velocity`, `horizontal_velocity` (with X/Y/Z axis colors)
- [x] **GraphicsModule**: `graphics` (**[Mixin]**), `clouds` (**[Mixin]**), `shader` (**[Mixin]** + `ClientHost::shader_pack_active()`), `render_distance`, `simulation_distance`, `smooth_lighting`, `particles`, `biome_blend_radius`, `fov`, `entity_distance`
- [x] **SoundModule**: `sounds` (**[Mixin]**), `ambient_sounds` (**[Mixin]**), `mood` (`PlayerRef::ambient_mood()`), `master_volume`
- [x] **SystemModule**: `time`, `runtime`, `memory_usage` (with `>= 90%`/`>= 60%`/`< 60%` color tiers, **[Mixin]**), `allocated_memory` (**[Mixin]**), `allocation_rate` (**[Mixin]**), full `cpu` model (**[Mixin]**), `display`, `gpu` (**[Mixin]**), `gpu_utilization` (**[Mixin]**), `graphics_api` (**[Mixin]**), `gpu_driver` (**[Mixin]**), `frames`

### Partial Parity — Remaining Lines
- [ ] **ChunksModule** (`chunk_sections` **[Mixin]**, `chunk_culling` **[Mixin]**, `pending_chunks` **[Mixin]**, `pending_uploads` **[Mixin]**, `client_chunk_cache` **[Mixin]**, `chunk_loaded`, `loaded_chunks`, `forceloaded_chunks`, `chunk_file` done)
  - [ ] `available_buffers` **[Sunrise API]**
  - [ ] `loaded_chunks_server` & `spawn_chunks` (integrated server chunk counts)
- [ ] **LocationModule** (`dimension`, `facing`, `rotation`, `light`, `highest_block`, `biome`, `local_difficulty`, `day_ticks`, `days_played`, `weather` done)
  - [ ] `slime_chunk` (available via `ChunkRef::is_slime_chunk` on integrated server)
  - [ ] `light_server` (server-side light levels when integrated server is running)
  - [ ] `highest_block_server` (`WorldSurface`, `OceanFloor`, `MotionBlocking`, `MotionBlockingNoLeaves`)
- [ ] **ServerModule** (`server` + remote brand **[Mixin]**, `server_tick` **[Mixin]**, `packets_sent` **[Mixin]**, `packets_received` **[Mixin]**, `ping`, `players`, `language` done)
  - [ ] `tick_manager_status` — running / frozen / stepping (available via `Host::tick_rate_is_frozen()` + `LevelRef::tick_rate()`)
- [ ] **EntityModule** (`particles` **[Mixin]**, `entities` rendered count **[Mixin]**, `camera`, `camera_entity`, `on_ground`, `vehicle` done)
  - [ ] Total entity count + per-`MobCategory` breakdown (`Monster`, `Creature`, `Ambient`, `Axolotls`, `Underground Water Creature`, `Water Creature`, `Water Ambient`, `Misc`)
- [ ] **TargetModule** (`targeted_block`, `id_block`, `block_states`, `targeted_fluid`, `id_fluid`, `fluid_states`, `targeted_entity` done)
  - [ ] `block_tags` — list `#namespace:tag` tags for the targeted block
  - [ ] `fluid_tags` — list `#namespace:tag` tags for the targeted fluid
- [ ] **HelpModule** (`fps_tps_new` **[Mixin]**, `ping` **[Mixin]**, `help` done)
  - [ ] `pie_graph_new` (`F3 + 1`) **[Sunrise API]**

### Missing Modules
- [ ] **MiscLeftModule** & **MiscRightModule** — display third-party mod debug entries registered via `Hooks::register_debug_entries` **[Sunrise API]**

---

## 4. Localization

- [ ] Replace hardcoded English module/line labels in `src/modules.rs` with `Host::translate(...)` lookups
- [ ] Port all 108 upstream language files from `TreyRuffy/BetterF3` (`assets/betterf3/lang/*.json`)

---

## 5. Sunrise Mod Registry & Release Readiness

- [x] Set `license = "MIT"` in `sunrise-mod.toml`
- [ ] Add `icon.png` beside `sunrise-mod.toml`
- [ ] Add `page.toml` beside `sunrise-mod.toml`
- [ ] Tag and publish `v0.1.1` via `.github/workflows/release.yml`
