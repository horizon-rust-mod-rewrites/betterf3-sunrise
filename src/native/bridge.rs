// Native bridge injected into `sunrise_client_gameplay::game::client_side`.
// Reads internal client telemetry that is not exposed by `sunrise-mod-api` and
// forwards it to `mod_betterf3::telemetry`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::game::ClientGame;
use mod_betterf3::telemetry::{self, NativeTelemetry};
use sunrise_client::debug_overlay::ProcessMemory;

static APPLIED_TPS_CHART: AtomicBool = AtomicBool::new(false);
static APPLIED_PING_CHART: AtomicBool = AtomicBool::new(false);
static CPU_NAME: OnceLock<String> = OnceLock::new();
static MEM_STATE: OnceLock<Mutex<MemTracker>> = OnceLock::new();

#[derive(Default)]
struct MemTracker {
    last: Option<(Instant, ProcessMemory)>,
    rate: i64,
}

fn sample_memory() -> (Option<ProcessMemory>, Option<i64>) {
    let lock = MEM_STATE.get_or_init(|| Mutex::new(MemTracker::default()));
    let Ok(mut state) = lock.lock() else {
        return (None, None);
    };
    let now = Instant::now();
    let should_sample = match state.last {
        Some((prev, _)) => now.duration_since(prev) >= Duration::from_millis(500),
        None => true,
    };
    if should_sample {
        if let Some(mem) = ProcessMemory::read() {
            if let Some((prev_t, prev_mem)) = state.last {
                let dt = now.duration_since(prev_t).as_secs_f64();
                if dt > 0.0 {
                    let delta = mem.used as f64 - prev_mem.used as f64;
                    state.rate = (delta / dt).max(0.0) as i64;
                }
            }
            state.last = Some((now, mem));
        }
    }
    (state.last.map(|(_, m)| m), Some(state.rate))
}

fn cached_cpu_name() -> String {
    CPU_NAME
        .get_or_init(sunrise_level::crash::cpu)
        .clone()
}

pub(crate) fn on_frame_post(game: &mut ClientGame<'_>) {
    // Keep vanilla's F3 text overlay suppressed when BetterF3 is active.
    if telemetry::should_suppress_vanilla_debug() && game.client.debug {
        game.client.debug = false;
    }

    // Apply always_enable_tps / always_enable_ping chart preferences while BetterF3 is open.
    let (hud_open, always_tps, always_ping) = telemetry::hud_chart_prefs();
    if hud_open && always_tps {
        if !game.client.debug_charts.fps {
            game.client.debug_charts.fps = true;
            APPLIED_TPS_CHART.store(true, Ordering::Relaxed);
        }
    } else if APPLIED_TPS_CHART.swap(false, Ordering::Relaxed) {
        game.client.debug_charts.fps = false;
    }

    if hud_open && always_ping {
        if !game.client.debug_charts.network {
            game.client.debug_charts.network = true;
            APPLIED_PING_CHART.store(true, Ordering::Relaxed);
        }
    } else if APPLIED_PING_CHART.swap(false, Ordering::Relaxed) {
        game.client.debug_charts.network = false;
    }

    // Only collect full telemetry when BetterF3 is open to keep per-frame overhead near zero.
    let mut snap = NativeTelemetry {
        available: true,
        reduced_debug_info: game.reduced_debug_info(),
        vanilla_debug_open: game.client.debug,
        fps_chart_open: game.client.debug_charts.fps,
        network_chart_open: game.client.debug_charts.network,
        lightmap_chart_open: game.client.debug_charts.lightmap,
        ..NativeTelemetry::default()
    };

    if hud_open {
        let cpu = cached_cpu_name();
        if !cpu.is_empty() {
            snap.cpu_name = Some(cpu);
        }

        if game.client.gpu_utilization.is_finite() {
            snap.gpu_utilization = Some(game.client.gpu_utilization);
        }
        snap.rendered_entities = Some(game.client.rendered_mobs.get());
        snap.packets_sent = Some(game.client.debug_charts.packet_rates[0]);
        snap.packets_received = Some(game.client.debug_charts.packet_rates[1]);
        if game.client.debug_charts.smoothed_tick_ms > 0.0 {
            snap.smoothed_tick_ms = Some(game.client.debug_charts.smoothed_tick_ms);
        }
        if let Some(server) = &game.client.integrated {
            let ms = server.smoothed_tick_ms();
            if ms.is_finite() && ms > 0.0 {
                snap.integrated_tick_ms = Some(ms);
            }
        }
        if let Some(remote) = &game.client.remote {
            if !remote.brand.is_empty() {
                snap.remote_brand = Some(remote.brand.clone());
            }
        }

        snap.graphics_preset = Some(game.client.settings.graphics_preset.clone());
        snap.clouds_setting = Some(game.client.settings.clouds.clone());
        snap.vsync = Some(game.client.settings.vsync);
        snap.max_fps = Some(game.client.settings.max_fps);
        snap.mipmap_levels = Some(game.client.settings.mipmap_levels);
        snap.entity_shadows = Some(game.client.settings.entity_shadows);

        // Memory meter (process RSS / allocated / max + allocation rate).
        let (mem_opt, rate_opt) = sample_memory();
        if let Some(mem) = mem_opt {
            snap.memory_used_bytes = Some(mem.used);
            snap.memory_allocated_bytes = Some(mem.allocated);
            snap.memory_max_bytes = Some(mem.max);
        }
        snap.allocation_rate_bytes_per_sec = rate_opt;

        // Renderer (GPU adapter info, drawn sections, chunk culling, active shader pack).
        if let Some(renderer) = game.client.renderer.0.as_deref() {
            snap.gpu_name = Some(renderer.info.name.clone());
            snap.gpu_backend = Some(format!("{:?}", renderer.info.backend));
            let driver = if renderer.info.driver_info.is_empty() {
                renderer.info.driver.clone()
            } else if renderer.info.driver.is_empty() {
                renderer.info.driver_info.clone()
            } else {
                format!("{} ({})", renderer.info.driver, renderer.info.driver_info)
            };
            if !driver.is_empty() {
                snap.gpu_driver = Some(driver);
            }
            snap.drawn_sections = Some(renderer.drawn_sections);
            snap.total_sections = Some(renderer.section_draws);
            snap.chunk_culling = Some(renderer.section_cull());
            if renderer.shader_pack_loaded_for().is_some()
                && !game.client.settings.sunrise.shader_pack.is_empty()
            {
                snap.shader_pack = Some(game.client.settings.sunrise.shader_pack.clone());
            }
        }

        // MeshStreamer (pending chunks, uploads, meshed columns).
        let stages = game.client.streaming.stages();
        let pending: usize = stages.iter().map(|(_, count)| *count).sum();
        snap.pending_chunks = Some(pending);
        snap.pending_uploads = Some(game.client.streaming.upload_backlog);
        snap.meshed_columns = Some(game.client.streaming.meshed_columns().count());

        // ParticleEngine (active particle count).
        snap.active_particles = Some(game.client.particles.0.len());

        // Audio / SoundEngine (static and streaming sound channel usage).
        let used = game.client.audio.0.engine.used_channels();
        snap.sounds_used = Some(used[0]);
        snap.sounds_limit = Some(game.client.audio.0.engine.limits[0]);
        snap.ambient_sounds_used = Some(used[1]);
        snap.ambient_sounds_limit = Some(game.client.audio.0.engine.limits[1]);
    }

    telemetry::update(snap);
}
