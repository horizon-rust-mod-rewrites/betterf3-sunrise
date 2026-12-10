//! BetterF3 debug modules: snapshot collection from `ClientHost` + native mixin telemetry
//! and pure line formatting.

use std::ops::ControlFlow;
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::{CameraType, ClientHost, CrosshairTarget, Heightmap, LightLayer};

use crate::colors;
use crate::config::{BetterF3Config, ModuleConfig, ModuleKind};
use crate::telemetry::{self, NativeTelemetry};
use crate::text::{StyledLine, StyledSegment};

/// A block targeted by the player's crosshair (or raycast).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetBlockInfo {
    pub pos: [i32; 3],
    pub block_id: String,
    pub properties: Vec<(String, String)>,
}

/// A fluid at the targeted block position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetFluidInfo {
    pub pos: [i32; 3],
    pub fluid_id: String,
    pub source: bool,
    pub falling: bool,
    pub amount: u8,
}

/// An entity targeted by the player's crosshair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetEntityInfo {
    pub name: String,
    pub entity_type: String,
}

/// Point-in-time snapshot of all client telemetry displayed by BetterF3 modules.
#[derive(Clone, Debug)]
pub struct HudSnapshot {
    // Version & runtime
    pub game_version: String,
    pub sunrise_version: String,
    pub gui_size: [f32; 2],
    pub gui_scale: u32,
    pub wall_time_hms: String,
    pub cpu_cores: usize,

    // Frame / FPS stats
    pub fps: f32,
    pub frame_time_ms: Option<f64>,
    pub rendered_frames: u64,
    pub max_fps: u32,
    pub vsync: bool,

    // Graphics options
    pub render_distance: i32,
    pub simulation_distance: i32,
    pub smooth_lighting: bool,
    pub particles: u8,
    pub biome_blend: i32,
    pub entity_distance: f32,
    pub fov: f32,
    pub shader_pack_active: bool,

    // Audio options
    pub master_volume: f32,
    pub ambient_mood: Option<f32>,

    // Server / session
    pub integrated_server: bool,
    pub server_name: Option<String>,
    pub server_address: Option<String>,
    pub latency_ms: Option<u32>,
    pub online_players: Option<usize>,
    pub language: Option<String>,

    // Player / camera / coordinates
    pub position: [f64; 3],
    pub velocity: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: Option<bool>,
    pub camera_type: CameraType,
    pub camera_entity_name: Option<String>,
    pub vehicle_name: Option<String>,

    // World / chunks / location
    pub dimension: String,
    pub chunk_loaded: bool,
    pub loaded_chunks: Option<usize>,
    pub forced_chunks: Option<usize>,
    pub sky_light: Option<i32>,
    pub block_light: Option<i32>,
    pub highest_world_surface: Option<i32>,
    pub highest_motion_blocking: Option<i32>,
    pub biome: Option<String>,
    pub difficulty_name: Option<String>,
    pub local_difficulty: Option<f32>,
    pub day_time: Option<i64>,
    pub raining: bool,
    pub thundering: bool,

    // Crosshair targets
    pub target_block: Option<TargetBlockInfo>,
    pub target_fluid: Option<TargetFluidInfo>,
    pub target_entity: Option<TargetEntityInfo>,

    // Internal client telemetry bridged via native mixin
    pub native: NativeTelemetry,
}

impl HudSnapshot {
    /// Collect a fresh snapshot of client telemetry from Sunrise's `ClientHost` and native bridge.
    pub fn capture(host: &dyn ClientHost, gui_size: [f32; 2]) -> Self {
        let gfx = host.graphics_options();
        let audio = host.audio_options();
        let session = host.client_session();
        let frame_stats = session.client_frame_stats();
        let server = session.client_server();
        let online_players = session.client_tab_list().ok().flatten().map(|tab| {
            let mut count = 0usize;
            let _ = tab.visit_entries(&mut |_| {
                count += 1;
                ControlFlow::Continue(())
            });
            count
        });
        let camera = host.camera();
        let cam_entity = host.camera_entity();
        let ambient_mood = host.local_player().and_then(|p| p.ambient_mood(host));

        let position = cam_entity
            .and_then(|e| e.position(host))
            .or_else(|| camera.as_ref().map(|c| c.position))
            .unwrap_or([0.0, 0.0, 0.0]);
        let velocity = cam_entity
            .and_then(|e| e.delta_movement(host))
            .unwrap_or([0.0, 0.0, 0.0]);
        let (yaw, pitch) = cam_entity
            .and_then(|e| e.rotation(host))
            .map(|r| (r[0], r[1]))
            .or_else(|| camera.as_ref().map(|c| (c.yaw, c.pitch)))
            .unwrap_or((0.0, 0.0));
        let on_ground = cam_entity.and_then(|e| e.on_ground(host));
        let camera_entity_name = cam_entity.and_then(|e| {
            e.name(host)
                .or_else(|| e.kind(host).and_then(|k| k.id(host)).map(|id| id.to_string()))
        });
        let vehicle_name = cam_entity
            .and_then(|e| e.vehicle(host))
            .and_then(|v| {
                v.name(host)
                    .or_else(|| v.kind(host).and_then(|k| k.id(host)).map(|id| id.to_string()))
            });

        let block_pos = [
            position[0].floor() as i32,
            position[1].floor() as i32,
            position[2].floor() as i32,
        ];
        let dimension = host.dimension().to_owned();
        let level = cam_entity
            .and_then(|e| e.level(host))
            .or_else(|| host.level(&dimension));

        let chunk_loaded = level.is_some_and(|lvl| lvl.is_loaded(host, block_pos));
        let loaded_chunks = level.and_then(|lvl| {
            let mut count = 0usize;
            lvl.visit_loaded_chunks(host, &mut |_| {
                count += 1;
                ControlFlow::Continue(())
            })
            .ok()
            .map(|_| count)
        });
        let forced_chunks = level.and_then(|lvl| {
            let mut count = 0usize;
            lvl.visit_forced_chunks(host, &mut |_| {
                count += 1;
                ControlFlow::Continue(())
            })
            .ok()
            .map(|_| count)
        });
        let sky_light = level.and_then(|lvl| lvl.brightness(host, LightLayer::Sky, block_pos));
        let block_light = level.and_then(|lvl| lvl.brightness(host, LightLayer::Block, block_pos));
        let biome = level.and_then(|lvl| lvl.client_biome(host, block_pos));
        let difficulty_name = level
            .and_then(|lvl| lvl.difficulty(host))
            .map(str::to_owned);
        let local_difficulty = level
            .and_then(|lvl| lvl.local_difficulty(host, block_pos))
            .map(|d| d.effective);
        let raining = level.and_then(|lvl| lvl.is_raining(host)).unwrap_or(false);
        let thundering = level
            .and_then(|lvl| lvl.is_thundering(host))
            .unwrap_or(false);

        let highest_world_surface = level.and_then(|lvl| {
            let mut height = None;
            let _ = lvl.visit_surface_heights(
                host,
                &[(block_pos[0], block_pos[2])],
                Heightmap::WorldSurface,
                &mut |_, h| {
                    height = h;
                    ControlFlow::Break(())
                },
            );
            height
        });
        let highest_motion_blocking = level.and_then(|lvl| {
            let mut height = None;
            let _ = lvl.visit_surface_heights(
                host,
                &[(block_pos[0], block_pos[2])],
                Heightmap::MotionBlocking,
                &mut |_, h| {
                    height = h;
                    ControlFlow::Break(())
                },
            );
            height
        });

        let day_time = host.clock().map(|c| c.day_time);

        let mut target_block = None;
        let mut target_fluid = None;
        let mut target_entity = None;

        match host.crosshair_target() {
            Some(CrosshairTarget::Block { pos, state, .. }) => {
                let coords = [pos.x, pos.y, pos.z];
                let serialized = host
                    .block_state_string(state)
                    .or_else(|| state.block().id(host).map(|id| id.to_string()))
                    .unwrap_or_else(|| "unknown".to_owned());
                let (block_id, properties) = parse_block_state_string(&serialized);
                target_block = Some(TargetBlockInfo {
                    pos: coords,
                    block_id,
                    properties,
                });
                if let Some(lvl) = level
                    && let Some(fluid) = lvl.fluid_state(host, coords)
                    && !fluid.is_empty()
                {
                    target_fluid = Some(TargetFluidInfo {
                        pos: coords,
                        fluid_id: fluid
                            .fluid
                            .id(host)
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "unknown".to_owned()),
                        source: fluid.is_source(),
                        falling: fluid.falling,
                        amount: fluid.amount,
                    });
                }
            }
            Some(CrosshairTarget::Entity { entity, .. }) => {
                let entity_type = entity
                    .kind(host)
                    .and_then(|k| k.id(host))
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "unknown".to_owned());
                let name = entity.name(host).unwrap_or_else(|| entity_type.clone());
                target_entity = Some(TargetEntityInfo { name, entity_type });
            }
            None | Some(_) => {}
        }

        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        Self {
            game_version: host.game_version().to_owned(),
            sunrise_version: host.sunrise_version().to_owned(),
            gui_size,
            gui_scale: host.gui_scale().unwrap_or(1),
            wall_time_hms: format_utc_hms(SystemTime::now()),
            cpu_cores,
            fps: frame_stats.map(|s| s.fps).unwrap_or(0.0),
            frame_time_ms: frame_stats
                .and_then(|s| s.frame_time_ns)
                .map(|ns| ns as f64 / 1_000_000.0),
            rendered_frames: frame_stats.map(|s| s.rendered_frames).unwrap_or(0),
            max_fps: gfx.max_fps,
            vsync: gfx.vsync,
            render_distance: gfx.render_distance,
            simulation_distance: gfx.simulation_distance,
            smooth_lighting: gfx.smooth_lighting,
            particles: gfx.particles,
            biome_blend: gfx.biome_blend,
            entity_distance: gfx.entity_distance,
            fov: gfx.fov,
            shader_pack_active: host.shader_pack_active(),
            master_volume: audio.master_volume,
            ambient_mood,
            integrated_server: server.as_ref().is_some_and(|s| s.integrated_local),
            server_name: server.as_ref().and_then(|s| s.name.map(str::to_owned)),
            server_address: server.as_ref().and_then(|s| s.address.map(str::to_owned)),
            latency_ms: session.client_latency(),
            online_players,
            language: session.client_language().map(|s| s.to_string()),
            position,
            velocity,
            yaw,
            pitch,
            on_ground,
            camera_type: host.camera_type(),
            camera_entity_name,
            vehicle_name,
            dimension,
            chunk_loaded,
            loaded_chunks,
            forced_chunks,
            sky_light,
            block_light,
            highest_world_surface,
            highest_motion_blocking,
            biome,
            difficulty_name,
            local_difficulty,
            day_time,
            raining,
            thundering,
            target_block,
            target_fluid,
            target_entity,
            native: telemetry::snapshot(),
        }
    }
}

/// Build the complete left and right line lists from the config and snapshot.
pub fn build_columns(
    config: &BetterF3Config,
    snap: &HudSnapshot,
) -> (Vec<StyledLine>, Vec<StyledLine>) {
    let left = build_column(&config.modules_left, snap, config.general.space_modules);
    let right = build_column(&config.modules_right, snap, config.general.space_modules);
    (left, right)
}

fn build_column(
    modules: &[ModuleConfig],
    snap: &HudSnapshot,
    space_modules: bool,
) -> Vec<StyledLine> {
    let mut out = Vec::new();
    let mut prev_emitted = false;
    for module in modules {
        if !module.enabled {
            continue;
        }
        let lines = build_module_lines(module, snap);
        if lines.is_empty() {
            continue;
        }
        if space_modules && prev_emitted && module.kind != ModuleKind::Empty {
            out.push(StyledLine::blank());
        }
        prev_emitted = module.kind != ModuleKind::Empty;
        out.extend(lines);
    }
    out
}

/// Format all enabled lines for a single BetterF3 module.
pub fn build_module_lines(module: &ModuleConfig, snap: &HudSnapshot) -> Vec<StyledLine> {
    let reduced = snap.native.reduced_debug_info;
    let mut lines = Vec::new();
    match module.kind {
        ModuleKind::Empty => {
            lines.push(StyledLine::blank());
        }
        ModuleKind::Minecraft => {
            if module.line_enabled("minecraft") {
                lines.push(StyledLine {
                    segments: vec![
                        StyledSegment::new(
                            format!("Minecraft {} ", snap.game_version),
                            module.name_color,
                        ),
                        StyledSegment::new(
                            format!("(Sunrise {})", snap.sunrise_version),
                            module.value_color,
                        ),
                    ],
                });
            }
        }
        ModuleKind::Fps => {
            if module.line_enabled("fps") {
                let fps_int = snap.fps.round().max(0.0) as u32;
                let high = module.color_high.unwrap_or(colors::GREEN);
                let med = module.color_med.unwrap_or(colors::YELLOW);
                let low = module.color_low.unwrap_or(colors::RED);
                let fps_rgb = colors::fps_color(snap.fps, high, med, low);

                let mut segs = vec![StyledSegment::new(format!("{fps_int} fps"), fps_rgb)];
                if let Some(ms) = snap.frame_time_ms {
                    segs.push(StyledSegment::new(format!(" ({ms:.1} ms)"), colors::GRAY));
                }
                let limit = if snap.max_fps >= 260 {
                    "Unlimited".to_owned()
                } else {
                    format!("{} fps", snap.max_fps)
                };
                segs.push(StyledSegment::new(format!(" | {limit}"), module.name_color));
                if snap.vsync {
                    segs.push(StyledSegment::new(" vsync", colors::AQUA));
                }
                lines.push(StyledLine { segments: segs });
            }
        }
        ModuleKind::Graphics => {
            if module.line_enabled("graphics")
                && let Some(preset) = &snap.native.graphics_preset
                && !preset.is_empty()
            {
                lines.push(StyledLine::kv(
                    "Graphics",
                    module.name_color,
                    title_case_setting(preset),
                    module.value_color,
                ));
            }
            if module.line_enabled("clouds")
                && let Some(clouds) = &snap.native.clouds_setting
                && !clouds.is_empty()
            {
                lines.push(StyledLine::kv(
                    "Clouds",
                    module.name_color,
                    title_case_setting(clouds),
                    module.value_color,
                ));
            }
            if module.line_enabled("shader") {
                if let Some(pack) = &snap.native.shader_pack {
                    lines.push(StyledLine::kv(
                        "Shader",
                        module.name_color,
                        pack.clone(),
                        module.value_color,
                    ));
                } else if snap.shader_pack_active {
                    lines.push(StyledLine::kv(
                        "Shader",
                        module.name_color,
                        "Active",
                        module.value_color,
                    ));
                }
            }
            if module.line_enabled("render_distance") {
                lines.push(StyledLine::kv(
                    "Render Distance",
                    module.name_color,
                    format!("{} chunks", snap.render_distance),
                    module.value_color,
                ));
            }
            if module.line_enabled("simulation_distance") {
                lines.push(StyledLine::kv(
                    "Simulation Distance",
                    module.name_color,
                    format!("{} chunks", snap.simulation_distance),
                    module.value_color,
                ));
            }
            if module.line_enabled("smooth_lighting") {
                let txt = if snap.smooth_lighting { "On" } else { "Off" };
                lines.push(StyledLine::kv(
                    "Smooth Lighting",
                    module.name_color,
                    txt,
                    module.value_color,
                ));
            }
            if module.line_enabled("particles") {
                let p = match snap.particles {
                    0 => "All",
                    1 => "Decreased",
                    _ => "Minimal",
                };
                lines.push(StyledLine::kv(
                    "Particles",
                    module.name_color,
                    p,
                    module.value_color,
                ));
            }
            if module.line_enabled("biome_blend_radius") {
                let size = snap.biome_blend * 2 + 1;
                lines.push(StyledLine::kv(
                    "Biome Blend",
                    module.name_color,
                    format!("{size}x{size}"),
                    module.value_color,
                ));
            }
            if module.line_enabled("fov") {
                lines.push(StyledLine::kv(
                    "FOV",
                    module.name_color,
                    format!("{:.0}", snap.fov),
                    module.value_color,
                ));
            }
            if module.line_enabled("entity_distance") {
                lines.push(StyledLine::kv(
                    "Entity Distance",
                    module.name_color,
                    format!("{:.0}%", snap.entity_distance * 100.0),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Server => {
            if module.line_enabled("server") {
                let label = if snap.integrated_server {
                    match &snap.server_name {
                        Some(name) => format!("Integrated ({name})"),
                        None => "Integrated Server".to_owned(),
                    }
                } else {
                    match (&snap.server_address, &snap.native.remote_brand) {
                        (Some(addr), Some(brand)) => format!("{addr} ({brand})"),
                        (Some(addr), None) => addr.clone(),
                        (None, Some(brand)) => brand.clone(),
                        (None, None) => snap
                            .server_name
                            .clone()
                            .unwrap_or_else(|| "Multiplayer".to_owned()),
                    }
                };
                lines.push(StyledLine::kv(
                    "Server",
                    module.name_color,
                    label,
                    module.value_color,
                ));
            }
            if module.line_enabled("server_tick")
                && let Some(mspt) = snap
                    .native
                    .integrated_tick_ms
                    .or(snap.native.smoothed_tick_ms)
            {
                lines.push(StyledLine::kv(
                    "Server Tick",
                    module.name_color,
                    format!("{mspt:.1} ms"),
                    module.value_color,
                ));
            }
            if module.line_enabled("packets_sent")
                && let Some(tx) = snap.native.packets_sent
            {
                lines.push(StyledLine::kv(
                    "Packets Sent",
                    module.name_color,
                    format!("{tx:.0}/s"),
                    module.value_color,
                ));
            }
            if module.line_enabled("packets_received")
                && let Some(rx) = snap.native.packets_received
            {
                lines.push(StyledLine::kv(
                    "Packets Received",
                    module.name_color,
                    format!("{rx:.0}/s"),
                    module.value_color,
                ));
            }
            if module.line_enabled("ping")
                && let Some(ms) = snap.latency_ms
            {
                lines.push(StyledLine::kv(
                    "Ping",
                    module.name_color,
                    format!("{ms} ms"),
                    colors::ping_color(ms),
                ));
            }
            if module.line_enabled("players")
                && let Some(count) = snap.online_players
            {
                lines.push(StyledLine::kv(
                    "Players",
                    module.name_color,
                    count.to_string(),
                    module.value_color,
                ));
            }
            if module.line_enabled("language")
                && let Some(lang) = &snap.language
            {
                lines.push(StyledLine::kv(
                    "Language",
                    module.name_color,
                    lang.clone(),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Coords => {
            if reduced {
                return lines;
            }
            let cx_col = module.color_x.unwrap_or(colors::RED);
            let cy_col = module.color_y.unwrap_or(colors::GREEN);
            let cz_col = module.color_z.unwrap_or(colors::AQUA);

            let [x, y, z] = snap.position;
            let bx = x.floor() as i32;
            let by = y.floor() as i32;
            let bz = z.floor() as i32;
            let chunk_x = bx >> 4;
            let chunk_y = by >> 4;
            let chunk_z = bz >> 4;
            let rel_x = bx & 15;
            let rel_y = by & 15;
            let rel_z = bz & 15;

            if module.line_enabled("player_coords") {
                lines.push(StyledLine::labeled(
                    "XYZ",
                    module.name_color,
                    vec![
                        StyledSegment::new(format!("{x:.3}"), cx_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(format!("{y:.3}"), cy_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(format!("{z:.3}"), cz_col),
                    ],
                ));
            }
            if module.line_enabled("block_coords") {
                lines.push(StyledLine::labeled(
                    "Block",
                    module.name_color,
                    vec![
                        StyledSegment::new(bx.to_string(), cx_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(by.to_string(), cy_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(bz.to_string(), cz_col),
                    ],
                ));
            }
            if module.line_enabled("chunk_relative_coords") {
                lines.push(StyledLine::labeled(
                    "Chunk Relative",
                    module.name_color,
                    vec![
                        StyledSegment::new(rel_x.to_string(), cx_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(rel_y.to_string(), cy_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(rel_z.to_string(), cz_col),
                    ],
                ));
            }
            if module.line_enabled("chunk_coords") {
                lines.push(StyledLine::labeled(
                    "Chunk",
                    module.name_color,
                    vec![
                        StyledSegment::new(chunk_x.to_string(), cx_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(chunk_y.to_string(), cy_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(chunk_z.to_string(), cz_col),
                    ],
                ));
            }
            let [vx, vy, vz] = [
                snap.velocity[0] * 20.0,
                snap.velocity[1] * 20.0,
                snap.velocity[2] * 20.0,
            ];
            if module.line_enabled("velocity") {
                lines.push(StyledLine::labeled(
                    "Velocity",
                    module.name_color,
                    vec![
                        StyledSegment::new(format!("{vx:.2}"), cx_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(format!("{vy:.2}"), cy_col),
                        StyledSegment::new("  ", colors::WHITE),
                        StyledSegment::new(format!("{vz:.2}"), cz_col),
                        StyledSegment::new(" m/s", colors::GRAY),
                    ],
                ));
            }
            if module.line_enabled("absolute_velocity") {
                let abs_v = (vx * vx + vy * vy + vz * vz).sqrt();
                lines.push(StyledLine::kv(
                    "Absolute Velocity",
                    module.name_color,
                    format!("{abs_v:.2} m/s"),
                    module.name_color,
                ));
            }
            if module.line_enabled("horizontal_velocity") {
                let horiz_v = (vx * vx + vz * vz).sqrt();
                lines.push(StyledLine::kv(
                    "Horizontal Velocity",
                    module.name_color,
                    format!("{horiz_v:.2} m/s"),
                    module.name_color,
                ));
            }
        }
        ModuleKind::Chunks => {
            if reduced {
                return lines;
            }
            let bx = snap.position[0].floor() as i32;
            let bz = snap.position[2].floor() as i32;
            let chunk_x = bx >> 4;
            let chunk_z = bz >> 4;
            let region_x = chunk_x >> 5;
            let region_z = chunk_z >> 5;

            if module.line_enabled("chunk_sections")
                && let Some(drawn) = snap.native.drawn_sections
            {
                let value = match snap.native.total_sections {
                    Some(total) if total >= drawn && total > 0 => format!("{drawn} / {total}"),
                    _ => drawn.to_string(),
                };
                lines.push(StyledLine::kv(
                    "Chunk Sections",
                    module.name_color,
                    value,
                    module.total_color.unwrap_or(colors::GOLD),
                ));
            }
            if module.line_enabled("chunk_culling")
                && let Some(cull) = snap.native.chunk_culling
            {
                let (txt, rgb) = if cull {
                    ("Enabled", module.enabled_color.unwrap_or(colors::GREEN))
                } else {
                    ("Disabled", module.disabled_color.unwrap_or(colors::RED))
                };
                lines.push(StyledLine::kv("Chunk Culling", module.name_color, txt, rgb));
            }
            if module.line_enabled("pending_chunks")
                && let Some(pending) = snap.native.pending_chunks
            {
                lines.push(StyledLine::kv(
                    "Pending Chunks",
                    module.name_color,
                    pending.to_string(),
                    module.value_color,
                ));
            }
            if module.line_enabled("pending_uploads")
                && let Some(uploads) = snap.native.pending_uploads
            {
                lines.push(StyledLine::kv(
                    "Pending Uploads",
                    module.name_color,
                    uploads.to_string(),
                    module.value_color,
                ));
            }
            if module.line_enabled("client_chunk_cache")
                && let Some(meshed) = snap.native.meshed_columns
            {
                lines.push(StyledLine::kv(
                    "Client Chunk Cache",
                    module.name_color,
                    meshed.to_string(),
                    module.total_color.unwrap_or(colors::GOLD),
                ));
            }
            if module.line_enabled("chunk_loaded") {
                let (txt, rgb) = if snap.chunk_loaded {
                    ("Loaded", module.enabled_color.unwrap_or(colors::GREEN))
                } else {
                    ("Unloaded", module.disabled_color.unwrap_or(colors::RED))
                };
                lines.push(StyledLine::kv("Chunk Status", module.name_color, txt, rgb));
            }
            if module.line_enabled("loaded_chunks")
                && let Some(count) = snap.loaded_chunks
            {
                lines.push(StyledLine::kv(
                    "Loaded Chunks",
                    module.name_color,
                    count.to_string(),
                    module.total_color.unwrap_or(colors::GOLD),
                ));
            }
            if module.line_enabled("forceloaded_chunks")
                && let Some(count) = snap.forced_chunks
            {
                lines.push(StyledLine::kv(
                    "Forceloaded Chunks",
                    module.name_color,
                    count.to_string(),
                    module.value_color,
                ));
            }
            if module.line_enabled("chunk_file") {
                lines.push(StyledLine::kv(
                    "Region File",
                    module.name_color,
                    format!("r.{region_x}.{region_z}.mca"),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Location => {
            if module.line_enabled("dimension") {
                lines.push(StyledLine::kv(
                    "Dimension",
                    module.name_color,
                    snap.dimension.clone(),
                    module.value_color,
                ));
            }
            let wrapped_yaw = wrap_degrees(snap.yaw);
            let clamped_pitch = snap.pitch.clamp(-90.0, 90.0);
            if module.line_enabled("facing") {
                let (dir, axis) = facing_from_yaw(wrapped_yaw);
                lines.push(StyledLine::kv(
                    "Facing",
                    module.name_color,
                    format!("{dir} ({axis})"),
                    module.value_color,
                ));
            }
            if module.line_enabled("rotation") {
                lines.push(StyledLine::kv(
                    "Rotation",
                    module.name_color,
                    format!("{wrapped_yaw:.1} / {clamped_pitch:.1}"),
                    module.value_color,
                ));
            }
            if !reduced
                && module.line_enabled("light")
                && let (Some(sky), Some(block)) = (snap.sky_light, snap.block_light)
            {
                let total = sky.max(block);
                lines.push(StyledLine::kv(
                    "Light",
                    module.name_color,
                    format!("{total} ({sky} sky, {block} block)"),
                    module.value_color,
                ));
            }
            if !reduced
                && module.line_enabled("highest_block")
                && (snap.highest_world_surface.is_some() || snap.highest_motion_blocking.is_some())
            {
                let ws = snap
                    .highest_world_surface
                    .map(|y| y.to_string())
                    .unwrap_or_else(|| "?".to_owned());
                let mb = snap
                    .highest_motion_blocking
                    .map(|y| y.to_string())
                    .unwrap_or_else(|| "?".to_owned());
                lines.push(StyledLine::kv(
                    "Highest Block",
                    module.name_color,
                    format!("Surface: {ws} | Motion: {mb}"),
                    module.value_color,
                ));
            }
            if !reduced
                && module.line_enabled("biome")
                && let Some(biome) = &snap.biome
            {
                lines.push(StyledLine::kv(
                    "Biome",
                    module.name_color,
                    biome.clone(),
                    module.value_color,
                ));
            }
            if !reduced
                && module.line_enabled("local_difficulty")
                && (snap.local_difficulty.is_some() || snap.difficulty_name.is_some())
            {
                let diff_str = match (&snap.difficulty_name, snap.local_difficulty) {
                    (Some(name), Some(eff)) => format!("{eff:.2} ({name})"),
                    (None, Some(eff)) => format!("{eff:.2}"),
                    (Some(name), None) => name.clone(),
                    (None, None) => unreachable!(),
                };
                lines.push(StyledLine::kv(
                    "Local Difficulty",
                    module.name_color,
                    diff_str,
                    module.value_color,
                ));
            }
            if let Some(day_time) = snap.day_time {
                let day_ticks = day_time.rem_euclid(24_000);
                let days = day_time.div_euclid(24_000);
                if module.line_enabled("day_ticks") {
                    lines.push(StyledLine::kv(
                        "Day Ticks",
                        module.name_color,
                        day_ticks.to_string(),
                        module.value_color,
                    ));
                }
                if module.line_enabled("days_played") {
                    lines.push(StyledLine::kv(
                        "Days Played",
                        module.name_color,
                        days.to_string(),
                        module.value_color,
                    ));
                }
            }
            if module.line_enabled("weather") {
                let weather = if snap.thundering {
                    "Thunder"
                } else if snap.raining {
                    "Rain"
                } else {
                    "Clear"
                };
                lines.push(StyledLine::kv(
                    "Weather",
                    module.name_color,
                    weather,
                    module.value_color,
                ));
            }
        }
        ModuleKind::Entity => {
            if module.line_enabled("particles")
                && let Some(particles) = snap.native.active_particles
            {
                lines.push(StyledLine::kv(
                    "Particles",
                    module.name_color,
                    particles.to_string(),
                    module.value_color,
                ));
            }
            if module.line_enabled("entities")
                && let Some(rendered) = snap.native.rendered_entities
            {
                lines.push(StyledLine::kv(
                    "Entities",
                    module.name_color,
                    rendered.to_string(),
                    module.total_color.unwrap_or(colors::GOLD),
                ));
            }
            if module.line_enabled("camera") {
                let cam = match snap.camera_type {
                    CameraType::FirstPerson => "First Person",
                    CameraType::ThirdPersonBack => "Third Person Back",
                    CameraType::ThirdPersonFront => "Third Person Front",
                };
                lines.push(StyledLine::kv(
                    "Camera",
                    module.name_color,
                    cam,
                    module.value_color,
                ));
            }
            if module.line_enabled("camera_entity")
                && let Some(name) = &snap.camera_entity_name
            {
                lines.push(StyledLine::kv(
                    "Camera Entity",
                    module.name_color,
                    name.clone(),
                    module.total_color.unwrap_or(colors::GOLD),
                ));
            }
            if module.line_enabled("on_ground")
                && let Some(on_ground) = snap.on_ground
            {
                let (txt, rgb) = if on_ground {
                    ("true", colors::GREEN)
                } else {
                    ("false", colors::RED)
                };
                lines.push(StyledLine::kv("On Ground", module.name_color, txt, rgb));
            }
            if module.line_enabled("vehicle")
                && let Some(vehicle) = &snap.vehicle_name
            {
                lines.push(StyledLine::kv(
                    "Vehicle",
                    module.name_color,
                    vehicle.clone(),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Sound => {
            if module.line_enabled("sounds")
                && let (Some(used), Some(limit)) =
                    (snap.native.sounds_used, snap.native.sounds_limit)
            {
                lines.push(StyledLine::kv(
                    "Sounds",
                    module.name_color,
                    format!("{used} / {limit}"),
                    module.value_color,
                ));
            }
            if module.line_enabled("ambient_sounds")
                && let (Some(used), Some(limit)) = (
                    snap.native.ambient_sounds_used,
                    snap.native.ambient_sounds_limit,
                )
            {
                lines.push(StyledLine::kv(
                    "Ambient Sounds",
                    module.name_color,
                    format!("{used} / {limit}"),
                    module.value_color,
                ));
            }
            if module.line_enabled("mood")
                && let Some(mood) = snap.ambient_mood
            {
                lines.push(StyledLine::kv(
                    "Mood",
                    module.name_color,
                    format!("{:.0}%", (mood * 100.0).clamp(0.0, 100.0)),
                    module.value_color,
                ));
            }
            if module.line_enabled("master_volume") {
                lines.push(StyledLine::kv(
                    "Master Volume",
                    module.name_color,
                    format!("{:.0}%", snap.master_volume * 100.0),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Help => {
            if module.line_enabled("fps_tps_new") && snap.native.available {
                let (txt, rgb) = if snap.native.fps_chart_open {
                    ("Shown", module.enabled_color.unwrap_or(colors::GREEN))
                } else {
                    ("Hidden", module.disabled_color.unwrap_or(colors::RED))
                };
                lines.push(StyledLine::kv(
                    "FPS / TPS (F3+2)",
                    module.name_color,
                    txt,
                    rgb,
                ));
            }
            if module.line_enabled("ping") && snap.native.available {
                let (txt, rgb) = if snap.native.network_chart_open {
                    ("Shown", module.enabled_color.unwrap_or(colors::GREEN))
                } else {
                    ("Hidden", module.disabled_color.unwrap_or(colors::RED))
                };
                lines.push(StyledLine::kv(
                    "Ping / Bandwidth (F3+3)",
                    module.name_color,
                    txt,
                    rgb,
                ));
            }
            if module.line_enabled("help") {
                lines.push(StyledLine::kv(
                    "BetterF3",
                    module.name_color,
                    "F3 = Toggle | Options > Mods = Settings",
                    module.value_color,
                ));
            }
        }
        ModuleKind::System => {
            if module.line_enabled("time") {
                lines.push(StyledLine::kv(
                    "Time",
                    module.name_color,
                    snap.wall_time_hms.clone(),
                    module.value_color,
                ));
            }
            if module.line_enabled("runtime") {
                lines.push(StyledLine::kv(
                    "Runtime",
                    module.name_color,
                    format!("Rust ({}/{})", std::env::consts::OS, std::env::consts::ARCH),
                    module.value_color,
                ));
            }
            if module.line_enabled("memory_usage")
                && let (Some(used), Some(max)) = (
                    snap.native.memory_used_bytes,
                    snap.native.memory_max_bytes,
                )
                && max > 0
            {
                let pct = (used as f64 / max as f64) * 100.0;
                let used_mb = bytes_to_mib(used);
                let max_mb = bytes_to_mib(max);
                let high = module.color_high.unwrap_or(colors::RED);
                let med = module.color_med.unwrap_or(colors::YELLOW);
                let low = module.color_low.unwrap_or(colors::GREEN);
                let rgb = colors::memory_color(pct, high, med, low);
                lines.push(StyledLine::kv(
                    "Memory Usage",
                    module.name_color,
                    format!("{pct:.0}% {used_mb}/{max_mb} MB"),
                    rgb,
                ));
            }
            if module.line_enabled("allocated_memory")
                && let (Some(alloc), Some(max)) = (
                    snap.native.memory_allocated_bytes,
                    snap.native.memory_max_bytes,
                )
                && max > 0
            {
                let pct = (alloc as f64 / max as f64) * 100.0;
                let alloc_mb = bytes_to_mib(alloc);
                lines.push(StyledLine::kv(
                    "Allocated Memory",
                    module.name_color,
                    format!("{pct:.0}% {alloc_mb} MB"),
                    module.value_color,
                ));
            }
            if module.line_enabled("allocation_rate")
                && let Some(rate) = snap.native.allocation_rate_bytes_per_sec
            {
                let rate_mb = bytes_to_mib(rate.max(0) as u64);
                lines.push(StyledLine::kv(
                    "Allocation Rate",
                    module.name_color,
                    format!("{rate_mb} MB/s"),
                    module.value_color,
                ));
            }
            if module.line_enabled("cpu") {
                let cpu_label = snap
                    .native
                    .cpu_name
                    .clone()
                    .unwrap_or_else(|| format!("{} logical cores", snap.cpu_cores));
                lines.push(StyledLine::kv(
                    "CPU",
                    module.name_color,
                    cpu_label,
                    module.value_color,
                ));
            }
            if module.line_enabled("display") {
                let w = snap.gui_size[0].round() as i32;
                let h = snap.gui_size[1].round() as i32;
                lines.push(StyledLine::kv(
                    "Display",
                    module.name_color,
                    format!("{w}x{h} (scale {}x)", snap.gui_scale),
                    module.value_color,
                ));
            }
            if module.line_enabled("gpu")
                && let Some(gpu) = &snap.native.gpu_name
                && !gpu.is_empty()
            {
                lines.push(StyledLine::kv(
                    "GPU",
                    module.name_color,
                    gpu.clone(),
                    module.value_color,
                ));
            }
            if module.line_enabled("gpu_utilization")
                && let Some(util) = snap.native.gpu_utilization
            {
                lines.push(StyledLine::kv(
                    "GPU Utilization",
                    module.name_color,
                    format!("{util:.0}%"),
                    module.value_color,
                ));
            }
            if module.line_enabled("graphics_api")
                && let Some(api) = &snap.native.gpu_backend
                && !api.is_empty()
            {
                lines.push(StyledLine::kv(
                    "Graphics API",
                    module.name_color,
                    api.clone(),
                    module.value_color,
                ));
            }
            if module.line_enabled("gpu_driver")
                && let Some(driver) = &snap.native.gpu_driver
                && !driver.is_empty()
            {
                lines.push(StyledLine::kv(
                    "GPU Driver",
                    module.name_color,
                    driver.clone(),
                    module.value_color,
                ));
            }
            if module.line_enabled("frames") {
                lines.push(StyledLine::kv(
                    "Frames Rendered",
                    module.name_color,
                    snap.rendered_frames.to_string(),
                    module.value_color,
                ));
            }
        }
        ModuleKind::Target => {
            if reduced {
                return lines;
            }
            if let Some(block) = &snap.target_block {
                if module.line_enabled("targeted_block") {
                    lines.push(StyledLine::kv(
                        "Targeted Block",
                        module.name_color,
                        format!("{}, {}, {}", block.pos[0], block.pos[1], block.pos[2]),
                        module.value_color,
                    ));
                }
                if module.line_enabled("id_block") {
                    lines.push(StyledLine::kv(
                        "Block ID",
                        module.name_color,
                        block.block_id.clone(),
                        module.value_color,
                    ));
                }
                if module.line_enabled("block_states") {
                    for (k, v) in &block.properties {
                        let val_rgb = match v.as_str() {
                            "true" => colors::GREEN,
                            "false" => colors::RED,
                            _ => module.value_color,
                        };
                        lines.push(StyledLine::kv(k, module.name_color, v.clone(), val_rgb));
                    }
                }
            }
            if let Some(fluid) = &snap.target_fluid {
                if !lines.is_empty() {
                    lines.push(StyledLine::blank());
                }
                if module.line_enabled("targeted_fluid") {
                    lines.push(StyledLine::kv(
                        "Targeted Fluid",
                        module.name_color,
                        format!("{}, {}, {}", fluid.pos[0], fluid.pos[1], fluid.pos[2]),
                        module.value_color,
                    ));
                }
                if module.line_enabled("id_fluid") {
                    lines.push(StyledLine::kv(
                        "Fluid ID",
                        module.name_color,
                        fluid.fluid_id.clone(),
                        module.value_color,
                    ));
                }
                if module.line_enabled("fluid_states") {
                    let src_rgb = if fluid.source {
                        colors::GREEN
                    } else {
                        colors::RED
                    };
                    lines.push(StyledLine::kv(
                        "source",
                        module.name_color,
                        fluid.source.to_string(),
                        src_rgb,
                    ));
                    let fall_rgb = if fluid.falling {
                        colors::GREEN
                    } else {
                        colors::RED
                    };
                    lines.push(StyledLine::kv(
                        "falling",
                        module.name_color,
                        fluid.falling.to_string(),
                        fall_rgb,
                    ));
                    lines.push(StyledLine::kv(
                        "amount",
                        module.name_color,
                        fluid.amount.to_string(),
                        module.value_color,
                    ));
                }
            }
            if let Some(entity) = &snap.target_entity {
                if !lines.is_empty() {
                    lines.push(StyledLine::blank());
                }
                if module.line_enabled("targeted_entity") {
                    lines.push(StyledLine::kv(
                        "Targeted Entity",
                        module.name_color,
                        format!("{} ({})", entity.name, entity.entity_type),
                        module.value_color,
                    ));
                }
            }
        }
    }
    lines
}

fn bytes_to_mib(bytes: u64) -> u64 {
    bytes / (1024 * 1024)
}

fn title_case_setting(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Parse a serialized block state string like `"minecraft:oak_stairs[facing=east,half=bottom]"`
/// into `("minecraft:oak_stairs", vec![("facing", "east"), ("half", "bottom")])`.
pub fn parse_block_state_string(serialized: &str) -> (String, Vec<(String, String)>) {
    let Some(open) = serialized.find('[') else {
        return (serialized.to_owned(), Vec::new());
    };
    let id = serialized[..open].to_owned();
    let inner = serialized[open + 1..].trim_end_matches(']');
    let props = inner
        .split(',')
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            let (k, v) = entry.split_once('=')?;
            Some((k.trim().to_owned(), v.trim().to_owned()))
        })
        .collect();
    (id, props)
}

/// Wrap an angle in degrees into `[-180.0, 180.0)` matching Minecraft's `Mth.wrapDegrees`.
pub fn wrap_degrees(deg: f32) -> f32 {
    let mut wrapped = deg % 360.0;
    if wrapped >= 180.0 {
        wrapped -= 360.0;
    }
    if wrapped < -180.0 {
        wrapped += 360.0;
    }
    wrapped
}

/// Map Minecraft yaw degrees to cardinal facing name and axis description.
pub fn facing_from_yaw(yaw: f32) -> (&'static str, &'static str) {
    let w = wrap_degrees(yaw);
    if (-45.0..45.0).contains(&w) {
        ("South", "Towards positive Z")
    } else if (45.0..135.0).contains(&w) {
        ("West", "Towards negative X")
    } else if (-135.0..-45.0).contains(&w) {
        ("East", "Towards positive X")
    } else {
        ("North", "Towards negative Z")
    }
}

/// Format a `SystemTime` as `HH:MM:SS UTC` without external date crates.
pub fn format_utc_hms(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let secs_of_day = secs % 86_400;
    let h = secs_of_day / 3600;
    let m = (secs_of_day % 3600) / 60;
    let s = secs_of_day % 60;
    format!("{h:02}:{m:02}:{s:02} UTC")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_snapshot() -> HudSnapshot {
        HudSnapshot {
            game_version: "26.3".to_owned(),
            sunrise_version: "0.3.0".to_owned(),
            gui_size: [640.0, 360.0],
            gui_scale: 2,
            wall_time_hms: "12:34:56 UTC".to_owned(),
            cpu_cores: 8,
            fps: 144.0,
            frame_time_ms: Some(6.9),
            rendered_frames: 1024,
            max_fps: 260,
            vsync: false,
            render_distance: 16,
            simulation_distance: 12,
            smooth_lighting: true,
            particles: 0,
            biome_blend: 2,
            entity_distance: 1.0,
            fov: 90.0,
            shader_pack_active: false,
            master_volume: 0.75,
            ambient_mood: Some(0.42),
            integrated_server: true,
            server_name: Some("Survival".to_owned()),
            server_address: None,
            latency_ms: Some(12),
            online_players: Some(1),
            language: Some("en_us".to_owned()),
            position: [-17.5, 64.0, 33.25],
            velocity: [0.2, 0.0, -0.1],
            yaw: 179.0,
            pitch: -12.5,
            on_ground: Some(true),
            camera_type: CameraType::FirstPerson,
            camera_entity_name: Some("Alex".to_owned()),
            vehicle_name: None,
            dimension: "minecraft:overworld".to_owned(),
            chunk_loaded: true,
            loaded_chunks: Some(441),
            forced_chunks: Some(2),
            sky_light: Some(15),
            block_light: Some(7),
            highest_world_surface: Some(72),
            highest_motion_blocking: Some(64),
            biome: Some("minecraft:plains".to_owned()),
            difficulty_name: Some("normal".to_owned()),
            local_difficulty: Some(2.25),
            day_time: Some(50_000),
            raining: false,
            thundering: false,
            target_block: Some(TargetBlockInfo {
                pos: [-16, 64, 32],
                block_id: "minecraft:oak_stairs".to_owned(),
                properties: vec![
                    ("facing".to_owned(), "east".to_owned()),
                    ("waterlogged".to_owned(), "false".to_owned()),
                ],
            }),
            target_fluid: None,
            target_entity: None,
            native: NativeTelemetry {
                available: true,
                cpu_name: Some("16x AMD Ryzen 7 7800X3D".to_owned()),
                gpu_name: Some("NVIDIA GeForce RTX 4080".to_owned()),
                gpu_backend: Some("Vulkan".to_owned()),
                gpu_driver: Some("NVIDIA (555.99)".to_owned()),
                gpu_utilization: Some(37.0),
                memory_used_bytes: Some(2048 * 1024 * 1024),
                memory_allocated_bytes: Some(3072 * 1024 * 1024),
                memory_max_bytes: Some(8192 * 1024 * 1024),
                allocation_rate_bytes_per_sec: Some(64 * 1024 * 1024),
                drawn_sections: Some(128),
                total_sections: Some(512),
                chunk_culling: Some(true),
                pending_chunks: Some(3),
                pending_uploads: Some(1),
                meshed_columns: Some(289),
                rendered_entities: Some(42),
                active_particles: Some(17),
                sounds_used: Some(4),
                sounds_limit: Some(247),
                ambient_sounds_used: Some(1),
                ambient_sounds_limit: Some(8),
                packets_sent: Some(20.0),
                packets_received: Some(45.0),
                integrated_tick_ms: Some(4.2),
                graphics_preset: Some("fancy".to_owned()),
                clouds_setting: Some("fancy".to_owned()),
                fps_chart_open: true,
                network_chart_open: false,
                ..NativeTelemetry::default()
            },
        }
    }

    #[test]
    fn parses_block_state_strings() {
        let (id, props) =
            parse_block_state_string("minecraft:oak_stairs[facing=east,half=bottom,waterlogged=false]");
        assert_eq!(id, "minecraft:oak_stairs");
        assert_eq!(
            props,
            vec![
                ("facing".to_owned(), "east".to_owned()),
                ("half".to_owned(), "bottom".to_owned()),
                ("waterlogged".to_owned(), "false".to_owned()),
            ]
        );
        let (plain_id, plain_props) = parse_block_state_string("minecraft:stone");
        assert_eq!(plain_id, "minecraft:stone");
        assert!(plain_props.is_empty());
    }

    #[test]
    fn maps_yaw_to_cardinal_directions() {
        assert_eq!(facing_from_yaw(0.0).0, "South");
        assert_eq!(facing_from_yaw(90.0).0, "West");
        assert_eq!(facing_from_yaw(180.0).0, "North");
        assert_eq!(facing_from_yaw(-180.0).0, "North");
        assert_eq!(facing_from_yaw(-90.0).0, "East");
    }

    #[test]
    fn formats_coords_chunks_and_target_modules() {
        let snap = sample_snapshot();
        let coords = build_module_lines(&ModuleConfig::for_kind(ModuleKind::Coords), &snap);
        assert_eq!(coords[0].to_plain_string(), "XYZ: -17.500  64.000  33.250");
        assert_eq!(coords[1].to_plain_string(), "Block: -18  64  33");
        assert_eq!(coords[2].to_plain_string(), "Chunk Relative: 14  0  1");
        assert_eq!(coords[3].to_plain_string(), "Chunk: -2  4  2");

        let chunks = build_module_lines(&ModuleConfig::for_kind(ModuleKind::Chunks), &snap);
        assert!(chunks.iter().any(|l| l.to_plain_string() == "Chunk Sections: 128 / 512"));
        assert!(chunks.iter().any(|l| l.to_plain_string() == "Chunk Culling: Enabled"));
        assert!(chunks.iter().any(|l| l.to_plain_string() == "Region File: r.-1.0.mca"));

        let target = build_module_lines(&ModuleConfig::for_kind(ModuleKind::Target), &snap);
        assert_eq!(target[0].to_plain_string(), "Targeted Block: -16, 64, 32");
        assert_eq!(target[1].to_plain_string(), "Block ID: minecraft:oak_stairs");
        assert_eq!(target[2].to_plain_string(), "facing: east");
        assert_eq!(target[3].to_plain_string(), "waterlogged: false");
        assert_eq!(target[3].segments[1].rgb, colors::RED);
    }

    #[test]
    fn formats_native_mixin_telemetry_and_respects_reduced_debug_info() {
        let mut snap = sample_snapshot();
        let system = build_module_lines(&ModuleConfig::for_kind(ModuleKind::System), &snap);
        assert!(system.iter().any(|l| l.to_plain_string() == "CPU: 16x AMD Ryzen 7 7800X3D"));
        assert!(system.iter().any(|l| l.to_plain_string() == "GPU: NVIDIA GeForce RTX 4080"));
        assert!(system.iter().any(|l| l.to_plain_string() == "Memory Usage: 25% 2048/8192 MB"));

        let sound = build_module_lines(&ModuleConfig::for_kind(ModuleKind::Sound), &snap);
        assert!(sound.iter().any(|l| l.to_plain_string() == "Sounds: 4 / 247"));
        assert!(sound.iter().any(|l| l.to_plain_string() == "Ambient Sounds: 1 / 8"));
        assert!(sound.iter().any(|l| l.to_plain_string() == "Mood: 42%"));

        snap.native.reduced_debug_info = true;
        assert!(build_module_lines(&ModuleConfig::for_kind(ModuleKind::Coords), &snap).is_empty());
        assert!(build_module_lines(&ModuleConfig::for_kind(ModuleKind::Chunks), &snap).is_empty());
        assert!(build_module_lines(&ModuleConfig::for_kind(ModuleKind::Target), &snap).is_empty());
        let loc = build_module_lines(&ModuleConfig::for_kind(ModuleKind::Location), &snap);
        assert!(!loc.iter().any(|l| l.to_plain_string().starts_with("Biome:")));
        assert!(loc.iter().any(|l| l.to_plain_string().starts_with("Dimension:")));
    }

    #[test]
    fn builds_full_left_and_right_columns_with_spacing() {
        let snap = sample_snapshot();
        let mut cfg = BetterF3Config::default();
        cfg.general.space_modules = true;
        let (left, right) = build_columns(&cfg, &snap);
        assert!(!left.is_empty());
        assert!(!right.is_empty());
        assert!(left.iter().any(|l| l.is_empty()));
    }
}
