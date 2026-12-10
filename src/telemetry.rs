use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Telemetry snapshot bridged from Sunrise's internal `ClientGame` state via a native mixin.
#[derive(Debug, Clone, Default)]
pub struct NativeTelemetry {
    /// True once the native mixin bridge has reported at least one frame.
    pub available: bool,

    // Vanilla debug overlay / reduced debug info
    pub reduced_debug_info: bool,
    pub vanilla_debug_open: bool,

    // Debug charts (F3+1 / F3+2 / F3+3)
    pub fps_chart_open: bool,
    pub network_chart_open: bool,
    pub lightmap_chart_open: bool,

    // System / CPU / GPU / Memory
    pub cpu_name: Option<String>,
    pub gpu_name: Option<String>,
    pub gpu_backend: Option<String>,
    pub gpu_driver: Option<String>,
    pub gpu_utilization: Option<f64>,
    pub memory_used_bytes: Option<u64>,
    pub memory_allocated_bytes: Option<u64>,
    pub memory_max_bytes: Option<u64>,
    pub allocation_rate_bytes_per_sec: Option<i64>,

    // Chunks / Renderer
    pub drawn_sections: Option<usize>,
    pub total_sections: Option<usize>,
    pub chunk_culling: Option<bool>,
    pub pending_chunks: Option<usize>,
    pub pending_uploads: Option<usize>,
    pub meshed_columns: Option<usize>,
    pub shader_pack: Option<String>,

    // Entities / Particles / Sounds
    pub rendered_entities: Option<usize>,
    pub active_particles: Option<usize>,
    pub sounds_used: Option<usize>,
    pub sounds_limit: Option<usize>,
    pub ambient_sounds_used: Option<usize>,
    pub ambient_sounds_limit: Option<usize>,

    // Network / Server
    pub packets_sent: Option<f32>,
    pub packets_received: Option<f32>,
    pub smoothed_tick_ms: Option<f32>,
    pub integrated_tick_ms: Option<f32>,
    pub remote_brand: Option<String>,

    // Video / Graphics settings
    pub graphics_preset: Option<String>,
    pub clouds_setting: Option<String>,
    pub vsync: Option<bool>,
    pub max_fps: Option<u32>,
    pub mipmap_levels: Option<i32>,
    pub entity_shadows: Option<bool>,
}

static TELEMETRY: OnceLock<Mutex<NativeTelemetry>> = OnceLock::new();
static SUPPRESS_VANILLA_DEBUG: AtomicBool = AtomicBool::new(true);
static BETTERF3_OPEN: AtomicBool = AtomicBool::new(false);
static ALWAYS_ENABLE_TPS: AtomicBool = AtomicBool::new(false);
static ALWAYS_ENABLE_PING: AtomicBool = AtomicBool::new(false);

fn cell() -> &'static Mutex<NativeTelemetry> {
    TELEMETRY.get_or_init(|| Mutex::new(NativeTelemetry::default()))
}

pub fn update(snapshot: NativeTelemetry) {
    if let Ok(mut guard) = cell().lock() {
        *guard = snapshot;
    }
}

pub fn snapshot() -> NativeTelemetry {
    cell()
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

pub fn set_suppress_vanilla_debug(suppress: bool) {
    SUPPRESS_VANILLA_DEBUG.store(suppress, Ordering::Relaxed);
}

pub fn should_suppress_vanilla_debug() -> bool {
    SUPPRESS_VANILLA_DEBUG.load(Ordering::Relaxed)
}

pub fn set_hud_chart_prefs(hud_open: bool, always_tps: bool, always_ping: bool) {
    BETTERF3_OPEN.store(hud_open, Ordering::Relaxed);
    ALWAYS_ENABLE_TPS.store(always_tps, Ordering::Relaxed);
    ALWAYS_ENABLE_PING.store(always_ping, Ordering::Relaxed);
}

pub fn hud_chart_prefs() -> (bool, bool, bool) {
    (
        BETTERF3_OPEN.load(Ordering::Relaxed),
        ALWAYS_ENABLE_TPS.load(Ordering::Relaxed),
        ALWAYS_ENABLE_PING.load(Ordering::Relaxed),
    )
}
