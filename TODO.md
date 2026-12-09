# BetterF3 Sunrise — Feature Parity Roadmap

This document tracks everything needed for `betterf3-sunrise` to reach full feature parity with upstream [TreyRuffy/BetterF3](https://github.com/TreyRuffy/BetterF3) on Sunrise (Minecraft: Java Edition 26.3, SDK `814d486a`).

Items marked **[Sunrise API]** depend on capabilities not yet exposed in Sunrise `814d486a`'s native mod API.

---

## 1. Debug Overlay, Shortcuts & Core Behavior

- [x] Exponential slide-in (ease-out, `200 -> 0`) and slide-out (ease-in, `0 -> 300`) animation matching `DebugMixin`
- [x] Hide boss bar (`minecraft:boss_overlay`) and scoreboard sidebar (`minecraft:scoreboard_sidebar`) while HUD is visible
- [x] `auto_f3`, `disable_mod`, `space_modules`, `shadow_text`, `enable_animations`, `animation_speed`, `font_scale`, `background_color`, `background_opacity`
- [x] Suppress vanilla F3 overlay on non-chord F3 toggle (currently via `ClientHost::debug_overlay_visible()` + synthetic `inject_key`)
- [ ] Replace synthetic `inject_key` suppression with a first-class Sunrise debug-overlay cancel/replace hook **[Sunrise API]**
- [ ] Respect `F1` HUD hiding (`ClientHost::hud_mode()`) so BetterF3 hides when the HUD is hidden
- [ ] Respect `reducedDebugInfo` (hide coordinates, chunk, biome, light, and target details when reduced debug info is active)
- [ ] `F3 + M` shortcut to open the in-game BetterF3 config screen
- [ ] `F3 + F` / `F3 + Shift + F` to cycle render distance and `F3 + Ctrl + F` / `F3 + Ctrl + Shift + F` to cycle simulation distance with chat feedback (using `ClientHost::apply_vanilla_video_options`)
- [ ] `hide_debug_crosshair` option to hide vanilla's 3D RGB axis crosshair when F3 is active **[Sunrise API]**
- [ ] `always_enable_profiler` (pie chart), `always_enable_tps` (FPS/TPS graph), and `always_enable_ping` (ping/bandwidth chart) options **[Sunrise API]**
- [ ] `enable_performance_optimizations` — dirty-flag / throttled `HudSnapshot` caching instead of rebuilding every frame

---

## 2. In-Game Configuration GUI

- [x] Core general toggles, sliders, color picker, and module enable toggles in Sunrise `Options > Mods`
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

### Partial Parity — Remaining Lines
- [ ] **ChunksModule** (`chunk_loaded`, `loaded_chunks`, `forceloaded_chunks`, `chunk_file` done)
  - [ ] `chunk_sections` (rendered / total chunk sections) **[Sunrise API]**
  - [ ] `chunk_culling` (enabled/disabled) **[Sunrise API]**
  - [ ] `pending_chunks`, `pending_uploads`, `available_buffers` **[Sunrise API]**
  - [ ] `client_chunk_cache` **[Sunrise API]**
  - [ ] `loaded_chunks_server` & `spawn_chunks` (integrated server chunk counts)
- [ ] **LocationModule** (`dimension`, `facing`, `rotation`, `light`, `highest_block`, `biome`, `local_difficulty`, `day_ticks`, `days_played`, `weather` done)
  - [ ] `slime_chunk` (available via `ChunkRef::is_slime_chunk` on integrated server)
  - [ ] `light_server` (server-side light levels when integrated server is running)
  - [ ] `highest_block_server` (`WorldSurface`, `OceanFloor`, `MotionBlocking`, `MotionBlockingNoLeaves`)
- [ ] **GraphicsModule** (`render_distance`, `simulation_distance`, `smooth_lighting`, `particles`, `biome_blend_radius`, `fov`, `entity_distance` done)
  - [ ] `shader` — active shader pack name (available via `ClientHost::shader_pack_state()`)
  - [ ] `clouds` — Off / Fast / Fancy cloud status
  - [ ] `graphics` — Fast / Fancy / Fabulous graphics mode **[Sunrise API]**
- [ ] **ServerModule** (`server`, `ping`, `players`, `language` done)
  - [ ] `server_tick` — integrated server MSPT (available via `Host::tick_stats()`)
  - [ ] `tick_manager_status` — running / frozen / stepping (available via `Host::tick_rate_is_frozen()` + `LevelRef::tick_rate()`)
  - [ ] `packets_sent` & `packets_received` (tx/rx packets/sec) **[Sunrise API]**
- [ ] **EntityModule** (`camera`, `camera_entity`, `on_ground`, `vehicle` done)
  - [ ] `entities` — rendered / total entity count + per-`MobCategory` breakdown (`Monster`, `Creature`, `Ambient`, `Axolotls`, `Underground Water Creature`, `Water Creature`, `Water Ambient`, `Misc`)
  - [ ] `particles` — active client particle count **[Sunrise API]**
- [ ] **SoundModule** (`master_volume` done)
  - [ ] `mood` — cave ambience mood percentage (available via `PlayerRef::ambient_mood()`)
  - [ ] `sounds` & `ambient_sounds` — active static/streaming sound channel counts vs. max **[Sunrise API]**
- [ ] **SystemModule** (`time`, `runtime`, `cpu` core count, `display`, `frames` done)
  - [ ] Process memory stats (`memory_usage`, `allocated_memory`, `allocation_rate` in MB/s) with color thresholds (`>= 90%` red, `>= 60%` yellow, `< 60%` green)
  - [ ] Full CPU model string (OS/sysinfo lookup)
  - [ ] `gpu`, `gpu_utilization`, `graphics_api`, `gpu_driver` **[Sunrise API]**
- [ ] **TargetModule** (`targeted_block`, `id_block`, `block_states`, `targeted_fluid`, `id_fluid`, `fluid_states`, `targeted_entity` done)
  - [ ] `block_tags` — list `#namespace:tag` tags for the targeted block
  - [ ] `fluid_tags` — list `#namespace:tag` tags for the targeted fluid
  - [ ] Spacer lines separating targeted block, fluid, and entity sections
- [ ] **HelpModule** (`help` done)
  - [ ] `pie_graph_new` (`F3 + 1`), `fps_tps_new` (`F3 + 2`), `ping` (`F3 + 3`) with enabled/disabled colors **[Sunrise API]**

### Missing Modules
- [ ] **MiscLeftModule** & **MiscRightModule** — display third-party mod debug entries registered via `Hooks::register_debug_entries` **[Sunrise API]**

---

## 4. Localization

- [ ] Replace hardcoded English module/line labels in `src/modules.rs` with `Host::translate(...)` lookups
- [ ] Port all 108 upstream language files from `TreyRuffy/BetterF3` (`assets/betterf3/lang/*.json`)

---

## 5. Sunrise Mod Registry & Release Readiness

- [ ] Add `icon.png` beside `sunrise-mod.toml`
- [ ] Add `page.toml` beside `sunrise-mod.toml`
- [ ] Set `license = "MIT"` in `sunrise-mod.toml`
- [ ] Tag and publish `v0.1.1` via `.github/workflows/release.yml`
