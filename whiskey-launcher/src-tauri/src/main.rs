#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_REPO: &str = "thelucyyferr/whiskey";

#[cfg(feature = "edition-amd")]
const EDITION: &str = "amd";
#[cfg(not(feature = "edition-amd"))]
const EDITION: &str = "nvidia";

fn resolve_larp_exe(root: &Path) -> PathBuf {
    let direct = root.join("larp.exe");
    if direct.exists() {
        return direct;
    }
    root.join("bin").join("larp.exe")
}

fn resolve_larp_dir(root: &Path) -> PathBuf {
    let exe = resolve_larp_exe(root);
    if exe.exists() {
        if let Some(p) = exe.parent() {
            return p.to_path_buf();
        }
    }
    root.to_path_buf()
}

fn resolve_shader_replace(root: &Path) -> PathBuf {
    let direct = root.join("shader-replace");
    if direct.is_dir() {
        return direct;
    }
    root.join("bin").join("shader-replace")
}

fn resolve_runtime_subdir(root: &Path, name: &str) -> PathBuf {
    let direct = root.join(name);
    if direct.is_dir() && fs::read_dir(&direct).map(|mut d| d.next().is_some()).unwrap_or(false) {
        return direct;
    }
    let legacy = root.join("bin").join(name);
    if legacy.is_dir() && fs::read_dir(&legacy).map(|mut d| d.next().is_some()).unwrap_or(false) {
        return legacy;
    }
    direct
}

fn ensure_runtime_layout(root: &Path) {
    let _ = fs::create_dir_all(root.join("cache"));
    let _ = fs::create_dir_all(root.join("data"));
    let _ = fs::create_dir_all(root.join("logs"));
    let _ = fs::create_dir_all(root.join("shader-replace"));
    let _ = fs::create_dir_all(root.join("mods"));
    let _ = fs::create_dir_all(root.join("xess"));
    if EDITION == "amd" {
        let _ = fs::create_dir_all(root.join("fsr"));
    } else {
        let _ = fs::create_dir_all(root.join("dlss"));
        let _ = fs::create_dir_all(root.join("streamline"));
        let _ = fs::create_dir_all(root.join("mfg"));
    }
    // Auto-recover saves from legacy 00000000 folder into 7952987A if target is empty (copy-safe).
    let legacy_save = root.join("data").join("00000000").join("storage");
    let target_save = root.join("data").join("7952987A").join("storage");
    if legacy_save.is_dir() {
        let target_empty = !target_save.is_dir()
            || fs::read_dir(&target_save).map_or(true, |mut d| d.next().is_none());
        if target_empty {
            if let Ok(entries) = fs::read_dir(&legacy_save) {
                let files: Vec<_> = entries.flatten().collect();
                if !files.is_empty() {
                    let _ = fs::create_dir_all(&target_save);
                    for entry in files {
                        let p = entry.path();
                        if p.is_file() {
                            if let Some(name) = p.file_name() {
                                let _ = fs::copy(&p, target_save.join(name));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn dir_has_dll(dir: &Path, depth: u8) -> bool {
    if !dir.is_dir() {
        return false;
    }
    if dir.join("MFGUnlocker.dll").is_file() || dir.join("winmm.dll").is_file() {
        return true;
    }
    if depth == 0 {
        return false;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("dll"))
                    .unwrap_or(false)
                {
                    return true;
                }
            } else if p.is_dir() && dir_has_dll(&p, depth - 1) {
                return true;
            }
        }
    }
    false
}

fn resolve_mfg_dll_path(root: &Path) -> Option<PathBuf> {
    let candidates = [
        root.join("mfg").join("winmm.dll"),
        root.join("mfg").join("MFGUnlocker.dll"),
        root.join("bin").join("mfg").join("winmm.dll"),
        root.join("bin").join("mfg").join("MFGUnlocker.dll"),
    ];
    for p in candidates {
        if p.is_file() {
            return Some(p);
        }
    }
    for dir in [root.join("mfg"), root.join("bin").join("mfg")] {
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("dll"))
                        .unwrap_or(false)
                {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn is_mfg_installed(root: &Path) -> bool {
    resolve_mfg_dll_path(root).is_some()
        || dir_has_dll(&root.join("mfg"), 2)
        || dir_has_dll(&root.join("bin").join("mfg"), 2)
}

fn is_dlssg_installed(root: &Path) -> bool {
    for dir in [
        root.join("dlss"),
        root.join("streamline"),
        root.join("bin").join("dlss"),
        root.join("bin").join("streamline"),
    ] {
        if dir.join("nvngx_dlssg.dll").exists() {
            return true;
        }
    }
    false
}

fn is_latewarp_installed(root: &Path) -> bool {
    for dir in [
        root.join("dlss"),
        root.join("dlss-latewarp"),
        root.join("streamline"),
        root.join("bin").join("dlss"),
        root.join("bin").join("dlss-latewarp"),
        root.join("bin").join("streamline"),
    ] {
        if dir.join("nvngx_latewarp.dll").exists() {
            return true;
        }
    }
    let ota = Path::new(r"C:\ProgramData\NVIDIA\NGX\models\latewarp");
    if ota.is_dir() {
        if let Ok(entries) = fs::read_dir(ota) {
            for e in entries.flatten() {
                if e.path().join("nvngx_latewarp.dll").exists() {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Debug, Clone, Serialize, Default)]
struct PrepareStatus {
    running: bool,
    done: bool,
    ok: bool,
    compiled: u32,
    total: u32,
    percent: f32,
    elapsed_sec: u64,
    last_line: String,
    summary: String,
}

struct AppState {
    game_pid: Mutex<Option<u32>>,
    prepare_pid: Arc<Mutex<Option<u32>>>,
    prepare_started: Arc<Mutex<Option<Instant>>>,
    prepare_status: Arc<Mutex<PrepareStatus>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct WhiskeyConfig {
    // Paths & Folders
    game_dir: String,
    runtime_root: String,
    cache_dir: String,
    data_dir: String,
    streamline_dir: String,
    controls_ini: String,

    // Game & General
    console: String,
    first_person: bool,
    #[serde(default = "default_str_default")]
    first_person_fov: String,
    skip_intro: bool,
    trainer: bool,
    #[serde(default)]
    weather_fix: bool,
    #[serde(default)]
    rain_fix: bool,
    language: String,
    check_updates_at_start: bool,

    // Graphics
    resolution: String,
    display_mode: String,
    stretch: bool,
    hdr: bool,
    hdr_paper_white: String,
    hud_placement: String,
    hud_scale: String,
    perf_overlay: String,
    panel_corner: String,
    panel_scale: String,
    panel_opacity: String,
    panel_color: String,
    #[serde(default = "default_true")]
    panel_small_detail: bool,
    #[serde(default = "default_f10_style")]
    f10_style: String,
    advisor: bool,
    texture_detail: String,
    #[serde(default = "default_object_lod")]
    object_lod: String,
    #[serde(default = "default_density_100")]
    crowd_density: String,
    #[serde(default = "default_density_100")]
    traffic_density: String,
    motion_blur: String,
    #[serde(default = "default_str_default")]
    motion_blur_limit: String,
    #[serde(default = "default_str_default")]
    motion_blur_scale: String,
    exposure: String,
    #[serde(default = "default_str_default")]
    gamma: String,
    #[serde(default = "default_str_default")]
    sync_interval: String,
    #[serde(default = "default_color_filter")]
    color_filter: String,

    // Upscaling & Frame Gen
    fps_cap: String,
    upscaler: String,
    upscaler_scale: String,
    #[serde(default = "default_str_default")]
    scaling_mode: String,
    dlss_preset: String,
    sharpening: String,
    frame_gen: String,
    frame_generator: String,
    fg_backend: String,
    #[serde(default = "default_str_default")]
    fg_camera: String,
    reflex: String,
    mfg_unlocker: bool,
    #[serde(default)]
    frame_warp: bool,
    #[serde(default = "default_frame_warp_reach")]
    frame_warp_reach: String,
    #[serde(default = "default_frame_warp_edge_pad")]
    frame_warp_edge_pad: String,
    #[serde(default)]
    neural_rendering: bool,
    #[serde(default = "default_neural_rendering_scale")]
    neural_rendering_scale: String,
    #[serde(default)]
    amd_rt_min_preset: bool,

    // Controls
    controls_mode: String,
    prompts: String,
    mouse_sens: String,
    invert_y: bool,
    wheel_invert: bool,
    vehicle_auto_center: String,
    #[serde(default = "default_str_default")]
    keyboard_driving: String,
    hide_pad_cursor: bool,
    dualsense: bool,
    ds_trigger_strength: String,
    ds_lightbar: String,
    haptics_gain: String,

    // Whiskey Hardware Tuning (6 GB VRAM / <=12 GB RAM)
    optimize_6gb_vram: bool,
    ui_half_res: bool,
    whiskey_low_ram_12gb: bool,
    shader_rt_profile: String,
    vol_raymarch_low: bool,
    alpha_trans_low: bool,
    rt_fast_trace: bool,
    inflate_cache_mb: String,
    kept_mips_mb: String,
    stream_budget: String,
    #[serde(default = "default_auto")]
    card_budget: String,
    #[serde(default)]
    nvapi_cvv: bool,
    #[serde(default)]
    submit_ahead: bool,
    #[serde(default)]
    rt_static_fast_trace: bool,
    #[serde(default)]
    vrs_enabled: bool,
    #[serde(default = "default_dstorage_cache")]
    dstorage_cache_gb: String,
    #[serde(default = "default_pipeline_workers")]
    pipeline_workers: String,
    #[serde(default = "default_xma_audio_buffer")]
    xma_audio_buffer_ms: String,
    #[serde(default)]
    keep_drawn_pipelines: bool,
    #[serde(default)]
    rt_efficiency: bool,
    #[serde(default)]
    anti_freeze_wait: bool,
    #[serde(default)]
    streamline_vram_guard: bool,
    #[serde(default)]
    async_heap_reap: bool,
    #[serde(default)]
    dstorage_burst: bool,
    #[serde(default)]
    unlock_dlc: bool,
    #[serde(default)]
    unlock_ultimate_edition: bool,
    #[serde(default)]
    unlock_vice_pack: bool,

    // Advanced
    no_tearing: bool,
    force_af: String,
    #[serde(default = "default_game_locale")]
    game_locale: String,
    after_launch: String,
    extra_switches: String,

    // Add-ons
    vise_enabled: bool,

    // Appearance & Language
    ui_lang: String,
    theme: String,
    accent: String,
    radius: String,
    density: String,
    font_scale: String,
    glass_ui: bool,
    #[serde(default)]
    has_configured: bool,
}

fn default_dstorage_cache() -> String { "Auto".into() }
fn default_pipeline_workers() -> String { "Auto".into() }
fn default_xma_audio_buffer() -> String { "60".into() }
fn default_game_locale() -> String { "auto".into() }
fn default_frame_warp_reach() -> String { "1.9".into() }
fn default_frame_warp_edge_pad() -> String { "auto".into() }
fn default_object_lod() -> String { "default".into() }
fn default_neural_rendering_scale() -> String { "100%".into() }
fn default_density_100() -> String { "100%".into() }
fn default_color_filter() -> String { "default".into() }
fn default_str_default() -> String { "default".into() }
fn default_auto() -> String { "Auto".into() }
fn default_f10_style() -> String { "new".into() }
fn default_true() -> bool { true }

impl Default for WhiskeyConfig {
    fn default() -> Self {
        let is_amd = EDITION == "amd";
        Self {
            game_dir: default_game_dir(),
            runtime_root: default_runtime_root(),
            cache_dir: String::new(),
            data_dir: String::new(),
            streamline_dir: String::new(),
            controls_ini: String::new(),

            console: "series-s".into(),
            first_person: false,
            first_person_fov: "default".into(),
            skip_intro: true,
            trainer: true,
            weather_fix: false,
            rain_fix: false,
            language: "default".into(),
            check_updates_at_start: true,

            resolution: "1920x1080".into(),
            display_mode: "borderless".into(),
            stretch: false,
            hdr: false,
            hdr_paper_white: "150".into(),
            hud_placement: "default".into(),
            hud_scale: "default".into(),
            perf_overlay: "0".into(),
            panel_corner: "top-left".into(),
            panel_scale: "100".into(),
            panel_opacity: "75".into(),
            panel_color: "whiskey".into(),
            panel_small_detail: true,
            f10_style: "new".into(),
            advisor: true,
            texture_detail: "full".into(),
            object_lod: "default".into(),
            crowd_density: "100%".into(),
            traffic_density: "100%".into(),
            motion_blur: "default".into(),
            motion_blur_limit: "default".into(),
            motion_blur_scale: "default".into(),
            exposure: "default".into(),
            gamma: "default".into(),
            sync_interval: "default".into(),
            color_filter: "default".into(),

            fps_cap: "Uncap".into(),
            upscaler: if is_amd { "fsr".into() } else { "dlss".into() },
            upscaler_scale: "0.58".into(),
            scaling_mode: "default".into(),
            dlss_preset: "K".into(),
            sharpening: "0.3".into(),
            frame_gen: "off".into(),
            frame_generator: if is_amd { "fsr".into() } else { "dlss".into() },
            fg_backend: "ngx".into(),
            fg_camera: "default".into(),
            reflex: if is_amd { "off".into() } else { "on".into() },
            mfg_unlocker: false,
            frame_warp: false,
            frame_warp_reach: "1.9".into(),
            frame_warp_edge_pad: "auto".into(),
            neural_rendering: false,
            neural_rendering_scale: "100%".into(),
            amd_rt_min_preset: false,

            controls_mode: "auto".into(),
            prompts: "auto".into(),
            mouse_sens: "1".into(),
            invert_y: false,
            wheel_invert: false,
            vehicle_auto_center: "1".into(),
            keyboard_driving: "default".into(),
            hide_pad_cursor: true,
            dualsense: false,
            ds_trigger_strength: "medium".into(),
            ds_lightbar: "dynamic".into(),
            haptics_gain: "8".into(),

            // Fresh-install Whiskey Tuning defaults: ALL OFF (clean stock baseline).
            // Users can click "Auto-Apply Recommended for My PC" to tune for their exact CPU/GPU/RAM.
            optimize_6gb_vram: false,
            ui_half_res: false,
            whiskey_low_ram_12gb: false,
            shader_rt_profile: "stock".into(),
            vol_raymarch_low: false,
            alpha_trans_low: false,
            rt_fast_trace: false,
            inflate_cache_mb: "0".into(),
            kept_mips_mb: "Auto".into(),
            stream_budget: "Auto".into(),
            card_budget: "Auto".into(),
            nvapi_cvv: false,
            submit_ahead: false,
            rt_static_fast_trace: false,
            vrs_enabled: false,
            dstorage_cache_gb: "Auto".into(),
            pipeline_workers: "Auto".into(),
            xma_audio_buffer_ms: "0".into(),
            keep_drawn_pipelines: false,
            rt_efficiency: false,
            anti_freeze_wait: false,
            streamline_vram_guard: false,
            async_heap_reap: false,
            dstorage_burst: false,
            unlock_dlc: false,
            unlock_ultimate_edition: false,
            unlock_vice_pack: false,

            no_tearing: false,
            force_af: "16".into(),
            game_locale: "auto".into(),
            after_launch: "minimize".into(),
            extra_switches: String::new(),

            vise_enabled: true,

            ui_lang: "en".into(),
            theme: "dark".into(),
            accent: "amber".into(),
            radius: "rounded".into(),
            density: "comfortable".into(),
            font_scale: "100".into(),
            glass_ui: true,
            has_configured: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct SystemCheckItem {
    id: String,
    title: String,
    status: String, // "ok" | "warn" | "problem"
    detail: String,
    fix_action: Option<String>,
    fix_label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SystemInfo {
    version: String,
    edition: String,
    mfg_installed: bool,
    latewarp_installed: bool,
    gpu_name: String,
    gpu_vram_gb: f64,
    gpu_driver: String,
    ram_total_gb: f64,
    ram_free_gb: f64,
    pagefile_gb: f64,
    cpu_threads: usize,
    c_free_gb: f64,
    d_free_gb: f64,
    cache_size_mb: u64,
    game_found: bool,
    larp_found: bool,
    game_running: bool,
    running_from_zip: bool,
    issues_count: usize,
    checks: Vec<SystemCheckItem>,
}

#[derive(Debug, Clone, Serialize)]
struct ActionResult {
    ok: bool,
    message: String,
}

#[derive(Debug, Clone, Serialize)]
struct AddonStatus {
    id: String,
    name: String,
    installed: bool,
    enabled: bool,
    is_custom: bool,
    version: String,
    files_count: usize,
    size_kb: u64,
    install_dir: String,
}

#[derive(Debug, Clone, Serialize)]
struct SaveSlotInfo {
    name: String,
    modified: String,
    size_kb: u64,
}

#[derive(Debug, Clone, Serialize)]
struct SavesOverview {
    profile_dir: String,
    slots: Vec<SaveSlotInfo>,
    backups_count: usize,
    stray_zero_saves: usize,
}

#[derive(Debug, Clone, Serialize)]
struct UpdateCheckResult {
    ok: bool,
    has_update: bool,
    current_version: String,
    latest_version: String,
    release_notes: String,
    download_url: String,
    release_url: String,
    error: Option<String>,
}

fn default_runtime_root() -> String {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if resolve_larp_exe(dir).exists() {
                return dir.to_string_lossy().to_string();
            }
        }
    }
    let candidates = [r"D:\WHISKEY LAUNCHER", r"C:\WHISKEY LAUNCHER"];
    for c in candidates {
        if Path::new(c).exists() {
            return c.to_string();
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string()))
        .unwrap_or_else(|| r"D:\WHISKEY LAUNCHER".into())
}

fn default_game_dir() -> String {
    let candidates = [
        r"C:\Games\Grand Theft Auto VI\_game",
        r"D:\Games\Grand Theft Auto VI\_game",
        r"E:\Grand Theft Auto VI Recompiled MULTi12-ElAmigos\_game",
    ];
    for c in candidates {
        if Path::new(c).join("game_scarlett_master.exe").exists() {
            return c.to_string();
        }
    }
    r"C:\Games\Grand Theft Auto VI\_game".into()
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Whiskey").join("whiskey-config.json")
}

fn resolve_cache_dir(cfg: &WhiskeyConfig) -> PathBuf {
    let c = cfg.cache_dir.trim();
    if !c.is_empty() {
        PathBuf::from(c)
    } else {
        PathBuf::from(&cfg.runtime_root).join("cache")
    }
}

fn resolve_data_dir(cfg: &WhiskeyConfig) -> PathBuf {
    let d = cfg.data_dir.trim();
    if !d.is_empty() {
        PathBuf::from(d)
    } else {
        PathBuf::from(&cfg.runtime_root).join("data")
    }
}

fn run_ps(script: &str) -> String {
    let wrapped = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12;\n{script}"
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &wrapped]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => String::new(),
    }
}

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(md) = entry.metadata() {
            if md.is_dir() {
                total += dir_size_bytes(&p);
            } else {
                total += md.len();
            }
        }
    }
    total
}

fn count_files_and_bytes(path: &Path) -> (usize, u64) {
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    let mut count = 0usize;
    let mut bytes = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(md) = entry.metadata() {
            if md.is_dir() {
                let (c, b) = count_files_and_bytes(&p);
                count += c;
                bytes += b;
            } else if md.is_file() {
                count += 1;
                bytes += md.len();
            }
        }
    }
    (count, bytes)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut copied = 0usize;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copied += copy_dir_recursive(&src_path, &dst_path)?;
        } else if ty.is_file() {
            fs::copy(&src_path, &dst_path)?;
            copied += 1;
        }
    }
    Ok(copied)
}

fn resolve_profile_dir(picked: &Path) -> Option<PathBuf> {
    let candidates = [
        picked.to_path_buf(),
        picked.join("7952987A"),
        picked.join("data").join("7952987A"),
    ];
    for c in candidates {
        if c.join("saves").exists() || c.join("storage").exists() {
            return Some(c);
        }
    }
    None
}

fn format_system_time(st: SystemTime) -> String {
    let secs = st
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if secs == 0 {
        return "—".into();
    }
    // Simple UTC-ish display using powershell only if needed; fast relative/epoch fallback
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(secs);
    let diff = now.saturating_sub(secs);
    if diff < 60 {
        "Just now".into()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}

#[tauri::command]
fn load_config() -> WhiskeyConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<WhiskeyConfig>(&raw) {
            let mut changed = false;
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    if resolve_larp_exe(dir).exists() {
                        let exe_dir = dir.to_string_lossy().to_string();
                        if !cfg.runtime_root.eq_ignore_ascii_case(&exe_dir) {
                            cfg.runtime_root = exe_dir;
                            changed = true;
                        }
                    }
                }
            }
            if !resolve_larp_exe(Path::new(&cfg.runtime_root)).exists() {
                let fallback = default_runtime_root();
                if resolve_larp_exe(Path::new(&fallback)).exists() {
                    cfg.runtime_root = fallback;
                    changed = true;
                }
            }
            if cfg.unlock_dlc && !cfg.unlock_ultimate_edition && !cfg.unlock_vice_pack {
                cfg.unlock_ultimate_edition = true;
                cfg.unlock_vice_pack = true;
                cfg.unlock_dlc = false;
                changed = true;
            }
            ensure_runtime_layout(Path::new(&cfg.runtime_root));
            if sync_picture_from_settings_ini_if_newer(&mut cfg, &path) {
                changed = true;
            }
            if sync_menu_style_from_ini_if_newer(&mut cfg, &path) {
                changed = true;
            }
            if sanitize_config(&mut cfg) {
                changed = true;
            }
            if changed {
                if let Ok(json) = serde_json::to_string_pretty(&cfg) {
                    let _ = fs::write(&path, json);
                }
            }
            return cfg;
        }
    }
    let mut cfg = WhiskeyConfig::default();
    ensure_runtime_layout(Path::new(&cfg.runtime_root));
    let _ = sync_picture_from_settings_ini_if_newer(&mut cfg, &path);
    let _ = sync_menu_style_from_ini_if_newer(&mut cfg, &path);
    sanitize_config(&mut cfg);
    cfg
}

/// Auto-repairs invalid, corrupt, or legacy saved profile values (#4893) so
/// saving or launching never fails or passes bad switches to `larp.exe`.
fn sanitize_config(cfg: &mut WhiskeyConfig) -> bool {
    let mut repaired = false;
    fn fix(field: &mut String, allowed: &[&str], fallback: &str) -> bool {
        let trimmed = field.trim();
        if !allowed.iter().any(|&v| v.eq_ignore_ascii_case(trimmed)) {
            *field = fallback.to_string();
            true
        } else if trimmed != field.as_str() {
            *field = trimmed.to_string();
            true
        } else {
            false
        }
    }
    repaired |= fix(&mut cfg.console, &["series-s", "series-x", "ps5-pro"], "series-s");
    repaired |= fix(
        &mut cfg.upscaler,
        &["off", "dlss", "fsr", "dittosr"],
        if EDITION == "amd" { "fsr" } else { "dlss" },
    );
    repaired |= fix(&mut cfg.frame_gen, &["off", "2x", "3x", "4x", "5x", "6x"], "off");
    if cfg.frame_generator.trim().eq_ignore_ascii_case("dittosr") {
        cfg.frame_generator = "ditto".into();
        repaired = true;
    }
    repaired |= fix(
        &mut cfg.frame_generator,
        &["dlss", "fsr", "ditto", "mvfg"],
        if EDITION == "amd" { "fsr" } else { "dlss" },
    );
    repaired |= fix(&mut cfg.fg_backend, &["ngx", "streamline", "native"], "ngx");
    repaired |= fix(&mut cfg.fg_camera, &["default", "real", "projection"], "default");
    repaired |= fix(
        &mut cfg.first_person_fov,
        &["default", "60", "65", "70", "75", "80", "85", "90", "95", "100", "105", "110", "115", "120"],
        "default",
    );
    repaired |= fix(
        &mut cfg.reflex,
        &["off", "on", "boost"],
        if EDITION == "amd" { "off" } else { "on" },
    );
    repaired |= fix(&mut cfg.texture_detail, &["full", "1 level down", "2 levels down"], "full");
    repaired |= fix(
        &mut cfg.object_lod,
        &["default", "0.25", "0.5", "0.6", "0.75", "0.85", "1", "1.25", "1.5", "2", "4"],
        "default",
    );
    repaired |= fix(&mut cfg.motion_blur, &["default", "off", "on"], "default");
    repaired |= fix(&mut cfg.motion_blur_limit, &["default", "4", "8", "12", "16", "24", "32"], "default");
    repaired |= fix(&mut cfg.motion_blur_scale, &["default", "0.25", "0.5", "0.75", "1", "1.5", "2"], "default");
    {
        let g = cfg.gamma.trim();
        let valid_gamma = g.eq_ignore_ascii_case("default")
            || g.parse::<u32>().is_ok_and(|v| v <= 30);
        if !valid_gamma {
            cfg.gamma = "default".into();
            repaired = true;
        } else if g != cfg.gamma.as_str() {
            cfg.gamma = g.to_string();
            repaired = true;
        }
    }
    repaired |= fix(&mut cfg.sync_interval, &["default", "1", "2", "3", "4"], "default");
    repaired |= fix(&mut cfg.f10_style, &["new", "classic"], "new");
    repaired |= fix(
        &mut cfg.scaling_mode,
        &["default", "1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"],
        "default",
    );
    repaired |= fix(&mut cfg.keyboard_driving, &["default", "on", "off"], "default");
    repaired |= fix(&mut cfg.haptics_gain, &["0", "4", "6", "8", "10", "12", "14"], "8");
    repaired |= fix(&mut cfg.card_budget, &["Auto", "default", "4096", "6144", "8192", "10240", "12288"], "Auto");
    if EDITION == "amd" && cfg.nvapi_cvv {
        cfg.nvapi_cvv = false;
        repaired = true;
    }
    repaired |= fix(&mut cfg.color_filter, &["default", "0%", "25%", "50%", "75%", "100%"], "default");
    repaired |= fix(&mut cfg.neural_rendering_scale, &["100%", "75%", "50%", "25%"], "100%");
    repaired |= fix(&mut cfg.hud_placement, &["default", "centered", "screen edges"], "default");
    repaired |= fix(&mut cfg.hud_scale, &["default", "50%", "75%", "100%", "125%", "150%"], "default");
    repaired |= fix(&mut cfg.shader_rt_profile, &["stock", "balanced", "extreme"], "stock");
    repaired
}

#[tauri::command]
fn save_config(mut cfg: WhiskeyConfig) -> ActionResult {
    sanitize_config(&mut cfg);
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = sync_picture_to_settings_ini(&cfg);
    let _ = sync_menu_style_to_ini(&cfg);
    match serde_json::to_string_pretty(&cfg) {
        Ok(json) => match fs::write(&path, json) {
            Ok(_) => ActionResult {
                ok: true,
                message: "Configuration saved".into(),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Failed to save config: {e}"),
            },
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Serialize error: {e}"),
        },
    }
}

#[tauri::command]
async fn get_system_info(
    game_dir: String,
    runtime_root: String,
    cache_dir: String,
    state: State<'_, AppState>,
) -> Result<SystemInfo, String> {
    let saved_pid = state.game_pid.lock().ok().and_then(|g| *g);
    let info = tauri::async_runtime::spawn_blocking(move || {
        get_system_info_blocking(game_dir, runtime_root, cache_dir, saved_pid)
    })
    .await
    .map_err(|e| format!("System check task failed: {e}"))?;
    if !info.game_running {
        if let Ok(mut guard) = state.game_pid.lock() {
            *guard = None;
        }
    }
    Ok(info)
}

fn get_system_info_blocking(
    game_dir: String,
    runtime_root: String,
    cache_dir: String,
    saved_pid: Option<u32>,
) -> SystemInfo {
    let root_path = PathBuf::from(&runtime_root);
    let larp_exe = resolve_larp_exe(&root_path);
    let larp_esc = larp_exe.to_string_lossy().replace('\'', "''");

    let ps = format!(
        r#"
$os = Get-CimInstance Win32_OperatingSystem
$allGpus = @(Get-CimInstance Win32_VideoController)
$virtualRx = 'Microsoft|Basic|Parsec|Virtual|Remote|Indirect|LuminonCore|Citrix|Meta|Oculus|spacedesk|DisplayLink|Mirror|RDP|VNC|TeamViewer|AnyDesk|USB'
$igpuRx = 'Intel\(R\)\s*(UHD|HD|Iris)|Intel\s+Graphics|AMD\s+Radeon\(TM\)\s+Graphics|Radeon\(TM\)\s+Vega|AMD\s+Radeon\s+\d{{3}}M'
$dgpuRx = 'NVIDIA|GeForce|RTX|GTX|Quadro|Radeon\s+RX|Radeon\s+Pro|Radeon\s+VII|Intel.*Arc'
$realGpus = @($allGpus | Where-Object {{ $_.Name -and ($_.Name -notmatch $virtualRx) }})
$dgpus = @($realGpus | Where-Object {{ ($_.Name -match $dgpuRx) -and ($_.Name -notmatch $igpuRx) }})
if ($dgpus.Count -gt 0) {{
  $gpu = $dgpus | Sort-Object -Property AdapterRAM -Descending | Select-Object -First 1
}} elseif ($realGpus.Count -gt 0) {{
  $gpu = $realGpus | Sort-Object -Property AdapterRAM -Descending | Select-Object -First 1
}} else {{
  $gpu = $allGpus | Select-Object -First 1
}}
$igpu = $realGpus | Where-Object {{ ($_.Name -match $igpuRx) -and (-not $gpu -or $_.Name -ne $gpu.Name) }} | Select-Object -First 1
$pf = (Get-CimInstance Win32_PageFileUsage | Measure-Object -Property AllocatedBaseSize -Sum).Sum
if (-not $pf) {{ $pf = 0 }}
$c = (Get-PSDrive C -ErrorAction SilentlyContinue).Free
$d = (Get-PSDrive D -ErrorAction SilentlyContinue).Free
$vramBytes = 0
if ($gpu) {{
  try {{
    $regGpus = Get-ItemProperty -Path 'HKLM:\SYSTEM\ControlSet001\Control\Class\{{4d36e968-e325-11ce-bfc1-08002be10318}}\0*' -ErrorAction SilentlyContinue
    $matchReg = $regGpus | Where-Object {{ $_.DriverDesc -eq $gpu.Name }} | Select-Object -First 1
    if ($matchReg -and $matchReg.'HardwareInformation.qwMemorySize') {{
      $vramBytes = [double]$matchReg.'HardwareInformation.qwMemorySize'
    }}
  }} catch {{}}
  if ($vramBytes -le 0 -and $gpu.AdapterRAM) {{ $vramBytes = [double]$gpu.AdapterRAM }}
}}
$vram = [math]::Round(($vramBytes / 1GB), 1)
if ($gpu -and $gpu.Name -match '4050' -and $vram -lt 5.5) {{ $vram = 6.0 }}
$devMode = 0
try {{ $devMode = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock' -Name 'AllowDevelopmentWithoutDevLicense' -ErrorAction SilentlyContinue).AllowDevelopmentWithoutDevLicense }} catch {{}}
$hags = 0
try {{ $hags = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name 'HwSchMode' -ErrorAction SilentlyContinue).HwSchMode }} catch {{}}
$gpuPref = ''
try {{ $gpuPref = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences' -Name '{larp_esc}' -ErrorAction SilentlyContinue).'{larp_esc}' }} catch {{}}
$overlays = @()
foreach ($p in @('NVIDIA Overlay', 'RTSS', 'Overwolf')) {{
  if (Get-Process -Name $p -ErrorAction SilentlyContinue) {{ $overlays += $p }}
}}
$heapTxt = ''
if (Test-Path '{larp_esc}') {{
  try {{ $heapTxt = (& '{larp_esc}' nv-profile 2>&1 | Out-String).Trim() }} catch {{}}
}}
$vbs = 0
$hvci = 0
try {{
  $dg = Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard -ErrorAction SilentlyContinue
  if ($dg) {{
    $vbs = [int]$dg.VirtualizationBasedSecurityStatus
    if ($dg.SecurityServicesRunning -contains 2) {{ $hvci = 1 }}
  }}
}} catch {{}}
$powerPlan = ''
try {{
  $pp = (powercfg /getactivescheme 2>&1 | Out-String).Trim()
  if ($pp -match '\(([^)]+)\)') {{ $powerPlan = $Matches[1] }} else {{ $powerPlan = $pp }}
}} catch {{}}
[PSCustomObject]@{{
  gpu_name = if ($gpu) {{ $gpu.Name }} else {{ 'Unknown GPU' }}
  gpu_vram_gb = $vram
  gpu_driver = if ($gpu) {{ $gpu.DriverVersion }} else {{ 'Unknown' }}
  has_igpu = [bool]$igpu
  ram_total_gb = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)
  ram_free_gb = [math]::Round($os.FreePhysicalMemory / 1MB, 1)
  pagefile_gb = [math]::Round($pf / 1024, 1)
  c_free_gb = [math]::Round(($c / 1GB), 1)
  d_free_gb = [math]::Round(($d / 1GB), 1)
  dev_mode = [int]$devMode
  hags = [int]$hags
  gpu_pref = [string]$gpuPref
  overlays = ($overlays -join ', ')
  heap_txt = $heapTxt
  vbs = $vbs
  hvci = $hvci
  power_plan = $powerPlan
}} | ConvertTo-Json -Compress
"#
    );

    let raw = run_ps(&ps);
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();

    let gpu_name = v["gpu_name"]
        .as_str()
        .unwrap_or("Unknown GPU")
        .to_string();
    let gpu_vram_gb = v["gpu_vram_gb"].as_f64().unwrap_or(0.0);
    let gpu_driver = v["gpu_driver"].as_str().unwrap_or("—").to_string();
    let has_igpu = v["has_igpu"].as_bool().unwrap_or(false);
    let ram_total_gb = v["ram_total_gb"].as_f64().unwrap_or(0.0);
    let ram_free_gb = v["ram_free_gb"].as_f64().unwrap_or(0.0);
    let pagefile_gb = v["pagefile_gb"].as_f64().unwrap_or(0.0);
    let c_free_gb = v["c_free_gb"].as_f64().unwrap_or(0.0);
    let d_free_gb = v["d_free_gb"].as_f64().unwrap_or(0.0);
    let dev_mode = v["dev_mode"].as_i64().unwrap_or(0) == 1;
    let hags_reg = v["hags"].as_i64().unwrap_or(0) == 2;
    let hags_state = classify_hags_state(query_live_hags_kernel(), hags_reg);
    let display_hz = query_display_refresh_hz();
    let gpu_pref = v["gpu_pref"].as_str().unwrap_or("");
    let overlays = v["overlays"].as_str().unwrap_or("").trim().to_string();
    let heap_txt = v["heap_txt"].as_str().unwrap_or("");
    let vbs_running = v["vbs"].as_i64().unwrap_or(0) == 2;
    let hvci_running = v["hvci"].as_i64().unwrap_or(0) == 1;
    let power_plan = v["power_plan"].as_str().unwrap_or("").trim().to_string();

    let game_found = Path::new(&game_dir)
        .join("game_scarlett_master.exe")
        .exists();
    let larp_found = larp_exe.exists();
    let sr_dir = resolve_shader_replace(&root_path);
    let (sr_count, _) = count_files_and_bytes(&sr_dir);
    let mfg_installed = is_mfg_installed(&root_path);
    let latewarp_installed = is_latewarp_installed(&root_path);

    let resolved_cache = if !cache_dir.trim().is_empty() {
        PathBuf::from(cache_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("cache")
    };
    let cache_size_mb = dir_size_bytes(&resolved_cache) / (1024 * 1024);

    let mut running = false;
    if let Some(pid) = saved_pid {
        let alive = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(false);
        if alive {
            running = true;
        }
    }

    let running_from_zip = std::env::current_exe()
        .ok()
        .map(|p| {
            let s = p.to_string_lossy().to_ascii_lowercase();
            s.contains("\\appdata\\local\\temp\\")
                || s.contains("\\temp\\rar$")
                || s.contains("\\temp\\7zo")
                || s.contains(".zip\\")
        })
        .unwrap_or(false);

    // Build rich System diagnostic checks
    let mut checks: Vec<SystemCheckItem> = Vec::new();
    if running_from_zip {
        checks.push(SystemCheckItem {
            id: "zip_guard".into(),
            title: "Running From Inside ZIP Archive".into(),
            status: "problem".into(),
            detail: "Whiskey was launched from a temporary ZIP preview folder. Extract the full archive (including bin\\) to an SSD folder like D:\\Whiskey first!".into(),
            fix_action: None,
            fix_label: None,
        });
    }

    checks.push(SystemCheckItem {
        id: "gpu_driver".into(),
        title: "Graphics Driver".into(),
        status: "ok".into(),
        detail: format!("{gpu_name} · Driver {gpu_driver}"),
        fix_action: None,
        fix_label: None,
    });

    checks.push(SystemCheckItem {
        id: "game_files".into(),
        title: "Game Files".into(),
        status: if game_found { "ok" } else { "problem" }.into(),
        detail: if game_found {
            format!("Found game_scarlett_master.exe in {game_dir}")
        } else {
            format!("Missing game_scarlett_master.exe in {game_dir}")
        },
        fix_action: if game_found {
            None
        } else {
            Some("auto_scan_game".into())
        },
        fix_label: if game_found {
            None
        } else {
            Some("Auto-Scan PC".into())
        },
    });

    checks.push(SystemCheckItem {
        id: "shader_replace".into(),
        title: "Replacement Shaders".into(),
        status: if sr_count > 0 { "ok" } else { "warn" }.into(),
        detail: if sr_count > 0 {
            format!("{sr_count} optimized DXIL replacement shaders ready.")
        } else {
            "No replacement shaders in bin\\shader-replace\\.".into()
        },
        fix_action: None,
        fix_label: None,
    });

    let heap_2048 = heap_txt.contains("2048");
    let heap_1024 = heap_txt.contains("1024");
    checks.push(SystemCheckItem {
        id: "nv_heap".into(),
        title: "NVIDIA Shader Heap".into(),
        status: if heap_2048 || heap_1024 { "ok" } else { "warn" }.into(),
        detail: if heap_2048 {
            "2048 MiB shader heap active in driver profile (optimal — prevents DXCache flushes & 0x887A0005 crashes).".into()
        } else if heap_1024 {
            "1024 MiB shader heap active. Upgrading to 2048 MiB gives extra headroom for large shader caches.".into()
        } else {
            "Default 512 MiB driver heap. Raising to 2048 MiB prevents GPU device-lost crashes & driver cache stalls.".into()
        },
        fix_action: if heap_2048 {
            None
        } else {
            Some("set_heap_2048".into())
        },
        fix_label: if heap_2048 {
            None
        } else {
            Some("Set 2048 MiB (Admin)".into())
        },
    });

    if EDITION == "nvidia" {
        let dlssg_ok = is_dlssg_installed(&root_path);
        checks.push(SystemCheckItem {
            id: "nv_dlssg".into(),
            title: "DLSS Frame Generation Model (nvngx_dlssg.dll)".into(),
            status: if dlssg_ok { "ok" } else { "warn" }.into(),
            detail: if dlssg_ok {
                "Found nvngx_dlssg.dll (ready for DLSS Frame Generation).".into()
            } else {
                "Missing dlss\\nvngx_dlssg.dll — causes FeatureNotFound (0xbad00004) when enabling DLSS Frame Generation.".into()
            },
            fix_action: if dlssg_ok {
                None
            } else {
                Some("install_dlssg".into())
            },
            fix_label: if dlssg_ok {
                None
            } else {
                Some("Install nvngx_dlssg.dll".into())
            },
        });

        let log_path = PathBuf::from(&runtime_root).join("logs").join("play.log");
        let vsync_forced = fs::read_to_string(&log_path)
            .map(|s| s.contains("vsyncState.cpp") || s.contains("DRS VSync"))
            .unwrap_or(false);
        checks.push(SystemCheckItem {
            id: "nv_vsync".into(),
            title: "NVIDIA Vertical Sync (Streamline FG)".into(),
            status: if vsync_forced { "warn" } else { "ok" }.into(),
            detail: if vsync_forced {
                "Detected NVIDIA Control Panel Vertical Sync = Force ON in recent play.log (causes vsyncState.cpp spam & Reflex stutter with Streamline FG). Set Vertical Sync to 'Use the 3D application setting' in NVIDIA Control Panel -> Manage 3D Settings for larp.exe.".into()
            } else {
                "No driver-forced VSync conflict detected in recent logs (keep NVIDIA Control Panel Vertical Sync on 'Use the 3D application setting' for Frame Generation).".into()
            },
            fix_action: None,
            fix_label: None,
        });
    }

    checks.push(SystemCheckItem {
        id: "dev_mode".into(),
        title: "Windows Developer Mode".into(),
        status: if dev_mode { "ok" } else { "warn" }.into(),
        detail: if dev_mode {
            "Enabled — reduces background driver shader stutter.".into()
        } else {
            "Off — enabling Developer Mode reduces D3D12 shader validation overhead.".into()
        },
        fix_action: None,
        fix_label: None,
    });

    checks.push(SystemCheckItem {
        id: "vbs_hvci".into(),
        title: "Windows Memory Integrity (HVCI / VBS)".into(),
        status: if hvci_running || vbs_running { "warn" } else { "ok" }.into(),
        detail: if hvci_running {
            "Core Isolation Memory Integrity (HVCI) is ON — can reduce CPU-heavy open-world FPS by 5–15%. Turn off in Windows Security -> Device Security -> Core Isolation if you want maximum FPS.".into()
        } else if vbs_running {
            "Virtualization-Based Security (VBS) is active — may add mild CPU overhead in dense city areas.".into()
        } else {
            "Off — zero virtualization overhead on CPU frame translation.".into()
        },
        fix_action: if hvci_running || vbs_running {
            Some("open_core_isolation".into())
        } else {
            None
        },
        fix_label: if hvci_running || vbs_running {
            Some("Open Core Isolation".into())
        } else {
            None
        },
    });

    if !power_plan.is_empty() {
        let is_saver = power_plan.to_ascii_lowercase().contains("power saver")
            || power_plan.to_ascii_lowercase().contains("hemat daya");
        checks.push(SystemCheckItem {
            id: "power_plan".into(),
            title: "Windows Power Plan".into(),
            status: if is_saver { "warn" } else { "ok" }.into(),
            detail: if is_saver {
                format!("Active plan is '{power_plan}' — throttles CPU turbo clocks and causes stuttering! Switch to Balanced or High Performance.")
            } else {
                format!("Active plan: {power_plan} (good for gaming).")
            },
            fix_action: if is_saver {
                Some("open_power_plan".into())
            } else {
                None
            },
            fix_label: if is_saver {
                Some("Open Power Options".into())
            } else {
                None
            },
        });
    }

    checks.push(SystemCheckItem {
        id: "hags".into(),
        title: "Hardware GPU Scheduling (Kernel WDDM 2.7)".into(),
        status: match hags_state {
            LiveHagsState::Active => "ok",
            LiveHagsState::NeedsRestart | LiveHagsState::Off => "warn",
        }
        .into(),
        detail: match hags_state {
            LiveHagsState::Active => {
                "Hardware-accelerated GPU scheduling is ACTIVE in the Windows kernel (ready for DLSS Frame Gen).".into()
            }
            LiveHagsState::NeedsRestart => {
                "HAGS is enabled in Windows Settings, but NOT active in the kernel yet — restart Windows so Frame Generation can pace frames properly!".into()
            }
            LiveHagsState::Off => {
                "Hardware-accelerated GPU scheduling is OFF. Turn it on in Windows Graphics Settings and restart PC for Frame Gen.".into()
            }
        },
        fix_action: None,
        fix_label: None,
    });

    if let Some(hz) = display_hz {
        let low_hz = hz <= 65;
        checks.push(SystemCheckItem {
            id: "display_hz".into(),
            title: "Display Refresh Rate".into(),
            status: if low_hz { "warn" } else { "ok" }.into(),
            detail: if low_hz {
                format!(
                    "Monitor is running at {hz} Hz. Frame Generation 2x/3x/4x feels capped/native on a 60 Hz panel — raise refresh rate in Windows Display Settings if supported, and disable overlays."
                )
            } else {
                format!("Monitor running at {hz} Hz (plenty of headroom for 2x/3x Frame Generation).")
            },
            fix_action: None,
            fix_label: None,
        });
    }

    let gpu_pref_ok = gpu_pref.contains("GpuPreference=2");
    if has_igpu || !gpu_pref_ok {
        checks.push(SystemCheckItem {
            id: "gpu_pref".into(),
            title: "High-Performance GPU Routing".into(),
            status: if gpu_pref_ok { "ok" } else { "warn" }.into(),
            detail: if gpu_pref_ok {
                "Runtime is pinned to your dedicated GPU (High Performance).".into()
            } else {
                "Windows may pick integrated graphics. Pin runtime to High Performance GPU.".into()
            },
            fix_action: if gpu_pref_ok {
                None
            } else {
                Some("set_high_perf_gpu".into())
            },
            fix_label: if gpu_pref_ok {
                None
            } else {
                Some("Set High Performance".into())
            },
        });
    }

    let ram_ok = ram_total_gb >= 15.0;
    checks.push(SystemCheckItem {
        id: "ram".into(),
        title: "System Memory (RAM)".into(),
        status: if ram_ok { "ok" } else { "warn" }.into(),
        detail: if ram_ok {
            format!("{ram_total_gb:.1} GB installed ({ram_free_gb:.1} GB free).")
        } else {
            format!("{ram_total_gb:.1} GB installed ({ram_free_gb:.1} GB free). Whiskey <=12 GB RAM Mode & UI Asset Cache are strongly recommended.")
        },
        fix_action: if ram_ok {
            None
        } else {
            Some("apply_whiskey_6_12".into())
        },
        fix_label: if ram_ok {
            None
        } else {
            Some("Apply 12 GB Tuning".into())
        },
    });

    let total_commit_gb = ram_total_gb + pagefile_gb;
    let (pf_status, pf_detail) = if ram_total_gb >= 24.0 {
        if total_commit_gb >= 30.0 {
            (
                "ok",
                format!(
                    "{pagefile_gb:.1} GB active ({total_commit_gb:.1} GB total commit - plenty of RAM, large pagefile not required)."
                ),
            )
        } else {
            (
                "warn",
                format!(
                    "{pagefile_gb:.1} GB active ({total_commit_gb:.1} GB total commit). Enable System Managed pagefile for extra headroom."
                ),
            )
        }
    } else if ram_total_gb > 13.0 {
        if total_commit_gb >= 26.0 {
            (
                "ok",
                format!("{pagefile_gb:.1} GB active ({total_commit_gb:.1} GB total commit with RAM)."),
            )
        } else {
            (
                "warn",
                format!(
                    "{pagefile_gb:.1} GB active ({total_commit_gb:.1} GB total commit). Recommend System Managed or >=12 GB pagefile to avoid OOM during shader prep."
                ),
            )
        }
    } else if pagefile_gb >= 14.0 && total_commit_gb >= 28.0 {
        (
            "ok",
            format!("{pagefile_gb:.1} GB active ({total_commit_gb:.1} GB total commit with RAM)."),
        )
    } else {
        (
            "problem",
            format!(
                "{pagefile_gb:.1} GB active. On <=12 GB RAM systems, set 16-24 GB on an internal SSD to prevent OOM crashes."
            ),
        )
    };
    let pf_ok = pf_status == "ok";
    checks.push(SystemCheckItem {
        id: "pagefile".into(),
        title: "Windows Pagefile".into(),
        status: pf_status.into(),
        detail: pf_detail,
        fix_action: if pf_ok {
            None
        } else {
            Some("open_pagefile".into())
        },
        fix_label: if pf_ok {
            None
        } else {
            Some("Open Virtual Memory".into())
        },
    });

    if !overlays.is_empty() {
        checks.push(SystemCheckItem {
            id: "overlays".into(),
            title: "Background Overlays".into(),
            status: "warn".into(),
            detail: format!(
                "Running: {overlays}. Overlays hook D3D12 and eat RAM/VRAM — trim them before playing."
            ),
            fix_action: Some("trim_ram".into()),
            fix_label: Some("Trim Background Bloat".into()),
        });
    } else {
        checks.push(SystemCheckItem {
            id: "overlays".into(),
            title: "Background Overlays".into(),
            status: "ok".into(),
            detail: "No heavy game overlays detected running.".into(),
            fix_action: None,
            fix_label: None,
        });
    }

    let vram_ok = gpu_vram_gb >= 8.0;
    checks.push(SystemCheckItem {
        id: "vram".into(),
        title: "GPU Video Memory (VRAM)".into(),
        status: if vram_ok { "ok" } else { "warn" }.into(),
        detail: if vram_ok {
            format!("{gpu_vram_gb:.1} GB VRAM available.")
        } else {
            format!("{gpu_vram_gb:.1} GB VRAM. Enable 6 GB VRAM Optimization, Series S profile, and Balanced Shader/RT tuning.")
        },
        fix_action: if vram_ok {
            None
        } else {
            Some("apply_whiskey_6_12".into())
        },
        fix_label: if vram_ok {
            None
        } else {
            Some("Use 6 GB Settings".into())
        },
    });

    let issues_count = checks.iter().filter(|c| c.status != "ok").count();

    SystemInfo {
        version: CURRENT_VERSION.to_string(),
        edition: EDITION.to_string(),
        mfg_installed,
        latewarp_installed,
        gpu_name,
        gpu_vram_gb,
        gpu_driver,
        ram_total_gb,
        ram_free_gb,
        pagefile_gb,
        cpu_threads: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8),
        c_free_gb,
        d_free_gb,
        cache_size_mb,
        game_found,
        larp_found,
        game_running: running,
        running_from_zip,
        issues_count,
        checks,
    }
}

#[tauri::command]
async fn is_game_running(state: State<'_, AppState>) -> Result<bool, String> {
    let saved_pid = state.game_pid.lock().ok().and_then(|g| *g);
    let Some(pid) = saved_pid else {
        return Ok(false);
    };
    let running = tauri::async_runtime::spawn_blocking(move || {
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    if !running {
        if let Ok(mut g) = state.game_pid.lock() {
            if *g == Some(pid) {
                *g = None;
            }
        }
    }
    Ok(running)
}

#[cfg(target_os = "windows")]
extern "system" {
    fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
}

fn list_fixed_drive_roots() -> Vec<PathBuf> {
    let mut non_c = Vec::new();
    let mut c_drive = Vec::new();
    #[cfg(target_os = "windows")]
    {
        for letter in b'C'..=b'Z' {
            let root_str = format!("{}:\\", letter as char);
            let wide: Vec<u16> = root_str.encode_utf16().chain(std::iter::once(0)).collect();
            let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
            // DRIVE_FIXED == 3
            if kind == 3 {
                let p = PathBuf::from(&root_str);
                if p.exists() {
                    if letter == b'C' {
                        c_drive.push(p);
                    } else {
                        non_c.push(p);
                    }
                }
            }
        }
    }
    non_c.extend(c_drive);
    non_c
}

fn should_skip_scan_dir(name_lower: &str) -> bool {
    matches!(
        name_lower,
        "windows"
            | "programdata"
            | "appdata"
            | "$recycle.bin"
            | "system volume information"
            | "recovery"
            | "$winreagent"
            | "perflogs"
            | "msocache"
            | "node_modules"
            | ".git"
            | "windowsapps"
            | "common files"
            | "package cache"
            | "intel"
            | "amd"
            | "nvidia"
            | "drivers"
            | "winsxs"
    ) || name_lower.starts_with('$')
}

fn has_game_exe(dir: &Path) -> bool {
    dir.join("game_scarlett_master.exe").is_file()
}

fn resolve_game_dir_candidate(dir: &Path) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    if has_game_exe(dir) {
        return Some(dir.to_path_buf());
    }
    // Check common immediate subfolders first
    for sub in ["_game", "Game", "game", "Content", "content", "bin", "build"] {
        let cand = dir.join(sub);
        if has_game_exe(&cand) {
            return Some(cand);
        }
    }
    // Check up to 2 levels deep inside the chosen folder
    let mut queue = std::collections::VecDeque::new();
    queue.push_back((dir.to_path_buf(), 0u8));
    let mut visited = 0usize;
    while let Some((cur, depth)) = queue.pop_front() {
        if depth >= 2 || visited >= 400 {
            continue;
        }
        let Ok(entries) = fs::read_dir(&cur) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_dir() {
                continue;
            }
            if entry
                .path()
                .symlink_metadata()
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                continue;
            }
            visited += 1;
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if should_skip_scan_dir(&name) {
                continue;
            }
            if has_game_exe(&p) {
                return Some(p);
            }
            if depth + 1 < 2 {
                queue.push_back((p, depth + 1));
            }
        }
    }
    None
}

#[tauri::command]
fn resolve_game_folder(selected_dir: String) -> Option<String> {
    let trimmed = selected_dir.trim();
    if trimmed.is_empty() {
        return None;
    }
    resolve_game_dir_candidate(Path::new(trimmed)).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
async fn auto_detect_game_dir(deep: bool) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = Instant::now();
        let drives = list_fixed_drive_roots();
        let mut queue: std::collections::VecDeque<(PathBuf, u8)> = std::collections::VecDeque::new();

        if !deep {
            // Tier 1: Fast startup scan (<0.4s) across fixed drives & common game folders (depth <= 3)
            let common_roots = [
                "Games",
                "Game",
                "PC Games",
                "XboxGames",
                "SteamLibrary",
                "SteamLibrary\\steamapps\\common",
                "Program Files",
                "Program Files (x86)",
            ];
            for drive in &drives {
                if has_game_exe(drive) {
                    return Some(drive.to_string_lossy().to_string());
                }
                for rel in &common_roots {
                    let p = drive.join(rel);
                    if p.is_dir() {
                        if has_game_exe(&p) {
                            return Some(p.to_string_lossy().to_string());
                        }
                        queue.push_back((p, 0));
                    }
                }
                // On non-C drives, also seed top-level folders (e.g. D:\MyGame\_game)
                let is_c = drive
                    .to_string_lossy()
                    .to_uppercase()
                    .starts_with("C:");
                if !is_c {
                    if let Ok(entries) = fs::read_dir(drive) {
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if !p.is_dir() {
                                continue;
                            }
                            let name = entry.file_name().to_string_lossy().to_lowercase();
                            if should_skip_scan_dir(&name) {
                                continue;
                            }
                            if has_game_exe(&p) {
                                return Some(p.to_string_lossy().to_string());
                            }
                            queue.push_back((p, 1));
                        }
                    }
                }
            }
            if let Ok(profile) = std::env::var("USERPROFILE") {
                for sub in ["Downloads", "Desktop", "Games", "Documents"] {
                    let p = PathBuf::from(&profile).join(sub);
                    if p.is_dir() {
                        if has_game_exe(&p) {
                            return Some(p.to_string_lossy().to_string());
                        }
                        queue.push_back((p, 1));
                    }
                }
            }

            let max_depth = 3u8;
            let max_dirs = 6_000usize;
            let mut visited = 0usize;
            while let Some((cur, depth)) = queue.pop_front() {
                if visited >= max_dirs || start.elapsed().as_millis() > 1500 {
                    break;
                }
                if depth >= max_depth {
                    continue;
                }
                let Ok(entries) = fs::read_dir(&cur) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.symlink_metadata()
                        .map(|m| m.file_type().is_symlink() || !m.is_dir())
                        .unwrap_or(true)
                    {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if should_skip_scan_dir(&name) {
                        continue;
                    }
                    visited += 1;
                    if has_game_exe(&p) {
                        return Some(p.to_string_lossy().to_string());
                    }
                    if depth + 1 < max_depth {
                        queue.push_back((p, depth + 1));
                    }
                }
            }
            None
        } else {
            // Tier 2: Deeper recursive BFS across all fixed drives (up to depth 6, capped at 12s / 80k dirs)
            for drive in drives {
                if has_game_exe(&drive) {
                    return Some(drive.to_string_lossy().to_string());
                }
                queue.push_back((drive, 0));
            }
            let max_depth = 6u8;
            let max_dirs = 80_000usize;
            let mut visited = 0usize;
            while let Some((cur, depth)) = queue.pop_front() {
                if visited >= max_dirs || start.elapsed().as_secs() >= 12 {
                    break;
                }
                if depth >= max_depth {
                    continue;
                }
                let Ok(entries) = fs::read_dir(&cur) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.symlink_metadata()
                        .map(|m| m.file_type().is_symlink() || !m.is_dir())
                        .unwrap_or(true)
                    {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if should_skip_scan_dir(&name) {
                        continue;
                    }
                    visited += 1;
                    if has_game_exe(&p) {
                        return Some(p.to_string_lossy().to_string());
                    }
                    if depth + 1 < max_depth {
                        queue.push_back((p, depth + 1));
                    }
                }
            }
            None
        }
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
async fn pick_folder(title: String, initial_dir: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dlg = rfd::FileDialog::new().set_title(&title);
        if let Some(dir) = initial_dir {
            let p = PathBuf::from(&dir);
            if p.exists() {
                dlg = dlg.set_directory(p);
            }
        }
        dlg.pick_folder().map(|p| p.to_string_lossy().to_string())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
async fn pick_file(
    title: String,
    filter_name: String,
    extensions: Vec<String>,
    initial_dir: Option<String>,
) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ext_refs: Vec<&str> = extensions.iter().map(|s| s.as_str()).collect();
        let mut dlg = rfd::FileDialog::new()
            .set_title(&title)
            .add_filter(&filter_name, &ext_refs);
        if let Some(dir) = initial_dir {
            let p = PathBuf::from(&dir);
            if p.exists() {
                dlg = dlg.set_directory(p);
            }
        }
        dlg.pick_file().map(|p| p.to_string_lossy().to_string())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
fn open_in_explorer(path: String) -> ActionResult {
    let p = PathBuf::from(&path);
    if !p.exists() {
        let _ = fs::create_dir_all(&p);
    }
    match Command::new("explorer.exe").arg(&p).spawn() {
        Ok(_) => ActionResult {
            ok: true,
            message: format!("Opened {}", p.display()),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Could not open Explorer: {e}"),
        },
    }
}

#[tauri::command]
async fn open_url(url: String) -> ActionResult {
    let u = url.replace('\'', "''");
    let _ = tauri::async_runtime::spawn_blocking(move || {
        run_ps(&format!("Start-Process '{u}'"));
    })
    .await;
    ActionResult {
        ok: true,
        message: "Opened link in browser".into(),
    }
}

#[tauri::command]
fn launch_game(cfg: WhiskeyConfig, state: State<AppState>, app: AppHandle) -> ActionResult {
    let mut root = PathBuf::from(&cfg.runtime_root);
    if !resolve_larp_exe(&root).exists() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if resolve_larp_exe(dir).exists() {
                    root = dir.to_path_buf();
                }
            }
        }
    }
    let larp_exe = resolve_larp_exe(&root);
    if !larp_exe.exists() {
        return ActionResult {
            ok: false,
            message: format!(
                "larp.exe not found in {}. Extract the full Whiskey ZIP or restore larp.exe from Windows Defender.",
                root.display()
            ),
        };
    }
    let game_exe = PathBuf::from(&cfg.game_dir).join("game_scarlett_master.exe");
    if !game_exe.exists() {
        return ActionResult {
            ok: false,
            message: format!("game_scarlett_master.exe not found in {}", cfg.game_dir),
        };
    }

    let cache_dir = resolve_cache_dir(&cfg);
    let data_dir = resolve_data_dir(&cfg);
    let logs_dir = root.join("logs");
    let _ = fs::create_dir_all(&cache_dir);
    let _ = fs::create_dir_all(&data_dir);
    let _ = fs::create_dir_all(&logs_dir);

    let mut cmd = Command::new(&larp_exe);
    cmd.current_dir(&root);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.arg("run").arg(&game_exe).arg("--execute");
    if cfg.console == "series-s" {
        cmd.args(["--console", "series-s"]);
    }
    if cfg.stream_budget != "Auto" && cfg.stream_budget != "default" {
        if let Ok(mb) = cfg.stream_budget.trim().parse::<u32>() {
            if mb >= 1024 {
                cmd.args(["--stream-budget", &mb.to_string()]);
            }
        }
    }
    if cfg.card_budget != "Auto" && cfg.card_budget != "default" {
        if let Ok(mb) = cfg.card_budget.trim().parse::<u32>() {
            if mb >= 2048 {
                cmd.args(["--card-budget", &mb.to_string()]);
            }
        }
    }
    cmd.arg("--");
    if cfg.skip_intro {
        cmd.arg("-skipToIIS");
    }

    // Core paths
    cmd.env("LARP_GAME_DIR", &cfg.game_dir);
    cmd.env("LARP_CACHE_DIR", &cache_dir);
    cmd.env("LARP_DATA_DIR", &data_dir);
    cmd.env("LARP_DLSS_PATH", resolve_runtime_subdir(&root, "dlss"));
    let fsr_dir = resolve_runtime_subdir(&root, "fsr");
    if EDITION == "amd" || dir_has_dll(&fsr_dir, 2) {
        cmd.env("LARP_FSR_PATH", &fsr_dir);
    }
    let lw_dir = resolve_runtime_subdir(&root, "dlss-latewarp");
    if lw_dir.exists() {
        cmd.env("LARP_LATEWARP_PATH", &lw_dir);
    }
    if !cfg.streamline_dir.trim().is_empty() {
        cmd.env("LARP_STREAMLINE_DIR", cfg.streamline_dir.trim());
    } else {
        let sl_dir = resolve_runtime_subdir(&root, "streamline");
        if sl_dir.exists() {
            cmd.env("LARP_STREAMLINE_DIR", &sl_dir);
        }
    }
    if !cfg.controls_ini.trim().is_empty() {
        cmd.env("LARP_CONTROLS_INI", cfg.controls_ini.trim());
    }
    let sr_dir = resolve_shader_replace(&root);
    if sr_dir.exists() {
        cmd.env("LARP_SHADER_REPLACE", &sr_dir);
    }

    // Sync all LARP [picture] options directly to settings.ini so F10 stays unlocked
    // and two-way synchronized with Whiskey Launcher (no env-lock conflicts).
    let _ = sync_picture_to_settings_ini(&cfg);
    let _ = sync_menu_style_to_ini(&cfg);

    // Graphics & HUD (launch-only / overlay-cosmetic envs; F10 [picture] options live in settings.ini)
    // v0.8.1 Auto + Ultrawide fix: when resolution is "auto" / "default" / empty, omit
    // LARP_RESOLUTION so native ultrawide displays (3840x1600, 5120x2160, 5120x1440) work
    // automatically without being clamped down to 3440x1440.
    let res_trimmed = cfg.resolution.trim();
    if !res_trimmed.is_empty()
        && !res_trimmed.eq_ignore_ascii_case("auto")
        && !res_trimmed.eq_ignore_ascii_case("default")
    {
        cmd.env("LARP_RESOLUTION", res_trimmed);
    }
    cmd.env("LARP_DISPLAY_MODE", &cfg.display_mode);
    if cfg.display_mode == "borderless" {
        cmd.env("LARP_BORDERLESS_EXACT", "1");
    }
    if cfg.stretch {
        cmd.env("LARP_STRETCH", "1");
    }
    if cfg.hdr {
        cmd.env("LARP_HDR", "1");
        cmd.env("LARP_HDR_PAPER_WHITE", &cfg.hdr_paper_white);
    }
    cmd.env("LARP_PERF_OVERLAY", &cfg.perf_overlay);
    cmd.env("LARP_PANEL_CORNER", &cfg.panel_corner);
    cmd.env("LARP_PANEL_SCALE", &cfg.panel_scale);
    cmd.env("LARP_PANEL_OPACITY", &cfg.panel_opacity);
    cmd.env("LARP_PANEL_COLOR", &cfg.panel_color);
    cmd.env("LARP_PANEL_SMALL_DETAIL", if cfg.panel_small_detail { "1" } else { "0" });
    cmd.env("LARP_NO_ADVISOR", if cfg.advisor { "0" } else { "1" });

    // Upscaling & Frame Gen: only pass env vars for values outside settings.ini's
    // fixed F10 choices (e.g. custom scale 0.5333 or Uncap/240 FPS).
    let fps_val = if cfg.fps_cap.eq_ignore_ascii_case("Uncap") {
        "240"
    } else {
        cfg.fps_cap.trim()
    };
    if !matches!(fps_val, "30" | "40" | "60" | "120") && !fps_val.is_empty() {
        cmd.env("LARP_FRAME_RATE", fps_val);
    }
    if cfg.upscaler != "off" && upscaler_scale_to_ini(&cfg.upscaler_scale).is_none() {
        cmd.env("LARP_UPSCALER_SCALE", cfg.upscaler_scale.trim());
    }
    if cfg.upscaler == "dlss" {
        if cfg.dlss_preset == "Default" || cfg.dlss_preset.trim().is_empty() {
            let scale_f: f32 = cfg.upscaler_scale.trim().parse().unwrap_or(0.58);
            let auto_preset = if scale_f <= 0.38 {
                "L"
            } else if scale_f <= 0.55 {
                "M"
            } else {
                "K"
            };
            cmd.env("LARP_DLSS_PRESET", auto_preset);
        } else {
            cmd.env("LARP_DLSS_PRESET", &cfg.dlss_preset);
        }
    }

    // Intel XeSS / XeSS-FG runtime folder (`xess\` beside exe)
    let xess_dir = root.join("xess");
    let xess_path_opt = if xess_dir.join("libxess.dll").is_file() || xess_dir.join("libxess_fg.dll").is_file() {
        Some(xess_dir.clone())
    } else if root.join("libxess.dll").is_file() || root.join("libxess_fg.dll").is_file() {
        Some(root.clone())
    } else {
        None
    };
    if let Some(ref xp) = xess_path_opt {
        cmd.env("LARP_XESS_PATH", xp);
    }

    // Intel XeSS Frame Generation (2x-4x swapchain proxy; skips Streamline & MFG Unlocker)
    let xess_fg_mult: Option<&str> = if cfg.frame_generator == "xess" {
        match cfg.frame_gen.as_str() {
            "2x" => Some("2"),
            "3x" => Some("3"),
            "4x" | "5x" | "6x" => Some("4"),
            _ => None,
        }
    } else {
        None
    };

    if let Some(mult) = xess_fg_mult {
        cmd.env("LARP_XESS_FG", mult);
        cmd.env("LARP_MFG_UNLOCKER", "0");
    } else {
        // Enforce FG lock when MFG Unlocker is unavailable or on AMD Edition
        let mfg_dll_path = if EDITION != "amd" && cfg.mfg_unlocker {
            resolve_mfg_dll_path(&root)
        } else {
            None
        };
        let mfg_ready = mfg_dll_path.is_some();
        let effective_fg = match cfg.frame_gen.as_str() {
            "3x" | "4x" | "5x" | "6x" if !mfg_ready && cfg.frame_generator != "mvfg" => "2x",
            other => other,
        };
        let backend = effective_fg_backend(EDITION == "amd", &cfg.fg_backend, mfg_ready, effective_fg);
        if effective_fg != "off" {
            cmd.env("LARP_FG_BACKEND", backend);
            cmd.env("LARP_PRESENT_QUEUE", "1");
        } else {
            cmd.env("LARP_FG_BACKEND", backend);
        }
        if backend == "streamline" && EDITION != "amd" {
            let fgc = cfg.fg_camera.trim();
            if matches!(fgc, "projection" | "real") {
                cmd.env("LARP_FG_CAMERA", fgc);
            }
        }
        if backend == "ngx" && EDITION != "amd" && cfg.mfg_unlocker {
            // Native NGX uses built-in Ada nvngx_dlssg.dll gate unlocker (never loads external winmm.dll -> avoids 0xBAD00001)
            cmd.env("LARP_MFG_UNLOCKER", "1");
        } else if let Some(ref dll_path) = mfg_dll_path {
            cmd.env("LARP_MFG_UNLOCKER", "1");
            cmd.env("LARP_MFG_UNLOCKER_DLL", dll_path);
        } else {
            cmd.env("LARP_MFG_UNLOCKER", "0");
        }
    }

    // Reflex 2 Frame Warp edge pad (frame_warp & frame_warp_reach live in settings.ini)
    if EDITION != "amd" && cfg.frame_warp && is_latewarp_installed(&root) {
        let ep = cfg.frame_warp_edge_pad.trim();
        if !ep.is_empty() && !ep.eq_ignore_ascii_case("auto") {
            cmd.env("LARP_FRAME_WARP_EDGE_PAD", ep);
        }
    }

    // DLSS 5 Neural Rendering (opt-in, default OFF; 0% overhead when disabled)
    if EDITION != "amd" && cfg.neural_rendering {
        cmd.env("LARP_DLSS_NR", "1");
        let nrs = cfg.neural_rendering_scale.trim();
        if matches!(nrs, "100%" | "75%" | "50%" | "25%") {
            cmd.env("LARP_DLSS_NR_SCALE", nrs);
        }
    }

    // AMD Edition: Ray Tracing Minimum Preset (prevents Radeon GPU TDR hangs)
    if EDITION == "amd" && cfg.amd_rt_min_preset {
        cmd.env("LARP_TIER_A_TUNE", "1");
        cmd.env("LARP_RT_TLAS_FAST_TRACE", "1");
    }

    // VISE toggle: VISE installs via xinput1_4.dll proxy beside larp.exe
    let bin_dir = resolve_larp_dir(&root);
    let xi_on = bin_dir.join("xinput1_4.dll");
    let xi_off = bin_dir.join("xinput1_4.dll.disabled");
    let xi_prep_bak = bin_dir.join("xinput1_4.dll.prep_bak");
    if !xi_on.exists() && xi_prep_bak.exists() {
        let _ = fs::rename(&xi_prep_bak, &xi_on);
    }
    let vise_installed = bin_dir.join(".vise-install-manifest.json").exists()
        || bin_dir.join("vise_core.dll").exists();
    if vise_installed {
        if cfg.vise_enabled {
            if !xi_on.exists() && xi_off.exists() {
                let _ = fs::rename(&xi_off, &xi_on);
            }
            ensure_vise_f4_hotkey(&bin_dir);
        } else if xi_on.exists() {
            let _ = fs::rename(&xi_on, &xi_off);
        }
    }

    // Core runtime performance flags
    cmd.env("LARP_KEEP_WORLD_LOAD", "1");
    if cfg.keep_drawn_pipelines {
        cmd.env("LARP_KEEP_DRAWN_PIPELINES", "1");
        if !cfg.whiskey_low_ram_12gb {
            cmd.env("LARP_QUAD_PREWARM", "1");
        }
    } else {
        cmd.env("LARP_KEEP_DRAWN_PIPELINES", "0");
    }
    cmd.env(
        "LARP_PRELOAD_NO_DEPTH",
        if cfg.whiskey_low_ram_12gb { "drawn" } else { "auto" },
    );
    if cfg.anti_freeze_wait {
        cmd.env("LARP_PIPELINE_WAIT_MS", "16");
    }
    if cfg.streamline_vram_guard || cfg.optimize_6gb_vram {
        cmd.env("LARP_STREAMLINE_VRAM_GUARD", "1");
    }
    if cfg.async_heap_reap {
        cmd.env("WHISKEY_ASYNC_HEAP_REAP", "1");
    }
    if cfg.dstorage_burst {
        cmd.env("WHISKEY_DSTORAGE_BURST", "1");
    }
    let mut owned_store_ids: Vec<&str> = Vec::new();
    if cfg.unlock_ultimate_edition {
        owned_store_ids.push("9PN4LLBR8RCH");
    }
    if cfg.unlock_vice_pack {
        owned_store_ids.push("9PLVSSH8849X");
    }
    if !owned_store_ids.is_empty() {
        cmd.env("LARP_OWNED", owned_store_ids.join(","));
    } else if cfg.unlock_dlc {
        cmd.env("WHISKEY_UNLOCK_DLC", "1");
    }
    if cfg.pipeline_workers != "Auto" {
        if let Ok(w) = cfg.pipeline_workers.trim().parse::<u32>() {
            cmd.env("LARP_PIPELINE_WORKERS", w.to_string());
        }
    }
    if cfg.dstorage_cache_gb != "Auto" {
        if let Ok(gb) = cfg.dstorage_cache_gb.trim().parse::<u32>() {
            cmd.env("LARP_DSTORAGE_CACHE_GB", gb.to_string());
        }
    }
    cmd.env("LARP_XMA_PRIORITY", "1");
    cmd.env("LARP_TITLE_WATCHDOG", "0");
    cmd.env("LARP_HOST_FLOAT", "1");
    cmd.env("LARP_ASYNC_RESIDENT", "1");
    cmd.env("LARP_SHED_DXIL", "1");

    // Whiskey Hardware Tuning
    cmd.env("LARP_UI_HALF", if cfg.ui_half_res { "1" } else { "0" });
    match cfg.shader_rt_profile.as_str() {
        "extreme" => {
            cmd.env("LARP_EXTREME_TUNE", "1");
        }
        "balanced" => {
            if cfg.optimize_6gb_vram {
                cmd.env("LARP_TIER_A_TUNE", "1");
            }
        }
        _ => {}
    }
    if cfg.vol_raymarch_low {
        cmd.env("LARP_VOL_RAYMARCH_LOW", "1");
    }
    if cfg.alpha_trans_low {
        cmd.env("LARP_ALPHA_TRANS_LOW", "1");
    }
    if cfg.rt_fast_trace {
        cmd.env("LARP_RT_TLAS_FAST_TRACE", "1");
    }
    if let Ok(mb) = cfg.inflate_cache_mb.trim().parse::<u32>() {
        cmd.env("LARP_INFLATE_CACHE_MB", mb.to_string());
    }
    if cfg.kept_mips_mb != "Auto" {
        if let Ok(mb) = cfg.kept_mips_mb.trim().parse::<u32>() {
            cmd.env("LARP_KEPT_MIPS_MB", mb.to_string());
        }
    }
    if cfg.whiskey_low_ram_12gb || cfg.optimize_6gb_vram {
        cmd.env("LARP_SEND_AS_PREPARED", "0");
    }
    if cfg.whiskey_low_ram_12gb {
        cmd.env("LARP_WHISKEY_LOW_RAM", "1");
        cmd.env("LARP_DRIVER_CACHE_QUIET", "1");
        cmd.env("LARP_DSTORAGE_STAGING_MB", "48");
        let logical_cpus = std::thread::available_parallelism().map_or(4, |n| n.get());
        cmd.env("LARP_DSTORAGE_WORKERS", if logical_cpus >= 12 { "6" } else { "4" });
        if cfg.dstorage_cache_gb == "Auto" {
            cmd.env("LARP_DSTORAGE_CACHE_GB", "2");
        }
    }

    // Controls
    cmd.env("LARP_CONTROLS", &cfg.controls_mode);
    cmd.env("LARP_PROMPTS", &cfg.prompts);
    cmd.env("LARP_MOUSE_SENS", &cfg.mouse_sens);
    cmd.env("LARP_MOUSE_INVERT_Y", if cfg.invert_y { "1" } else { "0" });
    cmd.env(
        "LARP_WHEEL_SCROLL_INVERT",
        if cfg.wheel_invert { "1" } else { "0" },
    );
    cmd.env("LARP_VEHICLE_AUTO_CENTER", &cfg.vehicle_auto_center);
    if cfg.keyboard_driving.eq_ignore_ascii_case("on") {
        cmd.env("LARP_KEYBOARD_DRIVING", "1");
    } else if cfg.keyboard_driving.eq_ignore_ascii_case("off") {
        cmd.env("LARP_KEYBOARD_DRIVING", "0");
    }
    if cfg.hide_pad_cursor {
        cmd.env("LARP_MAP_MOUSE", "0");
    }
    if cfg.dualsense {
        cmd.env("LARP_DS_TRIGGERS", "1");
        // Auto-standby haptics: activates only when a Sony DualSense (VID 0x054C) is
        // connected so Xbox/GameSir controllers keep normal native rumble.
        cmd.env("LARP_DS_HAPTICS", "auto");
        cmd.env("LARP_DS_TRIGGER_STRENGTH", &cfg.ds_trigger_strength);
        cmd.env("LARP_DS_LIGHTBAR", &cfg.ds_lightbar);
        cmd.env("LARP_HAPTICS_GAIN_DB", &cfg.haptics_gain);
    } else {
        cmd.env("LARP_DUALSENSE", "0");
        cmd.env("LARP_DS_TRIGGERS", "0");
        cmd.env("LARP_DS_HAPTICS", "0");
    }

    // Advanced
    cmd.env("LARP_WHISKEY_VERSION", CURRENT_VERSION);
    if cfg.trainer {
        cmd.env("LARP_TRAINER", "1");
    }
    if cfg.weather_fix {
        cmd.env("LARP_WEATHER_FIX", "1");
    }
    if cfg.rain_fix {
        cmd.env("LARP_RAIN_FIX", "1");
    }
    if cfg.force_af != "0" && !cfg.force_af.trim().is_empty() {
        cmd.env("LARP_FORCE_AF", cfg.force_af.trim());
    }
    if cfg.no_tearing {
        cmd.env("LARP_NO_TEARING", "1");
    }
    let gl = cfg.game_locale.trim();
    let want_id = gl.eq_ignore_ascii_case("id-id") || gl.eq_ignore_ascii_case("id");
    let backup_present = Path::new(&cfg.game_dir).join(R709_BACKUP_NAME).is_file();
    if want_id && !backup_present {
        let res = sync_r709_for_locale(&root.to_string_lossy(), &cfg.game_dir, gl);
        if !res.ok {
            return res;
        }
    } else if !want_id && backup_present {
        let res = sync_r709_for_locale(&root.to_string_lossy(), &cfg.game_dir, gl);
        if !res.ok {
            return res;
        }
    }
    if !gl.is_empty() && !gl.eq_ignore_ascii_case("auto") {
        cmd.env("LARP_GAME_LOCALE", gl);
    }

    // Custom switches
    for line in cfg.extra_switches.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let full_key = if key.starts_with("LARP_") {
                key.to_string()
            } else {
                format!("LARP_{key}")
            };
            cmd.env(full_key, v.trim());
        }
    }

    let log_file_path = logs_dir.join("play.log");
    if let Ok(log_file) = fs::File::create(&log_file_path) {
        if let Ok(err_file) = log_file.try_clone() {
            cmd.stdout(log_file).stderr(err_file);
        }
    }

    match cmd.spawn() {
        Ok(child) => {
            let pid = child.id();
            *state.game_pid.lock().unwrap() = Some(pid);
            let _ = save_config(cfg.clone());

            match cfg.after_launch.as_str() {
                "close" => app.exit(0),
                "minimize" => {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.minimize();
                    }
                }
                _ => {}
            }

            ActionResult {
                ok: true,
                message: format!("Game started (PID {pid})"),
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: format!("Failed to start runtime: {e}"),
        },
    }
}

#[tauri::command]
async fn stop_game(state: State<'_, AppState>) -> Result<ActionResult, String> {
    let saved = state.game_pid.lock().ok().and_then(|mut g| g.take());
    if let Some(pid) = saved {
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/F", "/T"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        })
        .await;
        return Ok(ActionResult {
            ok: true,
            message: format!("Stopped process {pid}"),
        });
    }
    let _ = tauri::async_runtime::spawn_blocking(|| {
        let _ = Command::new("taskkill")
            .args(["/IM", "larp.exe", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    })
    .await;
    Ok(ActionResult {
        ok: true,
        message: "Stopped game runtime".into(),
    })
}

// ---------------- Prepare Shaders ----------------

fn parse_prepare_line(line: &str, st: &mut PrepareStatus) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return;
    }
    // Strip ANSI escape sequences for clean UI display
    let mut clean = String::with_capacity(trimmed.len());
    let mut chars = trimmed.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&nc) = chars.next().as_ref() {
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
        } else {
            clean.push(c);
        }
    }
    let clean = clean.trim().to_string();
    if clean.is_empty() {
        return;
    }
    st.last_line = clean.clone();

    // Parse "queued=60619" or "listed=60619"
    for token in clean.split_whitespace() {
        if let Some(v) = token.strip_prefix("queued=").or_else(|| token.strip_prefix("listed=")) {
            let digits: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(tot) = digits.parse::<u32>() {
                if tot > st.total {
                    st.total = tot;
                }
            }
        } else if let Some(v) = token.strip_prefix("made=").or_else(|| token.strip_prefix("done=")) {
            let digits: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(cur) = digits.parse::<u32>() {
                if cur > st.compiled {
                    st.compiled = cur;
                }
            }
        } else if let Some((a, b)) = token.split_once('/') {
            let a_clean: String = a.chars().filter(|c| c.is_ascii_digit()).collect();
            let b_clean: String = b.chars().filter(|c| c.is_ascii_digit()).collect();
            if let (Ok(cur), Ok(tot)) = (a_clean.parse::<u32>(), b_clean.parse::<u32>()) {
                if tot > 10 && cur <= tot {
                    st.compiled = cur;
                    st.total = tot;
                }
            }
        }
    }

    if st.total > 0 {
        st.percent = ((st.compiled as f32 / st.total as f32) * 100.0).clamp(3.0, 99.0);
    } else {
        st.percent = (st.percent + 0.4).min(92.0);
    }
}

#[tauri::command]
fn start_prepare_shaders(cfg: WhiskeyConfig, state: State<AppState>) -> ActionResult {
    {
        let st = state.prepare_status.lock().unwrap();
        if st.running {
            return ActionResult {
                ok: false,
                message: "Shader preparation is already running.".into(),
            };
        }
    }

    let mut root = PathBuf::from(&cfg.runtime_root);
    if !resolve_larp_exe(&root).exists() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if resolve_larp_exe(dir).exists() {
                    root = dir.to_path_buf();
                }
            }
        }
    }
    let larp_exe = resolve_larp_exe(&root);
    let game_exe = PathBuf::from(&cfg.game_dir).join("game_scarlett_master.exe");
    if !larp_exe.exists() {
        return ActionResult {
            ok: false,
            message: format!(
                "larp.exe not found in {}. Extract the full Whiskey ZIP or restore larp.exe from Windows Defender.",
                root.display()
            ),
        };
    }
    if !game_exe.exists() {
        return ActionResult {
            ok: false,
            message: "game_scarlett_master.exe not found".into(),
        };
    }
    let sr_dir_check = resolve_shader_replace(&root);
    let sr_has_files = sr_dir_check.exists()
        && fs::read_dir(&sr_dir_check)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
    if !sr_has_files {
        return ActionResult {
            ok: false,
            message: format!(
                "Missing shader-replace folder in {}. Extract the full Whiskey ZIP (including shader-replace) into your Whiskey folder.",
                root.display()
            ),
        };
    }

    let cache_dir = resolve_cache_dir(&cfg);
    let data_dir = resolve_data_dir(&cfg);
    let logs_dir = root.join("logs");
    let _ = fs::create_dir_all(&cache_dir);
    let _ = fs::create_dir_all(&data_dir);
    let _ = fs::create_dir_all(&logs_dir);

    // Temporarily disable VISE proxy (xinput1_4.dll) during Prepare Shaders so
    // vise-menu.asi cannot crash on DLL_PROCESS_DETACH at 99% completion.
    let larp_dir = resolve_larp_dir(&root);
    let xi_on = larp_dir.join("xinput1_4.dll");
    let xi_prep_bak = larp_dir.join("xinput1_4.dll.prep_bak");
    let vise_stashed = if xi_on.exists() {
        fs::rename(&xi_on, &xi_prep_bak).is_ok()
    } else {
        false
    };

    let prep_log = fs::File::create(logs_dir.join("play.log"))
        .ok()
        .map(|f| Arc::new(Mutex::new(f)));

    let mut cmd = Command::new(&larp_exe);
    cmd.current_dir(&root);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.arg("run").arg(&game_exe).arg("--execute");
    if cfg.console == "series-s" {
        cmd.args(["--console", "series-s"]);
    }
    cmd.env("LARP_PRELOAD", "1")
        .env("LARP_GAME_DIR", &cfg.game_dir)
        .env("LARP_CACHE_DIR", &cache_dir)
        .env("LARP_DATA_DIR", &data_dir)
        .env("LARP_DLSS_PATH", resolve_runtime_subdir(&root, "dlss"))
        .env("LARP_UPSCALER", &cfg.upscaler)
        .env("LARP_TEXTURE_DETAIL", &cfg.texture_detail)
        .env("LARP_UI_HALF", if cfg.ui_half_res { "1" } else { "0" })
        .env("LARP_HOST_FLOAT", "1")
        .env("LARP_SHED_DXIL", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let prep_fsr_dir = resolve_runtime_subdir(&root, "fsr");
    if EDITION == "amd" || dir_has_dll(&prep_fsr_dir, 2) {
        cmd.env("LARP_FSR_PATH", &prep_fsr_dir);
    }

    let prep_res = cfg.resolution.trim();
    if !prep_res.is_empty()
        && !prep_res.eq_ignore_ascii_case("auto")
        && !prep_res.eq_ignore_ascii_case("default")
    {
        cmd.env("LARP_RESOLUTION", prep_res);
    }

    let sr_dir = resolve_shader_replace(&root);
    if sr_dir.exists() {
        cmd.env("LARP_SHADER_REPLACE", &sr_dir);
    }
    if cfg.whiskey_low_ram_12gb {
        cmd.env("LARP_WHISKEY_LOW_RAM", "1");
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            if vise_stashed && xi_prep_bak.exists() && !xi_on.exists() {
                let _ = fs::rename(&xi_prep_bak, &xi_on);
            }
            return ActionResult {
                ok: false,
                message: format!("Failed to start shader prep: {e}"),
            };
        }
    };

    let pid = child.id();
    let now = Instant::now();
    *state.prepare_pid.lock().unwrap() = Some(pid);
    *state.prepare_started.lock().unwrap() = Some(now);
    {
        let mut st = state.prepare_status.lock().unwrap();
        *st = PrepareStatus {
            running: true,
            done: false,
            ok: false,
            compiled: 0,
            total: 0,
            percent: 2.0,
            elapsed_sec: 0,
            last_line: "Loading pipeline catalog (LARP_PRELOAD=1)...".into(),
            summary: String::new(),
        };
    }

    let status_arc = Arc::clone(&state.prepare_status);
    let pid_arc = Arc::clone(&state.prepare_pid);
    let started_arc = Arc::clone(&state.prepare_started);

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let out_handle = stdout.map(|out| {
        let st_clone = Arc::clone(&status_arc);
        let log_clone = prep_log.clone();
        std::thread::spawn(move || {
            use std::io::Write;
            for line in BufReader::new(out).lines().flatten() {
                if let Some(ref lf) = log_clone {
                    if let Ok(mut f) = lf.lock() {
                        let _ = writeln!(f, "{line}");
                    }
                }
                let mut st = st_clone.lock().unwrap();
                parse_prepare_line(&line, &mut st);
            }
        })
    });
    let err_handle = stderr.map(|err| {
        let st_clone = Arc::clone(&status_arc);
        let log_clone = prep_log.clone();
        std::thread::spawn(move || {
            use std::io::Write;
            for line in BufReader::new(err).lines().flatten() {
                if let Some(ref lf) = log_clone {
                    if let Ok(mut f) = lf.lock() {
                        let _ = writeln!(f, "{line}");
                    }
                }
                let mut st = st_clone.lock().unwrap();
                parse_prepare_line(&line, &mut st);
            }
        })
    });

    std::thread::spawn(move || {
        let exit_ok = child.wait().map(|s| s.success()).unwrap_or(false);
        if let Some(h) = out_handle {
            let _ = h.join();
        }
        if let Some(h) = err_handle {
            let _ = h.join();
        }
        if vise_stashed && xi_prep_bak.exists() && !xi_on.exists() {
            let _ = fs::rename(&xi_prep_bak, &xi_on);
        }
        *pid_arc.lock().unwrap() = None;
        *started_arc.lock().unwrap() = None;
        let elapsed = now.elapsed().as_secs();
        let mut st = status_arc.lock().unwrap();
        st.running = false;
        st.done = true;
        st.ok = exit_ok;
        st.elapsed_sec = elapsed;
        if exit_ok {
            st.percent = 100.0;
            st.summary = format!("Shaders prepared cleanly in {}s.", elapsed);
        } else {
            let reason = st.last_line.trim();
            if !reason.is_empty()
                && !reason.starts_with("Loading pipeline catalog")
            {
                st.summary = format!("Stopped: {reason}");
            } else {
                st.summary = "Shader preparation stopped or cancelled.".into();
            }
        }
    });

    ActionResult {
        ok: true,
        message: "Shader preparation started".into(),
    }
}

#[tauri::command]
fn get_prepare_status(state: State<AppState>) -> PrepareStatus {
    let mut st = state.prepare_status.lock().unwrap().clone();
    if st.running {
        if let Some(t0) = *state.prepare_started.lock().unwrap() {
            st.elapsed_sec = t0.elapsed().as_secs();
        }
    }
    st
}

#[tauri::command]
fn cancel_prepare_shaders(state: State<AppState>) -> ActionResult {
    if let Some(pid) = state.prepare_pid.lock().unwrap().take() {
        let _ = run_ps(&format!(
            "Stop-Process -Id {pid} -Force -ErrorAction SilentlyContinue"
        ));
    }
    let mut st = state.prepare_status.lock().unwrap();
    st.running = false;
    st.done = true;
    st.ok = false;
    st.summary = "Cancelled by user.".into();
    ActionResult {
        ok: true,
        message: "Cancelled shader preparation".into(),
    }
}

// ---------------- System Fixes ----------------

#[tauri::command]
async fn set_high_perf_gpu(runtime_root: String) -> ActionResult {
    let larp_exe = resolve_larp_exe(Path::new(&runtime_root));
    let p = larp_exe.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "New-Item -Path 'HKCU:\\Software\\Microsoft\\DirectX\\UserGpuPreferences' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\DirectX\\UserGpuPreferences' -Name '{p}' -Value 'GpuPreference=2;'"
    );
    let _ = tauri::async_runtime::spawn_blocking(move || run_ps(&ps)).await;
    ActionResult {
        ok: true,
        message: "High Performance GPU preference saved for runtime".into(),
    }
}

#[tauri::command]
async fn set_shader_heap(runtime_root: String, mb: u32) -> ActionResult {
    let larp_exe = resolve_larp_exe(Path::new(&runtime_root));
    if !larp_exe.exists() {
        return ActionResult {
            ok: false,
            message: "larp.exe not found".into(),
        };
    }
    let p = larp_exe.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "Start-Process -FilePath '{p}' -ArgumentList 'nv-profile','--mb','{mb}' -Verb RunAs -Wait"
    );
    let _ = tauri::async_runtime::spawn_blocking(move || run_ps(&ps)).await;
    ActionResult {
        ok: true,
        message: format!("NVIDIA Shader Heap set to {mb} MiB"),
    }
}

#[derive(Debug, Clone, Serialize)]
struct FixedDriveInfo {
    letter: String,
    label: String,
    free_gb: f64,
    total_gb: f64,
    has_pagefile: bool,
}

#[tauri::command]
async fn list_fixed_drives() -> Vec<FixedDriveInfo> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
$pfNames = @(Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue | ForEach-Object { $_.Name.Substring(0,2).ToUpper() })
$usbLetters = @()
try {
  $usbDisks = Get-Disk | Where-Object { $_.BusType -eq 'USB' }
  foreach ($d in $usbDisks) {
    $parts = Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue | Where-Object { $_.DriveLetter }
    foreach ($p in $parts) { $usbLetters += ($p.DriveLetter + ':').ToUpper() }
  }
} catch {}
$vols = Get-CimInstance Win32_LogicalDisk -Filter "DriveType=3" -ErrorAction SilentlyContinue | Where-Object { $usbLetters -notcontains $_.DeviceID.ToUpper() }
$res = @()
foreach ($v in $vols) {
  $res += [PSCustomObject]@{
    letter = $v.DeviceID.ToUpper()
    label = if ($v.VolumeName) { $v.VolumeName } else { 'Local Disk' }
    free_gb = [math]::Round($v.FreeSpace / 1GB, 1)
    total_gb = [math]::Round($v.Size / 1GB, 1)
    has_pagefile = ($pfNames -contains $v.DeviceID.ToUpper())
  }
}
$res | ConvertTo-Json -Compress
"#;
        let raw = run_ps(ps);
        if raw.is_empty() {
            return Vec::new();
        }
        let val: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
        let arr = match val {
            serde_json::Value::Array(a) => a,
            serde_json::Value::Object(_) => vec![val],
            _ => Vec::new(),
        };
        arr.into_iter()
            .filter_map(|v| {
                Some(FixedDriveInfo {
                    letter: v["letter"].as_str()?.to_string(),
                    label: v["label"].as_str().unwrap_or("Local Disk").to_string(),
                    free_gb: v["free_gb"].as_f64().unwrap_or(0.0),
                    total_gb: v["total_gb"].as_f64().unwrap_or(0.0),
                    has_pagefile: v["has_pagefile"].as_bool().unwrap_or(false),
                })
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
async fn apply_pagefile_setting(drive_letter: String, size_gb: u32) -> ActionResult {
    let dl = drive_letter.trim().to_uppercase();
    if dl.len() != 2 || !dl.ends_with(':') || !dl.chars().next().unwrap().is_ascii_alphabetic() {
        return ActionResult {
            ok: false,
            message: "Invalid drive letter selected.".into(),
        };
    }

    let tmp_ps1 = std::env::temp_dir().join("whiskey-set-pagefile.ps1");
    let err_txt = std::env::temp_dir().join("whiskey-set-pagefile.err");
    let _ = fs::remove_file(&err_txt);
    let err_esc = err_txt.to_string_lossy().replace('\'', "''");

    let script = if size_gb == 0 {
        format!(
            r#"
$ErrorActionPreference = 'Stop'
try {{
  $mm = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
  Set-ItemProperty -Path $mm -Name 'PagingFiles' -Type MultiString -Value ([string[]]@('?:\pagefile.sys'))
  try {{
    $cs = Get-CimInstance Win32_ComputerSystem
    Set-CimInstance -InputObject $cs -Property @{{ AutomaticManagedPagefile = $true }}
  }} catch {{}}
}} catch {{
  Set-Content -Path '{err_esc}' -Value $_.Exception.Message -Encoding UTF8
  exit 1
}}
"#
        )
    } else {
        let mb = size_gb * 1024;
        format!(
            r#"
$ErrorActionPreference = 'Stop'
try {{
  $vol = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='{dl}'"
  if (-not $vol) {{ throw "Drive {dl} not found." }}
  $freeMb = [math]::Floor($vol.FreeSpace / 1MB)
  $existingPfMb = 0
  try {{
    $pfCur = Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -like '{dl}\*' }}
    if ($pfCur) {{
      $existingPfMb = ($pfCur | Measure-Object -Property AllocatedBaseSize -Sum).Sum
    }}
  }} catch {{}}
  $availMb = $freeMb + [int]$existingPfMb
  if ($availMb -lt ({mb} + 2048)) {{
    $availGb = [math]::Round($availMb / 1024, 1)
    throw "Not enough space on {dl} ($availGb GB available including current pagefile; need {size_gb} GB + 2 GB headroom)."
  }}
  try {{
    $cs = Get-CimInstance Win32_ComputerSystem
    if ($cs.AutomaticManagedPagefile) {{
      Set-CimInstance -InputObject $cs -Property @{{ AutomaticManagedPagefile = $false }}
    }}
  }} catch {{}}
  $mm = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
  $entry = '{dl}\pagefile.sys {mb} {mb}'
  Set-ItemProperty -Path $mm -Name 'PagingFiles' -Type MultiString -Value ([string[]]@($entry))
  $verify = (Get-ItemProperty -Path $mm -Name 'PagingFiles').PagingFiles
  if (-not ($verify -contains $entry)) {{
    throw "Windows rejected writing PagingFiles registry entry."
  }}
}} catch {{
  Set-Content -Path '{err_esc}' -Value $_.Exception.Message -Encoding UTF8
  exit 1
}}
"#
        )
    };

    if let Err(e) = fs::write(&tmp_ps1, script) {
        return ActionResult {
            ok: false,
            message: format!("Failed to prepare pagefile script: {e}"),
        };
    }
    let p_esc = tmp_ps1.to_string_lossy().replace('\'', "''");
    let launch_ps = format!(
        "try {{ $p = Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{p_esc}' -Verb RunAs -Wait -PassThru; if ($p.ExitCode -eq 0) {{ 'OK' }} else {{ 'EXIT_' + $p.ExitCode }} }} catch {{ $_.Exception.Message }}"
    );
    let out = tauri::async_runtime::spawn_blocking(move || run_ps(&launch_ps))
        .await
        .unwrap_or_else(|e| format!("Task failed: {e}"));
    let detail_err = fs::read_to_string(&err_txt).unwrap_or_default().trim().to_string();
    let _ = fs::remove_file(&tmp_ps1);
    let _ = fs::remove_file(&err_txt);

    if out == "OK" {
        if size_gb == 0 {
            ActionResult {
                ok: true,
                message: "Pagefile set to Windows System Managed. Restart Windows to apply.".into(),
            }
        } else {
            ActionResult {
                ok: true,
                message: format!(
                    "Pagefile configured on {dl}\\pagefile.sys ({size_gb} GB). Restart Windows to apply."
                ),
            }
        }
    } else if !detail_err.is_empty() {
        ActionResult {
            ok: false,
            message: format!("Pagefile error: {detail_err}"),
        }
    } else {
        ActionResult {
            ok: false,
            message: format!("Pagefile update cancelled or failed ({out})."),
        }
    }
}

#[tauri::command]
async fn open_pagefile_settings() -> ActionResult {
    let _ = tauri::async_runtime::spawn_blocking(|| {
        run_ps("Start-Process -FilePath 'SystemPropertiesPerformance.exe' -Verb RunAs");
    })
    .await;
    ActionResult {
        ok: true,
        message: "Opened Windows Virtual Memory settings".into(),
    }
}

#[tauri::command]
async fn trim_background_ram() -> ActionResult {
    let msg = tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
$targets = @('NVIDIA Overlay', 'WidgetBoard', 'wallpaper64')
$freed = 0
$killed = @()
foreach ($t in $targets) {
  $procs = Get-Process -Name $t -ErrorAction SilentlyContinue
  if ($procs) {
    $mb = [math]::Round(($procs | Measure-Object WorkingSet64 -Sum).Sum / 1MB, 0)
    Stop-Process -Name $t -Force -ErrorAction SilentlyContinue
    $freed += $mb
    $killed += "$t (${mb} MB)"
  }
}
if ($killed.Count -eq 0) { 'No optional background bloat running.' } else { "Freed ~${freed} MB ($($killed -join ', '))" }
"#;
        run_ps(ps)
    })
    .await
    .unwrap_or_else(|_| "Completed RAM trim.".into());
    ActionResult { ok: true, message: msg }
}

// ---------------- Separate Popup Windows ----------------

#[tauri::command]
async fn open_popup_window(app: AppHandle, kind: String) -> ActionResult {
    let (label, title, mode, w, h) = match kind.as_str() {
        "prepare" => (
            "whiskey-prepare",
            "Whiskey — Preparing Shaders",
            "prepare",
            500.0,
            350.0,
        ),
        "update" => (
            "whiskey-update",
            "Whiskey — Check Update",
            "update",
            500.0,
            525.0,
        ),
        _ => {
            return ActionResult {
                ok: false,
                message: "Unknown popup kind".into(),
            }
        }
    };

    if let Some(existing) = app.get_webview_window(label) {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return ActionResult {
            ok: true,
            message: "Focused window".into(),
        };
    }

    let init_js = format!("window.__WHISKEY_POPUP_MODE = '{mode}';");
    match WebviewWindowBuilder::new(&app, label, WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(w, h)
        .resizable(false)
        .decorations(false)
        .shadow(true)
        .center()
        .background_color(tauri::window::Color(15, 14, 13, 255))
        .initialization_script(&init_js)
        .build()
    {
        Ok(_) => ActionResult {
            ok: true,
            message: "Opened window".into(),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Could not open window: {e}"),
        },
    }
}

// ---------------- Add-ons (VISE, MFG Unlocker & Custom Add-ons) ----------------

fn addon_dir(runtime_root: &str, addon_id: &str) -> PathBuf {
    let larp_dir = resolve_larp_dir(Path::new(runtime_root));
    match addon_id {
        "vise" => larp_dir.join("vise-bundle"),
        "mfg" => larp_dir.join("mfg"),
        custom => {
            let clean = custom.strip_prefix("custom:").unwrap_or(custom);
            larp_dir.join("addons").join(clean)
        }
    }
}

fn is_vise_installed(runtime_root: &str) -> bool {
    let target = resolve_larp_dir(Path::new(runtime_root));
    target.join(".vise-install-manifest.json").exists()
        && target.join("vise_core.dll").exists()
        && target.join("plugins").join("vise-menu.asi").exists()
}

#[tauri::command]
fn get_addons_status(runtime_root: String) -> Vec<AddonStatus> {
    let cfg = load_config();
    let defs = [
        ("mfg", "MFG Unlocker", cfg.mfg_unlocker),
        ("vise", "VISE Script Extender", cfg.vise_enabled),
    ];
    let mut out = Vec::new();
    for (id, name, enabled) in defs {
        let dir = addon_dir(&runtime_root, id);
        let (files_count, bytes) = count_files_and_bytes(&dir);
        let meta_path = dir.join(".whiskey-addon.json");
        let installed = if id == "vise" {
            is_vise_installed(&runtime_root)
        } else if id == "mfg" {
            is_mfg_installed(Path::new(&runtime_root))
        } else {
            files_count > 0
        };
        let version = fs::read_to_string(&meta_path)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v["version"].as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| {
                if installed {
                    "Installed".into()
                } else {
                    "Not installed".into()
                }
            });
        out.push(AddonStatus {
            id: id.into(),
            name: name.into(),
            installed,
            enabled,
            is_custom: false,
            version,
            files_count,
            size_kb: bytes / 1024,
            install_dir: dir.to_string_lossy().to_string(),
        });
    }

    // Scan custom user add-ons in addons\* (root layout or legacy bin\addons\*)
    let custom_root = resolve_larp_dir(Path::new(&runtime_root)).join("addons");
    if let Ok(entries) = fs::read_dir(&custom_root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let slug = entry.file_name().to_string_lossy().to_string();
            let (files_count, bytes) = count_files_and_bytes(&dir);
            let meta_path = dir.join(".whiskey-addon.json");
            let meta: serde_json::Value = fs::read_to_string(&meta_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            let name = meta["name"]
                .as_str()
                .unwrap_or(&slug)
                .to_string();
            let version = meta["version"]
                .as_str()
                .unwrap_or("Local Package")
                .to_string();
            let enabled = meta["enabled"].as_bool().unwrap_or(true);
            out.push(AddonStatus {
                id: format!("custom:{slug}"),
                name,
                installed: files_count > 0,
                enabled,
                is_custom: true,
                version,
                files_count,
                size_kb: bytes / 1024,
                install_dir: dir.to_string_lossy().to_string(),
            });
        }
    }
    out
}

#[tauri::command]
fn add_custom_addon(runtime_root: String, file_path: String) -> ActionResult {
    let src = PathBuf::from(&file_path);
    if !src.exists() {
        return ActionResult {
            ok: false,
            message: "Selected file does not exist".into(),
        };
    }
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "custom-addon".into());
    let slug: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    let slug = if slug.is_empty() { "custom-addon".into() } else { slug };

    let addon_id = format!("custom:{slug}");
    let res = install_addon_local(runtime_root.clone(), addon_id.clone(), file_path);
    if res.ok {
        let dest = addon_dir(&runtime_root, &addon_id);
        let meta = serde_json::json!({
            "name": stem,
            "version": "Custom Add-on",
            "source": "local",
            "enabled": true,
        });
        let _ = fs::write(dest.join(".whiskey-addon.json"), meta.to_string());
    }
    res
}

#[tauri::command]
fn toggle_custom_addon(runtime_root: String, addon_id: String, enabled: bool) -> ActionResult {
    let dir = addon_dir(&runtime_root, &addon_id);
    if !dir.exists() {
        return ActionResult {
            ok: false,
            message: "Add-on not found".into(),
        };
    }
    let meta_path = dir.join(".whiskey-addon.json");
    let mut meta: serde_json::Value = fs::read_to_string(&meta_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    meta["enabled"] = serde_json::Value::Bool(enabled);
    let _ = fs::write(&meta_path, meta.to_string());
    ActionResult {
        ok: true,
        message: if enabled { "Add-on enabled".into() } else { "Add-on disabled".into() },
    }
}

fn write_addon_meta(dir: &Path, version: &str, source: &str) {
    let meta = serde_json::json!({
        "version": version,
        "source": source,
    });
    let _ = fs::write(dir.join(".whiskey-addon.json"), meta.to_string());
}

fn extract_zip_into(zip_path: &Path, dest_dir: &Path) -> Result<usize, String> {
    let _ = fs::create_dir_all(dest_dir);
    let temp = std::env::temp_dir().join(format!(
        "whiskey-addon-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    let _ = fs::create_dir_all(&temp);
    let z = zip_path.to_string_lossy().replace('\'', "''");
    let t = temp.to_string_lossy().replace('\'', "''");
    let res = run_ps(&format!(
        "$ProgressPreference = 'SilentlyContinue'; try {{ Expand-Archive -LiteralPath '{z}' -DestinationPath '{t}' -Force; 'OK' }} catch {{ $_.Exception.Message }}"
    ));
    if res != "OK" {
        let _ = fs::remove_dir_all(&temp);
        return Err(format!("ZIP extract failed: {res}"));
    }

    // If zip contained a single top-level directory, unwrap it so files land directly in dest_dir
    let entries: Vec<PathBuf> = fs::read_dir(&temp)
        .map(|rd| rd.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    let copy_root = if entries.len() == 1 && entries[0].is_dir() {
        entries[0].clone()
    } else {
        temp.clone()
    };

    let count = copy_dir_recursive(&copy_root, dest_dir).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&temp);
    Ok(count)
}

#[tauri::command]
fn install_addon_local(
    runtime_root: String,
    addon_id: String,
    file_path: String,
) -> ActionResult {
    let src = PathBuf::from(&file_path);
    if !src.exists() {
        return ActionResult {
            ok: false,
            message: "Selected file does not exist".into(),
        };
    }
    let dest = addon_dir(&runtime_root, &addon_id);
    let _ = fs::create_dir_all(&dest);
    let fname = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "local".into());
    let ext = src
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if ext == "zip" {
        match extract_zip_into(&src, &dest) {
            Ok(n) => {
                write_addon_meta(&dest, &fname, "local-zip");
                ActionResult {
                    ok: true,
                    message: format!("Installed {n} files into {}", dest.display()),
                }
            }
            Err(e) => ActionResult { ok: false, message: e },
        }
    } else if ext == "dll" || ext == "asi" {
        let target = dest.join(&fname);
        match fs::copy(&src, &target) {
            Ok(_) => {
                write_addon_meta(&dest, &fname, "local-file");
                ActionResult {
                    ok: true,
                    message: format!("Installed {fname} into {}", dest.display()),
                }
            }
            Err(e) => ActionResult {
                ok: false,
                message: format!("Copy failed: {e}"),
            },
        }
    } else {
        ActionResult {
            ok: false,
            message: "Please choose a .zip, .dll, or .asi package.".into(),
        }
    }
}

/// Ensures VISE opens with F4 (`VK_F4 = 0x73 = 115`) instead of VISE's fresh-install
/// Insert (`0x2D = 45`) default by seeding or updating `plugins\vise-menu-settings.json`.
/// Preserves all other VISE settings, bookmarks, and explicit custom keys (`F5` / `Home`).
fn ensure_vise_f4_hotkey(larp_dir: &Path) {
    const VK_INSERT: i64 = 0x2D;
    const VK_F4: i64 = 0x73;
    let plugins_dir = larp_dir.join("plugins");
    let settings_path = plugins_dir.join("vise-menu-settings.json");
    if !settings_path.exists() {
        let _ = fs::create_dir_all(&plugins_dir);
        let default_json = "{\n  \"version\": 1,\n  \"ui\": {\n    \"toggle_vk\": 115\n  }\n}\n";
        let _ = fs::write(&settings_path, default_json);
        return;
    }
    let Ok(raw) = fs::read_to_string(&settings_path) else {
        return;
    };
    let Ok(mut doc) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return;
    };
    let Some(root_obj) = doc.as_object_mut() else {
        return;
    };
    let ui_entry = root_obj
        .entry("ui".to_string())
        .or_insert_with(|| serde_json::json!({}));
    let Some(ui_obj) = ui_entry.as_object_mut() else {
        return;
    };
    let current_vk = ui_obj.get("toggle_vk").and_then(|v| v.as_i64());
    if current_vk.is_none() || current_vk == Some(VK_INSERT) {
        ui_obj.insert("toggle_vk".to_string(), serde_json::json!(VK_F4));
        if let Ok(updated) = serde_json::to_string_pretty(&doc) {
            let _ = fs::write(&settings_path, format!("{updated}\n"));
        }
    }
}

fn run_vise_installer(dest: &Path, larp_dir: &Path, action: &str) -> Result<(), String> {
    let installer = dest.join("Install-VISE.cmd");
    if !installer.exists() {
        return Ok(());
    }
    let mut bundle_dir = dest.to_string_lossy().to_string();
    if !bundle_dir.ends_with('\\') {
        bundle_dir.push('\\');
    }
    let ps_exe = std::env::var("SystemRoot")
        .map(|sr| format!(r"{sr}\System32\WindowsPowerShell\v1.0\powershell.exe"))
        .ok()
        .filter(|p| Path::new(p).exists())
        .unwrap_or_else(|| "powershell.exe".into());

    // Execute Install-VISE.cmd's embedded PowerShell payload directly via env vars
    // (100% immune to cmd.exe space-quoting bugs AND leaves Install-VISE.cmd untouched
    // on disk so SHA256SUMS.txt verification passes). Exclude Whiskey.exe (the GUI launcher)
    // from $RUNNER_PATTERNS in memory so VISE never flags Whiskey.exe as a locked game runner
    // while still blocking if larp.exe is actually running.
    let ps_cmd = "$ErrorActionPreference='Stop'; \
        $p=$env:VISE_SCRIPT_PATH; \
        $src=[System.IO.File]::ReadAllText($p); \
        $m='#__VISE_'+'PS_START__'; \
        $i=$src.IndexOf($m); \
        if($i -lt 0){throw 'Installer payload marker not found.'}; \
        $code=[regex]::Replace($src.Substring($i+$m.Length), '(?i)whiskey\\.exe', '__whiskey_gui_ignored__.exe'); \
        & ([scriptblock]::Create($code))";

    let mut cmd = Command::new(&ps_exe);
    cmd.current_dir(dest)
        .env("VISE_SCRIPT_PATH", &installer)
        .env("VISE_BUNDLE_DIR", &bundle_dir)
        .env("VISE_ARG1", action)
        .env("VISE_ARG2", larp_dir.to_string_lossy().as_ref())
        .env("VISE_NONINTERACTIVE", "1")
        .env_remove("PSModulePath")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_cmd]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output().map_err(|e| format!("Failed to start VISE installer: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let detail = if !stderr.is_empty() { stderr } else { stdout };
    if detail.is_empty() {
        Err(format!(
            "Downloaded VISE bundle, but Install-VISE.cmd {action} failed (target: {}).",
            larp_dir.display()
        ))
    } else {
        Err(format!("VISE installer failed: {detail}"))
    }
}

#[tauri::command]
async fn update_addon_online(runtime_root: String, addon_id: String) -> ActionResult {
    let repo = match addon_id.as_str() {
        "vise" => "letilav0/VISE",
        "mfg" => "dashdogy/MFG-Unlocker",
        _ => {
            return ActionResult {
                ok: false,
                message: "Unknown add-on".into(),
            }
        }
    };
    let dest = addon_dir(&runtime_root, &addon_id);
    let dest_esc = dest.to_string_lossy().replace('\'', "''");

    let ps = format!(
        r#"
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
try {{
  $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/{repo}/releases/latest' -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }} -TimeoutSec 30
  $asset = $rel.assets | Where-Object {{ $_.name -match 'Runner-Bundle.*\.zip$' }} | Select-Object -First 1
  if (-not $asset) {{ $asset = $rel.assets | Where-Object {{ $_.name -match '\.zip$' }} | Select-Object -First 1 }}
  if (-not $asset) {{ $asset = $rel.assets | Where-Object {{ $_.name -match '\.dll$' }} | Select-Object -First 1 }}
  if (-not $asset) {{ throw 'No downloadable .zip/.dll asset found in latest release.' }}
  $tmp = Join-Path $env:TEMP ("whiskey-" + [Guid]::NewGuid().ToString('N').Substring(0,8) + "-" + $asset.name)
  $wc = New-Object System.Net.WebClient
  $wc.Headers.Add('User-Agent', 'Whiskey-Launcher')
  $wc.DownloadFile($asset.browser_download_url, $tmp)
  $wc.Dispose()
  [PSCustomObject]@{{ ok = $true; tag = $rel.tag_name; file = $tmp; name = $asset.name }} | ConvertTo-Json -Compress
}} catch {{
  [PSCustomObject]@{{ ok = $false; error = $_.Exception.Message }} | ConvertTo-Json -Compress
}}
"#
    );
    let raw = tauri::async_runtime::spawn_blocking(move || run_ps(&ps))
        .await
        .unwrap_or_default();
    let sanitized: String = raw
        .chars()
        .filter(|&c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .collect();
    let v: serde_json::Value = serde_json::from_str(&sanitized).unwrap_or_default();
    if !v["ok"].as_bool().unwrap_or(false) {
        return ActionResult {
            ok: false,
            message: format!(
                "Online update failed: {}",
                v["error"].as_str().unwrap_or("Network error")
            ),
        };
    }

    let tag = v["tag"].as_str().unwrap_or("latest").to_string();
    let file = PathBuf::from(v["file"].as_str().unwrap_or(""));
    let _ = dest_esc;
    let repo_owned = repo.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let res = install_addon_local(
            runtime_root.clone(),
            addon_id.clone(),
            file.to_string_lossy().to_string(),
        );
        let _ = fs::remove_file(&file);
        if res.ok {
            // If VISE bundle contains Install-VISE.cmd, execute silent /install beside larp.exe
            if addon_id == "vise" {
                let larp_dir = resolve_larp_dir(Path::new(&runtime_root));
                if let Err(msg) = run_vise_installer(&dest, &larp_dir, "/install") {
                    return ActionResult {
                        ok: false,
                        message: msg,
                    };
                }
                ensure_vise_f4_hotkey(&larp_dir);
            }
            write_addon_meta(&dest, &tag, &repo_owned);
            ActionResult {
                ok: true,
                message: format!("Installed/Updated {tag} cleanly from GitHub ({repo_owned})"),
            }
        } else {
            res
        }
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message: format!("Add-on install task failed: {e}"),
    })
}

#[tauri::command]
fn verify_addon(runtime_root: String, addon_id: String) -> ActionResult {
    if addon_id == "vise" {
        let target = resolve_larp_dir(Path::new(&runtime_root));
        let has_manifest = target.join(".vise-install-manifest.json").exists();
        let has_core = target.join("vise_core.dll").exists();
        let has_menu = target.join("plugins").join("vise-menu.asi").exists();
        let has_proxy = target.join("xinput1_4.dll").exists() || target.join("xinput1_4.dll.disabled").exists();
        if !has_manifest || !has_core || !has_menu || !has_proxy {
            return ActionResult {
                ok: false,
                message: format!("VISE is NOT installed beside larp.exe ({}) yet. Click Install.", target.display()),
            };
        }
        return ActionResult {
            ok: true,
            message: format!("VISE Verified OK: installed in {} with plugins\\vise-menu.asi (F4 opens menu).", target.display()),
        };
    }

    let dir = addon_dir(&runtime_root, &addon_id);
    if !dir.exists() {
        return ActionResult {
            ok: false,
            message: "Add-on is not installed yet.".into(),
        };
    }
    if addon_id == "mfg" {
        if !dir_has_dll(&dir, 2) {
            return ActionResult {
                ok: false,
                message: format!("Missing winmm.dll or MFGUnlocker.dll in {}. Click Install.", dir.display()),
            };
        }
    }
    let (count, bytes) = count_files_and_bytes(&dir);
    if count == 0 || bytes == 0 {
        return ActionResult {
            ok: false,
            message: "Folder exists but no valid add-on files were found.".into(),
        };
    }
    ActionResult {
        ok: true,
        message: format!("Verified OK: {count} files ({} KB) intact.", bytes / 1024),
    }
}

#[tauri::command]
fn remove_addon(runtime_root: String, addon_id: String) -> ActionResult {
    let dir = addon_dir(&runtime_root, &addon_id);
    if addon_id == "mfg" {
        let root = Path::new(&runtime_root);
        let mut candidates = vec![dir.clone(), root.join("mfg"), root.join("bin").join("mfg")];
        let mut seen = Vec::new();
        candidates.retain(|p| {
            let key = p.to_string_lossy().to_ascii_lowercase();
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        });
        let mut removed = Vec::new();
        for cand in candidates {
            if cand.exists() {
                if let Err(e) = fs::remove_dir_all(&cand) {
                    return ActionResult {
                        ok: false,
                        message: format!("Failed to remove {}: {e}", cand.display()),
                    };
                }
                removed.push(cand.display().to_string());
            }
        }
        return if removed.is_empty() {
            ActionResult {
                ok: true,
                message: "Already removed.".into(),
            }
        } else {
            ActionResult {
                ok: true,
                message: format!("Removed {} cleanly.", removed.join(", ")),
            }
        };
    }
    if addon_id == "vise" {
        let larp_dir = resolve_larp_dir(Path::new(&runtime_root));
        let _ = run_vise_installer(&dir, &larp_dir, "/uninstall");
    }
    if !dir.exists() {
        return ActionResult {
            ok: true,
            message: "Already removed.".into(),
        };
    }
    match fs::remove_dir_all(&dir) {
        Ok(_) => ActionResult {
            ok: true,
            message: format!("Removed {} cleanly.", dir.display()),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Failed to remove: {e}"),
        },
    }
}

// ---------------- Saves & Cache ----------------

#[tauri::command]
fn list_saves(runtime_root: String, data_dir: String) -> SavesOverview {
    let d_root = if !data_dir.trim().is_empty() {
        PathBuf::from(data_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("data")
    };
    let profile_dir = d_root.join("7952987A");
    let saves_inner = profile_dir
        .join("saves")
        .join("0009000000000001")
        .join("00000000-0000-0000-0000-00007952987a");

    let mut slots = Vec::new();
    if let Ok(entries) = fs::read_dir(&saves_inner) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let raw_name = entry.file_name().to_string_lossy().to_string();
                let clean_name = raw_name
                    .split('~')
                    .next()
                    .unwrap_or(&raw_name)
                    .to_string();
                let (_, bytes) = count_files_and_bytes(&p);
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .map(format_system_time)
                    .unwrap_or_else(|_| "—".into());
                slots.push(SaveSlotInfo {
                    name: clean_name,
                    modified,
                    size_kb: (bytes / 1024).max(1),
                });
            }
        }
    }
    slots.sort_by(|a, b| a.name.cmp(&b.name));

    let backups_dir = PathBuf::from(&runtime_root).join("backups");
    let backups_count = fs::read_dir(&backups_dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).count())
        .unwrap_or(0);

    let zero_dir = d_root.join("00000000");
    let stray_zero_saves = if zero_dir.is_dir() {
        let (s_cnt, _) = count_files_and_bytes(&zero_dir.join("saves"));
        let (st_cnt, _) = count_files_and_bytes(&zero_dir.join("storage"));
        s_cnt + st_cnt
    } else {
        0
    };

    SavesOverview {
        profile_dir: profile_dir.to_string_lossy().to_string(),
        slots,
        backups_count,
        stray_zero_saves,
    }
}

#[tauri::command]
fn recover_zero_saves(runtime_root: String, data_dir: String) -> ActionResult {
    let d_root = if !data_dir.trim().is_empty() {
        PathBuf::from(data_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("data")
    };
    let src = d_root.join("00000000");
    let dst = d_root.join("7952987A");
    if !src.is_dir() {
        return ActionResult {
            ok: false,
            message: "No stray 00000000 save folder found.".into(),
        };
    }
    let mut copied = 0usize;
    let src_saves = src.join("saves");
    if src_saves.is_dir() {
        let zero_guid = src_saves
            .join("0009000000000001")
            .join("00000000-0000-0000-0000-000000000000");
        let dst_guid = dst
            .join("saves")
            .join("0009000000000001")
            .join("00000000-0000-0000-0000-00007952987a");
        if zero_guid.is_dir() {
            match copy_dir_recursive(&zero_guid, &dst_guid) {
                Ok(n) => copied += n,
                Err(e) => {
                    return ActionResult {
                        ok: false,
                        message: format!("Save recovery failed (saves): {e}"),
                    };
                }
            }
        } else {
            match copy_dir_recursive(&src_saves, &dst.join("saves")) {
                Ok(n) => copied += n,
                Err(e) => {
                    return ActionResult {
                        ok: false,
                        message: format!("Save recovery failed (saves): {e}"),
                    };
                }
            }
        }
    }
    let src_storage = src.join("storage");
    if src_storage.is_dir() {
        if let Ok(n) = copy_dir_recursive(&src_storage, &dst.join("storage")) {
            copied += n;
        }
    }
    let archived = d_root.join("00000000.recovered");
    if !archived.exists() {
        let _ = fs::rename(&src, &archived);
    }
    ActionResult {
        ok: true,
        message: format!("Recovered {copied} save/storage files from data\\00000000 -> data\\7952987A."),
    }
}

#[tauri::command]
fn backup_saves(runtime_root: String, data_dir: String) -> ActionResult {
    let d_root = if !data_dir.trim().is_empty() {
        PathBuf::from(data_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("data")
    };
    let src = d_root.join("7952987A");
    if !src.join("saves").exists() && !src.join("storage").exists() {
        return ActionResult {
            ok: false,
            message: format!("No saves found in {}", src.display()),
        };
    }
    let stamp = run_ps("Get-Date -Format 'yyyyMMdd-HHmmss'");
    let dst = PathBuf::from(&runtime_root)
        .join("backups")
        .join(format!("save-{stamp}"));
    let mut total = 0usize;
    if src.join("saves").exists() {
        match copy_dir_recursive(&src.join("saves"), &dst.join("saves")) {
            Ok(n) => total += n,
            Err(e) => {
                return ActionResult {
                    ok: false,
                    message: format!("Backup failed (saves): {e}"),
                };
            }
        }
    }
    if src.join("storage").exists() {
        if let Ok(n) = copy_dir_recursive(&src.join("storage"), &dst.join("storage")) {
            total += n;
        }
    }
    ActionResult {
        ok: true,
        message: format!("Saved backup ({total} files) to backups\\save-{stamp}"),
    }
}

#[tauri::command]
fn import_saves(
    runtime_root: String,
    data_dir: String,
    source_profile_dir: String,
) -> ActionResult {
    let picked = PathBuf::from(&source_profile_dir);
    let d_root = if !data_dir.trim().is_empty() {
        PathBuf::from(data_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("data")
    };
    let dst = d_root.join("7952987A");

    if picked.join("0009000000000001").exists() {
        return match copy_dir_recursive(&picked, &dst.join("saves")) {
            Ok(n) => ActionResult {
                ok: true,
                message: format!("Imported {n} save files cleanly"),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Import failed: {e}"),
            },
        };
    }

    let Some(src) = resolve_profile_dir(&picked) else {
        return ActionResult {
            ok: false,
            message: "No saves\\ or storage\\ found. Pick a launcher folder, data\\, or 7952987A\\ folder.".into(),
        };
    };

    if src == dst {
        return ActionResult {
            ok: false,
            message: "Source and destination save folders are the same.".into(),
        };
    }

    let mut total = 0usize;
    if src.join("saves").exists() {
        match copy_dir_recursive(&src.join("saves"), &dst.join("saves")) {
            Ok(n) => total += n,
            Err(e) => {
                return ActionResult {
                    ok: false,
                    message: format!("Import failed (saves): {e}"),
                };
            }
        }
    }
    if src.join("storage").exists() {
        match copy_dir_recursive(&src.join("storage"), &dst.join("storage")) {
            Ok(n) => total += n,
            Err(e) => {
                return ActionResult {
                    ok: false,
                    message: format!("Import failed (storage): {e}"),
                };
            }
        }
    }

    ActionResult {
        ok: true,
        message: format!("Imported {total} save & storage files cleanly"),
    }
}

#[tauri::command]
fn clean_old_cache(runtime_root: String, cache_dir: String) -> ActionResult {
    let dir = if !cache_dir.trim().is_empty() {
        PathBuf::from(cache_dir.trim())
    } else {
        PathBuf::from(&runtime_root).join("cache")
    };
    let mut removed_mb = 0u64;
    for sub in ["dstorage", "images"] {
        let p = dir.join(sub);
        if p.exists() {
            removed_mb += dir_size_bytes(&p) / (1024 * 1024);
            let _ = fs::remove_dir_all(&p);
        }
    }
    ActionResult {
        ok: true,
        message: format!("Cleaned temporary cache (~{removed_mb} MB freed, compiled shader pipelines preserved)."),
    }
}

// ---------------- Live Kernel HAGS (WDDM 2.7) & Refresh Rate ----------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LiveHagsState {
    Active,
    NeedsRestart,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KernelHagsCaps {
    supported: bool,
    enabled: bool,
}

fn decode_wddm_2_7_caps(raw: u32) -> KernelHagsCaps {
    KernelHagsCaps {
        supported: (raw & 0x1) != 0,
        enabled: (raw & 0x2) != 0,
    }
}

fn classify_hags_state(kernel: Option<KernelHagsCaps>, reg_requested: bool) -> LiveHagsState {
    match kernel {
        Some(caps) if caps.enabled => LiveHagsState::Active,
        Some(caps) if caps.supported && reg_requested => LiveHagsState::NeedsRestart,
        Some(caps) if caps.supported => LiveHagsState::Off,
        _ => {
            if reg_requested {
                LiveHagsState::Active
            } else {
                LiveHagsState::Off
            }
        }
    }
}

fn effective_fg_backend<'a>(is_amd: bool, configured: &'a str, _mfg_ready: bool, _effective_fg: &str) -> &'a str {
    if is_amd {
        "ngx"
    } else if configured.eq_ignore_ascii_case("ngx") || configured.eq_ignore_ascii_case("native") {
        "ngx"
    } else {
        "streamline"
    }
}

#[cfg(target_os = "windows")]
fn query_live_hags_kernel() -> Option<KernelHagsCaps> {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Luid {
        low_part: u32,
        high_part: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct D3dkmtAdapterInfo {
        h_adapter: u32,
        adapter_luid: Luid,
        num_of_sources: u32,
        present_move_regions_preferred: i32,
    }

    #[repr(C)]
    struct D3dkmtEnumAdapters2 {
        num_adapters: u32,
        p_adapters: *mut D3dkmtAdapterInfo,
    }

    #[repr(C)]
    struct D3dkmtQueryAdapterInfo {
        h_adapter: u32,
        query_type: u32,
        p_private_driver_data: *mut c_void,
        private_driver_data_size: u32,
    }

    #[repr(C)]
    struct D3dkmtCloseAdapter {
        h_adapter: u32,
    }

    const KMTQAITYPE_WDDM_2_7_CAPS: u32 = 70;

    #[link(name = "gdi32")]
    extern "system" {
        fn D3DKMTEnumAdapters2(arg: *mut D3dkmtEnumAdapters2) -> i32;
        fn D3DKMTQueryAdapterInfo(arg: *mut D3dkmtQueryAdapterInfo) -> i32;
        fn D3DKMTCloseAdapter(arg: *const D3dkmtCloseAdapter) -> i32;
    }

    unsafe {
        let mut enum_req = D3dkmtEnumAdapters2 {
            num_adapters: 0,
            p_adapters: std::ptr::null_mut(),
        };
        if D3DKMTEnumAdapters2(&mut enum_req) != 0 || enum_req.num_adapters == 0 {
            return None;
        }
        let mut adapters = vec![D3dkmtAdapterInfo::default(); enum_req.num_adapters as usize];
        enum_req.p_adapters = adapters.as_mut_ptr();
        if D3DKMTEnumAdapters2(&mut enum_req) != 0 {
            return None;
        }
        let count = (enum_req.num_adapters as usize).min(adapters.len());
        let mut any_queried = false;
        let mut any_supported = false;
        let mut any_enabled = false;
        for info in &adapters[..count] {
            let mut raw_caps: u32 = 0;
            let mut q = D3dkmtQueryAdapterInfo {
                h_adapter: info.h_adapter,
                query_type: KMTQAITYPE_WDDM_2_7_CAPS,
                p_private_driver_data: (&mut raw_caps as *mut u32).cast::<c_void>(),
                private_driver_data_size: std::mem::size_of::<u32>() as u32,
            };
            if D3DKMTQueryAdapterInfo(&mut q) == 0 {
                let caps = decode_wddm_2_7_caps(raw_caps);
                any_queried = true;
                any_supported |= caps.supported;
                any_enabled |= caps.enabled;
            }
            let close = D3dkmtCloseAdapter {
                h_adapter: info.h_adapter,
            };
            let _ = D3DKMTCloseAdapter(&close);
        }
        any_queried.then_some(KernelHagsCaps {
            supported: any_supported,
            enabled: any_enabled,
        })
    }
}

#[cfg(not(target_os = "windows"))]
fn query_live_hags_kernel() -> Option<KernelHagsCaps> {
    None
}

#[cfg(target_os = "windows")]
fn query_display_refresh_hz() -> Option<u32> {
    #[repr(C)]
    struct DevModeW {
        dm_device_name: [u16; 32],
        dm_spec_version: u16,
        dm_driver_version: u16,
        dm_size: u16,
        dm_driver_extra: u16,
        dm_fields: u32,
        _union_and_fields: [u8; 108],
        dm_display_frequency: u32,
        _tail: [u8; 32],
    }

    const ENUM_CURRENT_SETTINGS: u32 = 0xFFFF_FFFF;

    #[link(name = "user32")]
    extern "system" {
        fn EnumDisplaySettingsW(device_name: *const u16, mode_num: u32, dev_mode: *mut DevModeW) -> i32;
    }

    unsafe {
        let mut dm: DevModeW = std::mem::zeroed();
        dm.dm_size = std::mem::size_of::<DevModeW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0
            && dm.dm_display_frequency >= 24
            && dm.dm_display_frequency <= 1000
        {
            return Some(dm.dm_display_frequency);
        }
    }
    None
}

#[cfg(not(target_os = "windows"))]
fn query_display_refresh_hz() -> Option<u32> {
    None
}

// ---------------- Console & Full Telemetry ----------------

#[derive(Debug, Clone, Serialize, Default)]
struct GameplayHealth {
    base_fps: Option<f64>,
    fg_shown: Option<String>,
    peak_vram_mb: Option<u64>,
    vram_budget_mb: Option<u64>,
    max_pressure_level: u32,
    total_refusals: u64,
    max_freeze_ms: f64,
    longest_pso_ms: f64,
    phys_free_mb: Option<u64>,
    commit_avail_mb: Option<u64>,
    total_lines: usize,
    warn_count: usize,
    error_count: usize,
    truncated_all: bool,
}

#[derive(Debug, Clone, Serialize)]
struct ConsoleLogLine {
    text: String,
    kind: String,
}

#[derive(Debug, Clone, Serialize, Default)]
struct ConsoleTelemetry {
    has_file: bool,
    all_lines: Vec<ConsoleLogLine>,
    warnings: Vec<ConsoleLogLine>,
    errors: Vec<ConsoleLogLine>,
    health: GameplayHealth,
    diagnostic_summary: String,
}

fn strip_ansi(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1B && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !(bytes[i] >= 0x40 && bytes[i] <= 0x7E) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        } else {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn extract_kv_u64(line: &str, key: &str) -> Option<u64> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u64>().ok()
}

fn extract_kv_f64(line: &str, key: &str) -> Option<f64> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num.parse::<f64>().ok()
}

fn classify_telemetry_line(line: &str) -> &'static str {
    let s = line.trim();
    if s.is_empty() {
        return "info";
    }
    let up = s.to_ascii_uppercase();
    let benign_zero = up.contains("ERROR=0")
        || up.contains("ERRORS=0")
        || up.contains("ERRORS: 0")
        || up.contains("FAILURE=0")
        || up.contains("REFUSED=0");

    if !benign_zero
        && (up.contains(" ERROR ")
            || up.starts_with("ERROR:")
            || up.contains("[ERROR]")
            || up.contains("FATAL")
            || up.contains("PANIC")
            || up.contains("UNHANDLED EXCEPTION")
            || up.contains("ACCESS VIOLATION")
            || up.contains("0X887A0005")
            || up.contains("0X887A0006")
            || up.contains("0X887A0007")
            || up.contains("0X80000003")
            || up.contains("0X8007000E")
            || up.contains("0XBAD00001")
            || up.contains("0XBAD00004")
            || up.contains("DEVICE REMOVED")
            || up.contains("; STOPPING"))
    {
        return "error";
    }
    if up.contains(" WARN ")
        || up.contains("[WARN]")
        || up.contains("WARNING")
        || s.contains("card_over=true")
        || s.contains("card_over_budget=true")
        || s.contains("manageVRAM over budget")
        || s.contains("stepped down generated frames")
        || (s.contains("status changed") && !s.contains("status=0x0"))
        || extract_kv_u64(s, "refused=").is_some_and(|n| n > 0)
        || extract_kv_f64(s, "wait_ms=").is_some_and(|ms| ms >= 100.0)
        || extract_kv_f64(s, "longest ").is_some_and(|ms| ms >= 200.0)
        || (s.contains("over_100ms=") && extract_kv_u64(s, "over_100ms=").is_some_and(|n| n > 0))
    {
        return "warn";
    }
    "info"
}

fn parse_console_telemetry(raw_text: &str, load_all: bool) -> ConsoleTelemetry {
    let clean = strip_ansi(raw_text);
    let mut health = GameplayHealth::default();
    let mut warnings = Vec::new();
    let mut errors = Vec::new();
    let mut all_classified = Vec::new();

    for raw_line in clean.lines() {
        let line = raw_line.trim_end();
        if line.is_empty() {
            continue;
        }
        let kind = classify_telemetry_line(line);

        // Parse live telemetry metrics from runtime log lines
        if let Some(fps_idx) = line.find(" fps, ") {
            let prefix = &line[..fps_idx];
            if let Some(tok) = prefix.split_whitespace().last() {
                if let Ok(v) = tok.parse::<f64>() {
                    if v > 0.1 && v < 1000.0 {
                        health.base_fps = Some(v);
                    }
                }
            }
        }
        if line.contains("card's own in use ") {
            if let Some(used) = extract_kv_u64(line, "card's own in use ") {
                health.peak_vram_mb = Some(health.peak_vram_mb.map_or(used, |p| p.max(used)));
            }
            if let Some(budget) = extract_kv_u64(line, "of a budget of ") {
                health.vram_budget_mb = Some(budget);
            }
        }
        if line.contains("card memory summary") {
            if let Some(used) = extract_kv_u64(line, "card_mb=") {
                health.peak_vram_mb = Some(health.peak_vram_mb.map_or(used, |p| p.max(used)));
            }
            if let Some(budget) = extract_kv_u64(line, "budget_mb=") {
                health.vram_budget_mb = Some(budget);
            }
            if let Some(lvl) = extract_kv_u64(line, "level=") {
                health.max_pressure_level = health.max_pressure_level.max(lvl as u32);
            }
            if let Some(refused) = extract_kv_u64(line, "refused=") {
                health.total_refusals = health.total_refusals.max(refused);
            }
            if let Some(pf) = extract_kv_u64(line, "pc_ram_free_mb=")
                .or_else(|| extract_kv_u64(line, "phys_free_mb="))
                .or_else(|| extract_kv_u64(line, "ram_free_mb="))
            {
                if pf > 0 {
                    health.phys_free_mb = Some(pf);
                }
            }
            if let Some(ca) = extract_kv_u64(line, "pc_commit_free_mb=")
                .or_else(|| extract_kv_u64(line, "commit_avail_mb="))
                .or_else(|| extract_kv_u64(line, "commit_free_mb="))
            {
                if ca > 0 {
                    health.commit_avail_mb = Some(ca);
                }
            }
        }
        if let Some(longest) = extract_kv_f64(line, "longest ") {
            if line.contains("times between presents") && longest > health.max_freeze_ms {
                health.max_freeze_ms = longest;
            }
        }
        if let Some(w_ms) = extract_kv_f64(line, "wait_ms=") {
            if w_ms > health.longest_pso_ms {
                health.longest_pso_ms = w_ms;
            }
            if w_ms > health.max_freeze_ms {
                health.max_freeze_ms = w_ms;
            }
        }
        if line.contains("DLSS Frame Generation switched") {
            if let Some(times) = extract_kv_u64(line, "times=") {
                if line.contains("on=true") {
                    health.fg_shown = Some(format!("{times}x (Streamline)"));
                } else {
                    health.fg_shown = Some("Off".into());
                }
            }
        }
        if let Some(shown_idx) = line.find("shown ") {
            if line.contains("DLSS-G") || line.contains("frame generation") {
                let tail = &line[shown_idx + 6..];
                if let Some(x_pos) = tail.find('x') {
                    if let Ok(mult) = tail[..x_pos].trim().parse::<u32>() {
                        health.fg_shown = Some(if mult <= 1 {
                            "1x (Native!)".into()
                        } else {
                            format!("{mult}x (Active)")
                        });
                    }
                }
            }
        }

        let item = ConsoleLogLine {
            text: line.to_string(),
            kind: kind.to_string(),
        };
        if kind == "warn" {
            warnings.push(item.clone());
        } else if kind == "error" {
            errors.push(item.clone());
        }
        all_classified.push(item);
    }

    health.total_lines = all_classified.len();
    health.warn_count = warnings.len();
    health.error_count = errors.len();

    const MAX_DEFAULT_ALL: usize = 4000;
    const HEADER_KEEP: usize = 120;
    let all_lines = if !load_all && all_classified.len() > MAX_DEFAULT_ALL {
        health.truncated_all = true;
        let tail_keep = MAX_DEFAULT_ALL - HEADER_KEEP;
        let skipped = all_classified.len() - HEADER_KEEP - tail_keep;
        let mut trimmed = Vec::with_capacity(MAX_DEFAULT_ALL + 1);
        trimmed.extend_from_slice(&all_classified[..HEADER_KEEP]);
        trimmed.push(ConsoleLogLine {
            text: format!(
                "--- [{skipped} middle INFO lines collapsed — click 'Load Full Log' or switch to Warnings ({}) / Errors ({}) to view all] ---",
                warnings.len(),
                errors.len()
            ),
            kind: "info".into(),
        });
        trimmed.extend_from_slice(&all_classified[all_classified.len() - tail_keep..]);
        trimmed
    } else {
        all_classified
    };

    let mut summary = format!(
        "Whiskey v{} ({}) Diagnostic Summary\n\
         Lines: {} | Warnings: {} | Errors: {}\n\
         Base FPS: {} | FG Shown: {}\n\
         Peak VRAM: {} / {} MB | Max Pressure: L{} | Refusals: {}\n\
         Max Freeze: {:.1} ms | Longest PSO Wait: {:.1} ms\n\
         Free RAM: {} MB | Avail Commit: {} MB\n",
        CURRENT_VERSION,
        EDITION.to_uppercase(),
        health.total_lines,
        health.warn_count,
        health.error_count,
        health.base_fps.map_or("—".into(), |v| format!("{v:.1} fps")),
        health.fg_shown.as_deref().unwrap_or("—"),
        health.peak_vram_mb.map_or("—".into(), |v| v.to_string()),
        health.vram_budget_mb.map_or("—".into(), |v| v.to_string()),
        health.max_pressure_level,
        health.total_refusals,
        health.max_freeze_ms,
        health.longest_pso_ms,
        health.phys_free_mb.map_or("—".into(), |v| v.to_string()),
        health.commit_avail_mb.map_or("—".into(), |v| v.to_string()),
    );
    if raw_text.to_ascii_lowercase().contains("rtsshooks64.dll") {
        summary.push_str(
            "\n[RTSS CONFLICT DETECTED] RivaTuner Statistics Server (RTSSHooks64.dll) was loaded with DLSS Frame Generation. Close RTSS or set Application detection level to None for larp.exe, then restart.\n",
        );
    }
    if !errors.is_empty() {
        summary.push_str("\n--- ERRORS ---\n");
        for e in errors.iter().take(20) {
            summary.push_str(&e.text);
            summary.push('\n');
        }
    }
    if !warnings.is_empty() {
        summary.push_str("\n--- RECENT WARNINGS ---\n");
        let start = warnings.len().saturating_sub(15);
        for w in &warnings[start..] {
            summary.push_str(&w.text);
            summary.push('\n');
        }
    }

    ConsoleTelemetry {
        has_file: true,
        all_lines,
        warnings,
        errors,
        health,
        diagnostic_summary: summary,
    }
}

#[tauri::command]
async fn read_console_telemetry(runtime_root: String, load_all: Option<bool>) -> ConsoleTelemetry {
    let full = load_all.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        let log_path = PathBuf::from(&runtime_root).join("logs").join("play.log");
        let Ok(bytes) = fs::read(&log_path) else {
            return ConsoleTelemetry::default();
        };
        let text = String::from_utf8_lossy(&bytes);
        parse_console_telemetry(&text, full)
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
async fn read_latest_log(runtime_root: String) -> String {
    tauri::async_runtime::spawn_blocking(move || {
        let log_path = PathBuf::from(&runtime_root).join("logs").join("play.log");
        let Ok(bytes) = fs::read(&log_path) else {
            return "No logs\\play.log yet. Launch the game once to record telemetry.".into();
        };
        strip_ansi(&String::from_utf8_lossy(&bytes))
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
fn save_logs_as(runtime_root: String, launcher_log: Option<String>) -> ActionResult {
    let log_path = PathBuf::from(&runtime_root).join("logs").join("play.log");
    let has_play_log = log_path.exists();
    let launcher_text = launcher_log.unwrap_or_default();
    if !has_play_log && launcher_text.trim().is_empty() {
        return ActionResult {
            ok: false,
            message: "No logs available yet.".into(),
        };
    }
    let stamp = run_ps("Get-Date -Format 'yyyyMMdd-HHmmss'");
    let default_name = format!("whiskey-log-{stamp}.log");
    let Some(target) = rfd::FileDialog::new()
        .set_title("Save Whiskey Log")
        .set_file_name(&default_name)
        .add_filter("Log files", &["log", "txt"])
        .save_file()
    else {
        return ActionResult {
            ok: false,
            message: "Save cancelled".into(),
        };
    };

    let mut out = String::new();
    if !launcher_text.trim().is_empty() {
        out.push_str("=== WHISKEY LAUNCHER DIAGNOSTIC LOG ===\r\n");
        out.push_str(&launcher_text);
        if !out.ends_with('\n') {
            out.push_str("\r\n");
        }
        out.push_str("\r\n");
    }
    if has_play_log {
        out.push_str("=== RUNTIME LOG (logs\\play.log) ===\r\n");
        match fs::read_to_string(&log_path) {
            Ok(body) => out.push_str(&body),
            Err(e) => {
                return ActionResult {
                    ok: false,
                    message: format!("Failed to read play.log: {e}"),
                };
            }
        }
    }

    match fs::write(&target, out) {
        Ok(_) => ActionResult {
            ok: true,
            message: format!("Saved full log to {}", target.display()),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Failed to save log: {e}"),
        },
    }
}

// ---------------- Self-Updater ----------------

#[tauri::command]
async fn clear_shader_cache(runtime_root: String, cache_dir: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        let base = if !cache_dir.trim().is_empty() {
            PathBuf::from(cache_dir.trim())
        } else {
            PathBuf::from(&runtime_root).join("cache")
        };
        let mut removed = 0usize;
        for sub in ["pipelines", "shaders", "dxil"] {
            let p = base.join(sub);
            if p.exists() && fs::remove_dir_all(&p).is_ok() {
                removed += 1;
            }
        }
        if removed == 0 {
            ActionResult {
                ok: true,
                message: "Shader & pipeline cache was already empty.".into(),
            }
        } else {
            ActionResult {
                ok: true,
                message: format!("Cleared shader & pipeline cache ({removed} folders removed). Run Prepare Shaders before launching."),
            }
        }
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message: format!("Clear cache failed: {e}"),
    })
}

#[tauri::command]
async fn install_dlssg_runtime(runtime_root: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        let root = PathBuf::from(&runtime_root);
        let dlss_dir = resolve_runtime_subdir(&root, "dlss");
        let _ = fs::create_dir_all(&dlss_dir);
        let dst = dlss_dir.join("nvngx_dlssg.dll");
        let dst_esc = dst.to_string_lossy().replace('\'', "''");
        let ps = format!(
            r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$url = 'https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssg.dll'
$expected = '8d59d49b36410dd6b62fef2503a5871d347415bd85d943fa0848563a95dd50c7'
$tmp = '{dst_esc}.download'
try {{
  Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  $sha = [Security.Cryptography.SHA256]::Create()
  $stream = [IO.File]::OpenRead($tmp)
  try {{ $actual = ([BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','')).ToLower() }} finally {{ $stream.Dispose() }}
  if ($actual -ne $expected) {{ throw "SHA-256 mismatch: $actual" }}
  Move-Item -Force $tmp '{dst_esc}'
  Write-Output 'OK'
}} catch {{
  Remove-Item -Force $tmp -ErrorAction SilentlyContinue
  Write-Output "ERR:$($_.Exception.Message)"
}}
"#
        );
        let out = run_ps(&ps);
        if out.trim() == "OK" {
            ActionResult {
                ok: true,
                message: format!(
                    "Installed NVIDIA DLSS Frame Generation model (nvngx_dlssg.dll, SHA-256 verified) to {}",
                    dst.display()
                ),
            }
        } else {
            ActionResult {
                ok: false,
                message: format!("DLSS Frame Generation install failed: {}", out.trim()),
            }
        }
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message: format!("DLSS Frame Generation install failed: {e}"),
    })
}

#[tauri::command]
async fn install_latewarp_runtime(runtime_root: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        let root = PathBuf::from(&runtime_root);
        let dlss_dir = resolve_runtime_subdir(&root, "dlss");
        let _ = fs::create_dir_all(&dlss_dir);
        let dst = dlss_dir.join("nvngx_latewarp.dll");
        let dst_esc = dst.to_string_lossy().replace('\'', "''");
        let ps = format!(
            r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$url = 'https://github.com/skuza-oss/vodka-runtimes/releases/download/latewarp-310.7/nvngx_latewarp.dll'
$expected = '4cd075c1602458f731480db39c8c84965fb15c36e77c5ecc3304a6c199a893d2'
$tmp = '{dst_esc}.download'
try {{
  Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  $sha = [Security.Cryptography.SHA256]::Create()
  $stream = [IO.File]::OpenRead($tmp)
  try {{ $actual = ([BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','')).ToLower() }} finally {{ $stream.Dispose() }}
  if ($actual -ne $expected) {{ throw "SHA-256 mismatch: $actual" }}
  Move-Item -Force $tmp '{dst_esc}'
  Write-Output 'OK'
}} catch {{
  Remove-Item -Force $tmp -ErrorAction SilentlyContinue
  Write-Output "ERR:$($_.Exception.Message)"
}}
"#
        );
        let out = run_ps(&ps);
        if out.trim() == "OK" {
            ActionResult {
                ok: true,
                message: format!("Installed Reflex 2 runtime (nvngx_latewarp.dll, SHA-256 verified) to {}", dst.display()),
            }
        } else {
            ActionResult {
                ok: false,
                message: format!("Reflex 2 runtime install failed: {}", out.trim()),
            }
        }
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message: format!("Reflex 2 runtime install failed: {e}"),
    })
}

const GPU_VENDOR_PS: &str = r#"
$gpuVendor = ''
try {
  $allGpus = @(Get-CimInstance Win32_VideoController -ErrorAction Stop)
  $virtualRx = 'Microsoft|Basic|Parsec|Virtual|Remote|Indirect|LuminonCore|Citrix|Meta|Oculus|spacedesk|DisplayLink|Mirror|RDP|VNC|TeamViewer|AnyDesk|USB'
  $igpuRx = 'Intel\(R\)\s*(UHD|HD|Iris)|Intel\s+Graphics|AMD\s+Radeon\(TM\)\s+Graphics|Radeon\(TM\)\s+Vega|AMD\s+Radeon\s+\d{3}M'
  $nvidiaRx = 'NVIDIA|GeForce|RTX|GTX|Quadro'
  $amdDgpuRx = 'Radeon\s+RX|Radeon\s+Pro|Radeon\s+VII'
  $realGpus = @($allGpus | Where-Object { $_.Name -and ($_.Name -notmatch $virtualRx) })
  $hasNvidia = @($realGpus | Where-Object { $_.Name -match $nvidiaRx }).Count -gt 0
  $hasAmdDgpu = @($realGpus | Where-Object { ($_.Name -match $amdDgpuRx) -and ($_.Name -notmatch $igpuRx) }).Count -gt 0
  $hasAmdIgpu = @($realGpus | Where-Object { ($_.Name -match 'AMD|Radeon') -and (($_.Name -match $igpuRx) -or ($_.Name -notmatch $amdDgpuRx)) }).Count -gt 0
  if ($hasNvidia -and -not $hasAmdDgpu) {
    $gpuVendor = 'nvidia'
  } elseif ($hasAmdDgpu -and -not $hasNvidia) {
    $gpuVendor = 'amd'
  } elseif (-not $hasNvidia -and -not $hasAmdDgpu -and $hasAmdIgpu) {
    $gpuVendor = 'amd'
  }
} catch {
  $gpuVendor = ''
}
"#;

fn detect_gpu_vendor_blocking() -> String {
    let ps = format!("{GPU_VENDOR_PS}\nWrite-Output $gpuVendor");
    let raw = run_ps(&ps);
    match raw.trim().to_ascii_lowercase().as_str() {
        "nvidia" => "nvidia".to_string(),
        "amd" => "amd".to_string(),
        _ => String::new(),
    }
}

fn resolve_target_edition(vendor: &str) -> &'static str {
    match vendor.trim().to_ascii_lowercase().as_str() {
        "nvidia" => "nvidia",
        "amd" => "amd",
        _ => EDITION,
    }
}

fn detect_target_edition_blocking() -> &'static str {
    resolve_target_edition(&detect_gpu_vendor_blocking())
}

fn parse_release_assets(v: &serde_json::Value) -> Vec<(String, String)> {
    let raw = &v["assets"];
    let items: Vec<&serde_json::Value> = match raw {
        serde_json::Value::Array(arr) => arr.iter().collect(),
        serde_json::Value::Object(_) => vec![raw],
        _ => Vec::new(),
    };
    items
        .into_iter()
        .filter_map(|item| {
            let name = item["name"].as_str()?.trim();
            let url = item["url"]
                .as_str()
                .or_else(|| item["browser_download_url"].as_str())?
                .trim();
            if name.is_empty() || url.is_empty() {
                None
            } else {
                Some((name.to_string(), url.to_string()))
            }
        })
        .collect()
}

/// Token-boundary check so architecture labels like `amd64` never match `"amd"`.
fn filename_has_token(lower: &str, token: &str) -> bool {
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| part == token)
}

fn parse_semver(s: &str) -> (u32, u32, u32, u32) {
    let mut parts = s
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Offers an update when `latest > current`, OR when the user is running the
/// wrong GPU edition on the same release (`latest >= current && running != target`)
/// so edition self-heal works without waiting for a version bump.
fn should_offer_update(
    current: &str,
    latest: &str,
    running_edition: &str,
    target_edition: &str,
) -> bool {
    if latest.trim().is_empty() {
        return false;
    }
    let cur = parse_semver(current);
    let lat = parse_semver(latest);
    lat > cur || (lat >= cur && running_edition != target_edition)
}

fn select_edition_asset(
    assets: &[(String, String)],
    target_edition: &str,
) -> Option<(String, String)> {
    let (token, other) = match target_edition {
        "nvidia" => ("nvidia", "amd"),
        "amd" => ("amd", "nvidia"),
        _ => return None,
    };
    let matches = |name: &str, ext: &str| -> bool {
        let lower = name.trim().to_ascii_lowercase();
        lower.ends_with(ext)
            && filename_has_token(&lower, "whiskey")
            && filename_has_token(&lower, token)
            && !filename_has_token(&lower, other)
    };
    assets
        .iter()
        .find(|(name, url)| !url.trim().is_empty() && matches(name, ".zip"))
        .or_else(|| {
            assets
                .iter()
                .find(|(name, url)| !url.trim().is_empty() && matches(name, ".exe"))
        })
        .cloned()
}

fn validate_update_url_for_edition(download_url: &str, target_edition: &str) -> Result<bool, String> {
    let (token, other, label) = match target_edition {
        "nvidia" => ("nvidia", "amd", "NVIDIA"),
        "amd" => ("amd", "nvidia", "AMD"),
        _ => return Err("Unknown target edition for update.".into()),
    };
    let without_query = download_url
        .trim()
        .split(|c| c == '?' || c == '#')
        .next()
        .unwrap_or("");
    let filename = without_query.rsplit('/').next().unwrap_or("").trim();
    let lower = filename.to_ascii_lowercase();
    let is_zip = lower.ends_with(".zip");
    let is_exe = lower.ends_with(".exe");
    if !filename.is_empty()
        && filename_has_token(&lower, "whiskey")
        && filename_has_token(&lower, token)
        && !filename_has_token(&lower, other)
        && (is_zip || is_exe)
    {
        Ok(is_zip)
    } else {
        let shown = if filename.is_empty() {
            "(empty filename)"
        } else {
            filename
        };
        Err(format!(
            "Refusing update package '{shown}': it is not a Whiskey {label} edition ZIP/EXE. Download the {label} edition manually from GitHub Releases."
        ))
    }
}

#[tauri::command]
async fn check_app_update() -> UpdateCheckResult {
    let ps = format!(
        r#"
{gpu_vendor_ps}
try {{
  $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/{GITHUB_REPO}/releases/latest' -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  $assets = @()
  foreach ($a in @($rel.assets)) {{
    if ($a -and $a.name) {{
      $assets += [PSCustomObject]@{{ name = [string]$a.name; url = [string]$a.browser_download_url }}
    }}
  }}
  [PSCustomObject]@{{
    ok = $true
    tag = [string]$rel.tag_name
    notes = [string]$rel.body
    html_url = [string]$rel.html_url
    gpu_vendor = [string]$gpuVendor
    assets = $assets
  }} | ConvertTo-Json -Depth 4 -Compress
}} catch {{
  try {{
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $req = [System.Net.HttpWebRequest]::Create('https://github.com/{GITHUB_REPO}/releases/latest')
    $req.UserAgent = 'Whiskey-Launcher'
    $req.Timeout = 15000
    $req.AllowAutoRedirect = $true
    $resp = $req.GetResponse()
    $finalUrl = $resp.ResponseUri.AbsoluteUri
    $resp.Close()
    if ($finalUrl -match '/releases/tag/([^/?#]+)$') {{
      $ftag = $Matches[1]
      $fassets = @(
        [PSCustomObject]@{{ name = "Whiskey-$ftag-NVIDIA-windows.zip"; url = "https://github.com/{GITHUB_REPO}/releases/download/$ftag/Whiskey-$ftag-NVIDIA-windows.zip" }},
        [PSCustomObject]@{{ name = "Whiskey-$ftag-AMD-windows.zip"; url = "https://github.com/{GITHUB_REPO}/releases/download/$ftag/Whiskey-$ftag-AMD-windows.zip" }}
      )
      [PSCustomObject]@{{
        ok = $true
        tag = [string]$ftag
        notes = ''
        html_url = [string]$finalUrl
        gpu_vendor = [string]$gpuVendor
        assets = $fassets
      }} | ConvertTo-Json -Depth 4 -Compress
    }} else {{
      [PSCustomObject]@{{ ok = $false; error = [string]$_.Exception.Message; gpu_vendor = [string]$gpuVendor }} | ConvertTo-Json -Compress
    }}
  }} catch {{
    [PSCustomObject]@{{ ok = $false; error = [string]$_.Exception.Message; gpu_vendor = [string]$gpuVendor }} | ConvertTo-Json -Compress
  }}
}}
"#,
        gpu_vendor_ps = GPU_VENDOR_PS
    );
    let raw = tauri::async_runtime::spawn_blocking(move || run_ps(&ps))
        .await
        .unwrap_or_default();
    let sanitized: String = raw
        .chars()
        .filter(|&c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .collect();
    let v: serde_json::Value = serde_json::from_str(&sanitized).unwrap_or_default();
    if !v["ok"].as_bool().unwrap_or(false) {
        return UpdateCheckResult {
            ok: false,
            has_update: false,
            current_version: CURRENT_VERSION.into(),
            latest_version: CURRENT_VERSION.into(),
            release_notes: String::new(),
            download_url: String::new(),
            release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
            error: Some(
                v["error"]
                    .as_str()
                    .unwrap_or("Unable to reach GitHub")
                    .to_string(),
            ),
        };
    }

    let tag = v["tag"].as_str().unwrap_or(CURRENT_VERSION).trim();
    let latest_clean = tag.trim_start_matches('v').to_string();
    let gpu_vendor = v["gpu_vendor"].as_str().unwrap_or("");
    let target_edition = resolve_target_edition(gpu_vendor);
    let has_update = should_offer_update(CURRENT_VERSION, &latest_clean, EDITION, target_edition);
    let assets = parse_release_assets(&v);
    let original_notes = v["notes"].as_str().unwrap_or("").to_string();
    let edition_label = if target_edition == "amd" { "AMD" } else { "NVIDIA" };

    let (download_url, error, release_notes) = match select_edition_asset(&assets, target_edition) {
        Some((_, url)) => (url, None, original_notes),
        None => {
            let error = format!(
                "No Whiskey {edition_label} edition package was found in the latest release. Click Update Now to open GitHub Releases and download the {edition_label} ZIP manually."
            );
            let release_notes = if has_update {
                let notice = format!(
                    "- {edition_label} edition ZIP missing — click Update Now for manual download from GitHub Releases."
                );
                if original_notes.trim().is_empty() {
                    notice
                } else {
                    format!("{notice}\n{original_notes}")
                }
            } else {
                original_notes
            };
            (String::new(), Some(error), release_notes)
        }
    };

    UpdateCheckResult {
        ok: true,
        has_update,
        current_version: CURRENT_VERSION.into(),
        latest_version: latest_clean,
        release_notes,
        download_url,
        release_url: v["html_url"]
            .as_str()
            .unwrap_or(&format!("https://github.com/{GITHUB_REPO}/releases"))
            .to_string(),
        error,
    }
}

#[derive(Debug, Clone, Serialize)]
struct ReleaseVersionEntry {
    tag: String,
    name: String,
    published_at: String,
    html_url: String,
    download_url: String,
}

#[tauri::command]
async fn list_app_releases() -> Vec<ReleaseVersionEntry> {
    let target_edition = tauri::async_runtime::spawn_blocking(detect_target_edition_blocking)
        .await
        .unwrap_or(EDITION);
    let script = format!(
        r#"
try {{
  $rels = Invoke-RestMethod -Uri 'https://api.github.com/repos/{GITHUB_REPO}/releases?per_page=12' -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }} -TimeoutSec 20
  $out = @()
  foreach ($r in $rels) {{
    $assets = @()
    foreach ($a in $r.assets) {{
      $assets += [PSCustomObject]@{{
        name = [string]$a.name
        url = [string]$a.browser_download_url
      }}
    }}
    $out += [PSCustomObject]@{{
      tag = [string]$r.tag_name
      name = [string]$r.name
      published_at = [string]$r.published_at
      html_url = [string]$r.html_url
      assets = @($assets)
    }}
  }}
  if ($out.Count -eq 0) {{ '[]' }}
  elseif ($out.Count -eq 1) {{ '[' + ($out[0] | ConvertTo-Json -Depth 4 -Compress) + ']' }}
  else {{ $out | ConvertTo-Json -Depth 4 -Compress }}
}} catch {{
  try {{
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $xml = [xml](Invoke-WebRequest -Uri 'https://github.com/{GITHUB_REPO}/releases.atom' -UseBasicParsing -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }} -TimeoutSec 20).Content
    $out = @()
    foreach ($e in @($xml.feed.entry)) {{
      $href = [string]$e.link.href
      if ($href -match '/releases/tag/([^/?#]+)$') {{
        $ftag = $Matches[1]
        $fassets = @(
          [PSCustomObject]@{{ name = "Whiskey-$ftag-NVIDIA-windows.zip"; url = "https://github.com/{GITHUB_REPO}/releases/download/$ftag/Whiskey-$ftag-NVIDIA-windows.zip" }},
          [PSCustomObject]@{{ name = "Whiskey-$ftag-AMD-windows.zip"; url = "https://github.com/{GITHUB_REPO}/releases/download/$ftag/Whiskey-$ftag-AMD-windows.zip" }}
        )
        $out += [PSCustomObject]@{{
          tag = $ftag
          name = [string]$e.title
          published_at = [string]$e.updated
          html_url = $href
          assets = $fassets
        }}
      }}
    }}
    if ($out.Count -eq 0) {{ '[]' }}
    elseif ($out.Count -eq 1) {{ '[' + ($out[0] | ConvertTo-Json -Depth 4 -Compress) + ']' }}
    else {{ $out | ConvertTo-Json -Depth 4 -Compress }}
  }} catch {{
    '[]'
  }}
}}
"#
    );
    let raw = tauri::async_runtime::spawn_blocking(move || run_ps(&script))
        .await
        .unwrap_or_else(|_| "[]".into());
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let tag = item["tag"].as_str()?.trim().to_string();
            if tag.is_empty() {
                return None;
            }
            let assets = parse_release_assets(item);
            let download_url = select_edition_asset(&assets, target_edition)
                .map(|(_, url)| url)
                .unwrap_or_default();
            Some(ReleaseVersionEntry {
                tag,
                name: item["name"].as_str().unwrap_or("").trim().to_string(),
                published_at: item["published_at"].as_str().unwrap_or("").chars().take(10).collect(),
                html_url: item["html_url"]
                    .as_str()
                    .unwrap_or(&format!("https://github.com/{GITHUB_REPO}/releases"))
                    .to_string(),
                download_url,
            })
        })
        .collect()
}

#[tauri::command]
async fn apply_app_update(download_url: String, app: AppHandle) -> ActionResult {
    if download_url.trim().is_empty() {
        return ActionResult {
            ok: false,
            message: "No downloadable binary found in the latest release.".into(),
        };
    }
    let target_edition = tauri::async_runtime::spawn_blocking(detect_target_edition_blocking)
        .await
        .unwrap_or(EDITION);
    let is_zip = match validate_update_url_for_edition(&download_url, target_edition) {
        Ok(is_zip) => is_zip,
        Err(message) => {
            return ActionResult {
                ok: false,
                message,
            };
        }
    };
    let edition_label = if target_edition == "amd" { "AMD" } else { "NVIDIA" };
    let is_zip_ps = if is_zip { "$true" } else { "$false" };
    let Ok(cur_exe) = std::env::current_exe() else {
        return ActionResult {
            ok: false,
            message: "Cannot locate current Whiskey.exe path.".into(),
        };
    };
    let pid = std::process::id();
    let url_esc = download_url.replace('\'', "''");
    let exe_esc = cur_exe.to_string_lossy().replace('\'', "''");

    let exe_dir = cur_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Start-Sleep -Seconds 1
try {{ Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue }} catch {{}}
Start-Sleep -Milliseconds 500
$tmpZip = Join-Path $env:TEMP 'whiskey-update.zip'
$tmpDir = Join-Path $env:TEMP 'whiskey-update-stage'
if (Test-Path $tmpZip) {{ Remove-Item -Force $tmpZip -ErrorAction SilentlyContinue }}
if (Test-Path $tmpDir) {{ Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue }}
try {{
  Invoke-WebRequest -Uri '{url_esc}' -OutFile $tmpZip -UseBasicParsing -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  if ({is_zip_ps}) {{
    Expand-Archive -LiteralPath $tmpZip -DestinationPath $tmpDir -Force
    $newExe = Get-ChildItem -Path $tmpDir -Recurse -Filter 'Whiskey.exe' | Select-Object -First 1
    if (-not $newExe) {{
      $newExe = Get-ChildItem -Path $tmpDir -Recurse -Filter 'Whiskey-{edition_label}.exe' | Select-Object -First 1
    }}
    if ($newExe) {{
      for ($i = 0; $i -lt 6; $i++) {{
        try {{ Copy-Item -Force $newExe.FullName '{exe_esc}'; break }} catch {{ Start-Sleep -Milliseconds 600 }}
      }}
    }}
    $newLarp = Get-ChildItem -Path $tmpDir -Recurse -Filter 'larp.exe' | Select-Object -First 1
    if ($newLarp -and '{exe_dir}') {{
      $rootLarp = Join-Path '{exe_dir}' 'larp.exe'
      for ($i = 0; $i -lt 6; $i++) {{
        try {{ Copy-Item -Force $newLarp.FullName $rootLarp; break }} catch {{ Start-Sleep -Milliseconds 600 }}
      }}
      $legacyLarp = Join-Path (Join-Path '{exe_dir}' 'bin') 'larp.exe'
      if (Test-Path $legacyLarp) {{
        for ($i = 0; $i -lt 6; $i++) {{
          try {{ Copy-Item -Force $newLarp.FullName $legacyLarp; break }} catch {{ Start-Sleep -Milliseconds 600 }}
        }}
      }}
    }}
    $newSdl = Get-ChildItem -Path $tmpDir -Recurse -Filter 'SDL3.dll' | Select-Object -First 1
    if ($newSdl -and '{exe_dir}') {{
      $rootSdl = Join-Path '{exe_dir}' 'SDL3.dll'
      for ($i = 0; $i -lt 6; $i++) {{
        try {{ Copy-Item -Force $newSdl.FullName $rootSdl; break }} catch {{ Start-Sleep -Milliseconds 600 }}
      }}
      $legacyLarpBinForSdl = Join-Path (Join-Path '{exe_dir}' 'bin') 'larp.exe'
      if (Test-Path $legacyLarpBinForSdl) {{
        $legacySdl = Join-Path (Join-Path '{exe_dir}' 'bin') 'SDL3.dll'
        for ($i = 0; $i -lt 6; $i++) {{
          try {{ Copy-Item -Force $newSdl.FullName $legacySdl; break }} catch {{ Start-Sleep -Milliseconds 600 }}
        }}
      }}
    }}
    $newSr = Get-ChildItem -Path $tmpDir -Recurse -Directory -Filter 'shader-replace' | Select-Object -First 1
    if ($newSr -and '{exe_dir}') {{
      $srExts = @('.dxil', '.interface', '.views', '.cbvs', '.srvs', '.tsrvs', '.tuavs')
      foreach ($srTarget in @((Join-Path '{exe_dir}' 'shader-replace'), (Join-Path (Join-Path '{exe_dir}' 'bin') 'shader-replace'))) {{
        if ($srTarget -like '*\bin\shader-replace' -and -not (Test-Path $srTarget)) {{ continue }}
        New-Item -ItemType Directory -Force -Path $srTarget | Out-Null
        Get-ChildItem -Path $srTarget -Recurse -File -ErrorAction SilentlyContinue | Where-Object {{ $srExts -contains $_.Extension.ToLowerInvariant() }} | ForEach-Object {{
          $rel = $_.FullName.Substring($srTarget.Length).TrimStart('\')
          if (-not (Test-Path (Join-Path $newSr.FullName $rel))) {{
            Remove-Item -Force $_.FullName -ErrorAction SilentlyContinue
          }}
        }}
        Copy-Item -Path (Join-Path $newSr.FullName '*') -Destination $srTarget -Recurse -Force -ErrorAction SilentlyContinue
      }}
    }}
    $newD3d = Get-ChildItem -Path $tmpDir -Recurse -Directory -Filter 'D3D12' | Select-Object -First 1
    if ($newD3d -and '{exe_dir}') {{
      $dstD3d = Join-Path '{exe_dir}' 'D3D12'
      New-Item -ItemType Directory -Force -Path $dstD3d | Out-Null
      Copy-Item -Path (Join-Path $newD3d.FullName '*') -Destination $dstD3d -Recurse -Force -ErrorAction SilentlyContinue
      $legacyLarpBin = Join-Path (Join-Path '{exe_dir}' 'bin') 'larp.exe'
      if (Test-Path $legacyLarpBin) {{
        $legacyD3d = Join-Path (Join-Path '{exe_dir}' 'bin') 'D3D12'
        New-Item -ItemType Directory -Force -Path $legacyD3d | Out-Null
        Copy-Item -Path (Join-Path $newD3d.FullName '*') -Destination $legacyD3d -Recurse -Force -ErrorAction SilentlyContinue
      }}
    }}
    $newXess = Get-ChildItem -Path $tmpDir -Recurse -Directory -Filter 'xess' | Select-Object -First 1
    if ($newXess -and '{exe_dir}') {{
      $dstXess = Join-Path '{exe_dir}' 'xess'
      New-Item -ItemType Directory -Force -Path $dstXess | Out-Null
      Copy-Item -Path (Join-Path $newXess.FullName '*') -Destination $dstXess -Recurse -Force -ErrorAction SilentlyContinue
    }}
  }} else {{
    for ($i = 0; $i -lt 6; $i++) {{
      try {{ Copy-Item -Force $tmpZip '{exe_esc}'; break }} catch {{ Start-Sleep -Milliseconds 600 }}
    }}
  }}
}} finally {{
  Remove-Item -Force $tmpZip -ErrorAction SilentlyContinue
  Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}}
Start-Process -FilePath '{exe_esc}'
"#
    );

    let script_path = std::env::temp_dir().join("whiskey-self-update.ps1");
    if let Err(e) = fs::write(&script_path, script) {
        return ActionResult {
            ok: false,
            message: format!("Could not prepare updater: {e}"),
        };
    }

    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        &script_path.to_string_lossy(),
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    match cmd.spawn() {
        Ok(_) => {
            app.exit(0);
            ActionResult {
                ok: true,
                message: "Updating Whiskey and restarting...".into(),
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: format!("Failed to launch updater: {e}"),
        },
    }
}

// ---------------- Untested settings.ini Editor ----------------

fn settings_ini_path(runtime_root: &str, data_dir: &str) -> PathBuf {
    let d_root = if !data_dir.trim().is_empty() {
        PathBuf::from(data_dir.trim())
    } else {
        PathBuf::from(runtime_root).join("data")
    };
    d_root.join("7952987A").join("settings.ini")
}

fn upscaler_scale_to_ini(scale: &str) -> Option<&'static str> {
    match scale.trim() {
        "1" | "1.0" => Some("native"),
        "0.77" => Some("ultra quality"),
        "0.667" => Some("quality"),
        "0.58" => Some("balanced"),
        "0.5" | "0.50" => Some("performance"),
        "0.333" | "0.3333" => Some("ultra performance"),
        _ => None,
    }
}

fn ini_to_upscaler_scale(mode: &str) -> Option<&'static str> {
    match mode.trim().to_ascii_lowercase().as_str() {
        "native" => Some("1.0"),
        "ultra quality" => Some("0.77"),
        "quality" => Some("0.667"),
        "balanced" => Some("0.58"),
        "performance" => Some("0.5"),
        "ultra performance" => Some("0.3333"),
        _ => None,
    }
}

fn sharpening_to_ini(s: &str) -> String {
    let t = s.trim();
    if t.eq_ignore_ascii_case("off") || t == "0" || t == "0.0" {
        "off".into()
    } else if t == "1.0" || t == "1" {
        "1".into()
    } else {
        t.to_string()
    }
}

fn ini_to_sharpening(s: &str) -> String {
    let t = s.trim();
    if t.eq_ignore_ascii_case("off") || t == "0" || t == "0.0" {
        "off".into()
    } else if t == "1" {
        "1.0".into()
    } else {
        t.to_string()
    }
}

fn build_picture_sync_map(cfg: &WhiskeyConfig) -> Vec<(&'static str, String)> {
    let root = PathBuf::from(&cfg.runtime_root);
    let mfg_ready = EDITION != "amd" && cfg.mfg_unlocker && resolve_mfg_dll_path(&root).is_some();
    let effective_fg = match cfg.frame_gen.as_str() {
        "3x" | "4x" | "5x" | "6x" if !mfg_ready && !matches!(cfg.frame_generator.as_str(), "xess" | "mvfg") => "2x",
        other => other,
    };
    let fg_ini = match effective_fg {
        "off" | "2x" | "3x" | "4x" | "5x" | "6x" => effective_fg.to_string(),
        _ => "default".into(),
    };
    let fg_gen = if EDITION == "amd" && cfg.frame_generator == "dlss" {
        "fsr".to_string()
    } else if cfg.frame_generator.eq_ignore_ascii_case("dittosr") {
        "ditto".to_string()
    } else if matches!(cfg.frame_generator.as_str(), "dlss" | "fsr" | "ditto" | "mvfg" | "xess") {
        cfg.frame_generator.clone()
    } else {
        "default".into()
    };
    let fps_ini = match cfg.fps_cap.trim() {
        "30" | "40" | "60" | "120" => cfg.fps_cap.trim().to_string(),
        _ => "default".into(),
    };
    let upscaler_mode_ini = if cfg.upscaler == "off" {
        "default".into()
    } else {
        upscaler_scale_to_ini(&cfg.upscaler_scale)
            .unwrap_or("default")
            .to_string()
    };
    let frame_warp_on = EDITION != "amd" && cfg.frame_warp && is_latewarp_installed(&root);
    let reach_ini = match cfg.frame_warp_reach.trim() {
        "1.0" | "1.5" | "1.9" | "2.5" | "3.0" | "4.0" => cfg.frame_warp_reach.trim().to_string(),
        _ => "1.9".into(),
    };
    let motion_blur_ini = match cfg.motion_blur.trim() {
        "off" | "on" | "default" => cfg.motion_blur.trim().to_string(),
        _ => "default".into(),
    };
    let motion_blur_limit_ini = match cfg.motion_blur_limit.trim() {
        v @ ("4" | "8" | "12" | "16" | "24" | "32") => v.to_string(),
        _ => "default".into(),
    };
    let motion_blur_scale_ini = match cfg.motion_blur_scale.trim() {
        v @ ("0.25" | "0.5" | "0.75" | "1" | "1.5" | "2") => v.to_string(),
        _ => "default".into(),
    };
    let gamma_ini = {
        let g = cfg.gamma.trim();
        if g.parse::<u32>().is_ok_and(|v| v <= 30) {
            g.to_string()
        } else {
            "default".into()
        }
    };
    let sync_interval_ini = match cfg.sync_interval.trim() {
        v @ ("1" | "2" | "3" | "4") => v.to_string(),
        _ => "default".into(),
    };
    let scaling_mode_ini = match cfg.scaling_mode.trim() {
        v @ ("1/1" | "1/2" | "2/3" | "3/4" | "4/5" | "5/6" | "7/8" | "9/10" | "11/12" | "14/15" | "29/30") => {
            v.to_string()
        }
        _ => "default".into(),
    };
    let nvapi_cvv_ini = if EDITION != "amd" && cfg.nvapi_cvv {
        "on".to_string()
    } else {
        "off".to_string()
    };
    let exposure_ini = if cfg.exposure.trim().is_empty() {
        "default".into()
    } else {
        cfg.exposure.trim().to_string()
    };
    let color_filter_ini = match cfg.color_filter.trim() {
        v @ ("0%" | "25%" | "50%" | "75%" | "100%") => v.to_string(),
        _ => "default".into(),
    };
    let crowd_ini = if cfg.crowd_density.trim().is_empty() {
        "default".into()
    } else {
        cfg.crowd_density.trim().to_string()
    };
    let traffic_ini = if cfg.traffic_density.trim().is_empty() {
        "default".into()
    } else {
        cfg.traffic_density.trim().to_string()
    };
    let hud_place_ini = match cfg.hud_placement.trim() {
        "centered" | "screen edges" => cfg.hud_placement.trim().to_string(),
        _ => "default".into(),
    };
    let hud_scale_ini = match cfg.hud_scale.trim() {
        "50%" | "75%" | "100%" | "125%" | "150%" => cfg.hud_scale.trim().to_string(),
        _ => "default".into(),
    };
    let lang_ini = match cfg.language.trim() {
        "en" | "de" | "fr" | "pl" | "tr" | "zh-CN" | "zh-TW" | "es" | "pt-BR" | "ru" | "it" => {
            cfg.language.trim().to_string()
        }
        _ => "default".into(),
    };

    let nr_on = EDITION != "amd" && cfg.neural_rendering;
    let nr_scale_ini = match cfg.neural_rendering_scale.trim() {
        "100%" | "75%" | "50%" | "25%" => cfg.neural_rendering_scale.trim().to_string(),
        _ => "100%".into(),
    };

    let is_ps5_pro = cfg.console.trim().eq_ignore_ascii_case("ps5-pro");
    let reflex_ini = if is_ps5_pro && EDITION != "amd" && cfg.reflex == "on" {
        "boost".to_string()
    } else {
        cfg.reflex.clone()
    };

    vec![
        ("language", lang_ini),
        ("frame_rate", fps_ini),
        ("upscaler", cfg.upscaler.clone()),
        ("upscaler_mode", upscaler_mode_ini),
        ("scaling_mode", scaling_mode_ini),
        ("upscaler_sharpening", sharpening_to_ini(&cfg.sharpening)),
        ("neural_rendering", if nr_on { "on" } else { "off" }.into()),
        ("neural_rendering_scale", nr_scale_ini),
        ("hud_placement", hud_place_ini),
        ("hud_scale", hud_scale_ini),
        ("exposure", exposure_ini),
        ("gamma", gamma_ini),
        ("color_filter", color_filter_ini),
        ("frame_generation", fg_ini),
        ("frame_generator", fg_gen),
        ("reflex", reflex_ini),
        ("frame_warp", if frame_warp_on { "on" } else { "off" }.into()),
        ("frame_warp_reach", reach_ini),
        ("texture_detail", cfg.texture_detail.clone()),
        ("nvapi_cvv", nvapi_cvv_ini),
        ("first_person", if cfg.first_person { "on" } else { "off" }.into()),
        (
            "first_person_fov",
            match cfg.first_person_fov.trim() {
                v @ ("60" | "65" | "70" | "75" | "80" | "85" | "90" | "95" | "100" | "105" | "110" | "115" | "120") => {
                    v.to_string()
                }
                _ => "default".into(),
            },
        ),
        ("crowd_density", crowd_ini),
        ("traffic_density", traffic_ini),
        ("motion_blur", motion_blur_ini),
        ("motion_blur_limit", motion_blur_limit_ini),
        ("motion_blur_scale", motion_blur_scale_ini),
        ("sync_interval", sync_interval_ini),
    ]
}

/// Curated PS5 Pro visual overrides applied on top of `Series X` (`12 GB+ VRAM`).
/// Cleanly stripped back to stock when switching to `Series S` or `Series X`.
const PS5_PRO_UNTESTED_OVERRIDES: &[(&str, &str)] = &[
    ("bvh_quality", "ultra"),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("global_illumination_quality", "high"),
    ("reflection_quality", "high"),
    ("mirror_quality", "high"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("shadow_soft_shadows", "high"),
    ("directional_screen_space_shadow_quality", "2"),
    ("lighting_quality", "high"),
    ("particle_quality", "high"),
    ("subsurface_scatter_quality", "high"),
    ("tessellation", "high"),
    ("texture_quality", "high"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "high"),
    ("async_compute_enabled", "on"),
    ("damage_models_enabled", "on"),
    ("decal_quality", "high"),
    ("decoration_resolution_shift", "0"),
    ("deepsurface_quality", "high"),
    ("fur_display_quality", "high"),
    ("hair_gpu_memory_budget", "high"),
    ("hair_simulation_quality", "high"),
    ("texture_streaming_quality", "medium"),
    ("ped_max_texture_quality", "high"),
    ("ped_prop_max_texture_quality", "high"),
    ("pom_quality", "high"),
    ("shadow_alpha_shadow_quality", "high"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_grass_shadows", "high"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "on"),
    ("tree_tessellation_enabled", "off"),
    ("vehicle_max_texture_quality", "ultra"),
    ("vehicle_hd_count", "2"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "on"),
    ("water_lighting_quality", "high"),
    ("water_simulation_quality", "high"),
    ("water_surface_wave_sim_quality", "high"),
    ("weapon_max_texture_quality", "medium"),
    ("map_msaa", "on"),
    ("vrs_enabled", "on"),
    ("timecycle_quality", "medium"),
];

fn sync_picture_to_settings_ini_at(path: &Path, cfg: &WhiskeyConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing = fs::read_to_string(path).unwrap_or_default();
    const DROP_STALE_KEYS: &[&str] = &[
        "display_mode",
        "hdr",
        "hdr_paper_white",
        "panel_scale",
        "perf_alerts",
        "rain_fix",
        "draw_scale",
    ];

    let desired = build_picture_sync_map(cfg);
    let desired_map: HashMap<&str, &str> = desired.iter().map(|(k, v)| (*k, v.as_str())).collect();

    let mut out_lines: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut in_picture = false;
    let mut in_untested = false;
    let mut had_picture = false;
    let mut had_untested = false;
    let mut wrote_object_lod = false;
    let mut wrote_vrs = false;
    let is_ps5_pro = cfg.console.trim().eq_ignore_ascii_case("ps5-pro");
    let mut seen_pro: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let pro_map: HashMap<&str, &str> = PS5_PRO_UNTESTED_OVERRIDES.iter().copied().collect();
    let desired_object_lod: Option<&str> = match cfg.object_lod.trim() {
        v @ ("0.25" | "0.5" | "0.6" | "0.75" | "0.85" | "1" | "1.25" | "1.5" | "2" | "4") => Some(v),
        _ => None,
    };

    for raw_line in existing.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_picture {
                for &(k, ref v) in &desired {
                    if !seen.contains(k) {
                        out_lines.push(format!("{k} = {v}"));
                        seen.insert(k);
                    }
                }
            }
            if in_untested {
                if let Some(lod) = desired_object_lod {
                    if !wrote_object_lod {
                        out_lines.push(format!("object_detail_distance = {lod}"));
                        wrote_object_lod = true;
                    }
                }
                if cfg.vrs_enabled && !wrote_vrs {
                    out_lines.push("vrs_enabled = on".to_string());
                    wrote_vrs = true;
                    seen_pro.insert("vrs_enabled");
                }
                if is_ps5_pro {
                    for &(k, v) in PS5_PRO_UNTESTED_OVERRIDES {
                        if !seen_pro.contains(k) {
                            out_lines.push(format!("{k} = {v}"));
                            seen_pro.insert(k);
                        }
                    }
                }
            }
            in_picture = trimmed.eq_ignore_ascii_case("[picture]");
            in_untested = trimmed.eq_ignore_ascii_case("[untested]");
            if in_picture {
                had_picture = true;
            }
            if in_untested {
                had_untested = true;
            }
            out_lines.push(raw_line.to_string());
            continue;
        }

        if in_picture && !trimmed.is_empty() && !trimmed.starts_with(';') && !trimmed.starts_with('#') {
            if let Some((k, _)) = trimmed.split_once('=') {
                let key = k.trim();
                if DROP_STALE_KEYS.contains(&key) {
                    continue;
                }
                if let Some((&canon_key, &new_val)) = desired_map.get_key_value(key) {
                    if !seen.contains(canon_key) {
                        out_lines.push(format!("{canon_key} = {new_val}"));
                        seen.insert(canon_key);
                    }
                    continue;
                }
            }
        }
        if in_untested && !trimmed.is_empty() && !trimmed.starts_with(';') && !trimmed.starts_with('#') {
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim();
                let cur_val = v.trim();
                if key == "object_detail_distance" {
                    if let Some(lod) = desired_object_lod {
                        if !wrote_object_lod {
                            out_lines.push(format!("object_detail_distance = {lod}"));
                            wrote_object_lod = true;
                        }
                        continue;
                    }
                } else if key == "vrs_enabled" {
                    if !wrote_vrs {
                        if cfg.vrs_enabled || is_ps5_pro {
                            out_lines.push("vrs_enabled = on".to_string());
                        } else if cur_val.eq_ignore_ascii_case("on") {
                            out_lines.push("vrs_enabled = default".to_string());
                        } else {
                            out_lines.push(raw_line.to_string());
                        }
                        wrote_vrs = true;
                        seen_pro.insert("vrs_enabled");
                    }
                    continue;
                } else if let Some((&canon_k, &pro_val)) = pro_map.get_key_value(key) {
                    if is_ps5_pro {
                        if !seen_pro.contains(canon_k) {
                            out_lines.push(format!("{canon_k} = {pro_val}"));
                            seen_pro.insert(canon_k);
                        }
                        continue;
                    } else if cur_val.eq_ignore_ascii_case(pro_val) {
                        // Cleanly strip PS5 Pro curated overrides when switching back to Series S / Series X.
                        continue;
                    }
                }
            }
        }
        out_lines.push(raw_line.to_string());
    }

    if in_picture {
        for &(k, ref v) in &desired {
            if !seen.contains(k) {
                out_lines.push(format!("{k} = {v}"));
            }
        }
    } else if !had_picture {
        let mut pic_lines = vec!["[picture]".to_string()];
        for &(k, ref v) in &desired {
            pic_lines.push(format!("{k} = {v}"));
        }
        if !out_lines.is_empty() {
            pic_lines.push(String::new());
            pic_lines.extend(out_lines);
        }
        out_lines = pic_lines;
    }
    let need_untested_tail = (desired_object_lod.is_some() && !wrote_object_lod)
        || (is_ps5_pro && seen_pro.len() < PS5_PRO_UNTESTED_OVERRIDES.len())
        || (cfg.vrs_enabled && !wrote_vrs);
    if need_untested_tail {
        if !had_untested {
            if !out_lines.is_empty() && !out_lines.last().is_some_and(|l| l.is_empty()) {
                out_lines.push(String::new());
            }
            out_lines.push("[untested]".to_string());
        }
        if let Some(lod) = desired_object_lod {
            if !wrote_object_lod {
                out_lines.push(format!("object_detail_distance = {lod}"));
            }
        }
        if cfg.vrs_enabled && !wrote_vrs {
            out_lines.push("vrs_enabled = on".to_string());
            seen_pro.insert("vrs_enabled");
        }
        if is_ps5_pro {
            for &(k, v) in PS5_PRO_UNTESTED_OVERRIDES {
                if !seen_pro.contains(k) {
                    out_lines.push(format!("{k} = {v}"));
                    seen_pro.insert(k);
                }
            }
        }
    }

    let content = out_lines.join("\r\n") + "\r\n";
    let tmp = path.with_extension("ini.tmp");
    if fs::write(&tmp, &content).and_then(|_| fs::rename(&tmp, path)).is_err() {
        fs::write(path, &content).map_err(|e| format!("Failed to sync settings.ini: {e}"))?;
    }
    Ok(())
}

fn sync_picture_to_settings_ini(cfg: &WhiskeyConfig) -> Result<(), String> {
    if cfg.runtime_root.trim().is_empty() {
        return Ok(());
    }
    let path = settings_ini_path(&cfg.runtime_root, &cfg.data_dir);
    sync_picture_to_settings_ini_at(&path, cfg)
}

fn apply_picture_ini_to_config(cfg: &mut WhiskeyConfig, text: &str) -> bool {
    let mut in_picture = false;
    let mut in_untested = false;
    let mut changed = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_picture = line.eq_ignore_ascii_case("[picture]");
            in_untested = line.eq_ignore_ascii_case("[untested]");
            continue;
        }
        if in_untested {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == "object_detail_distance" {
                    let val = v.trim();
                    if matches!(val, "0.25" | "0.5" | "0.6" | "0.75" | "0.85" | "1" | "1.25" | "1.5" | "2" | "4")
                        && cfg.object_lod != val
                    {
                        cfg.object_lod = val.to_string();
                        changed = true;
                    }
                }
            }
            continue;
        }
        if !in_picture {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let key = k.trim();
        let val = v.split([';', '#']).next().unwrap_or("").trim();
        if val.is_empty() || val.eq_ignore_ascii_case("default") {
            continue;
        }
        match key {
            "language"
                if matches!(
                    val,
                    "en" | "de" | "fr" | "pl" | "tr" | "zh-CN" | "zh-TW" | "es" | "pt-BR" | "ru" | "it"
                ) && cfg.language != val =>
            {
                cfg.language = val.to_string();
                changed = true;
            }
            "frame_rate" if matches!(val, "30" | "40" | "60" | "120") && cfg.fps_cap != val => {
                cfg.fps_cap = val.to_string();
                changed = true;
            }
            "upscaler" if matches!(val, "off" | "dlss" | "fsr" | "dittosr" | "xess") && cfg.upscaler != val => {
                cfg.upscaler = val.to_string();
                changed = true;
            }
            "upscaler_mode" => {
                if let Some(scale) = ini_to_upscaler_scale(val) {
                    if cfg.upscaler_scale != scale {
                        cfg.upscaler_scale = scale.to_string();
                        changed = true;
                    }
                }
            }
            "upscaler_sharpening" => {
                let sh = ini_to_sharpening(val);
                if cfg.sharpening != sh {
                    cfg.sharpening = sh;
                    changed = true;
                }
            }
            "neural_rendering" if matches!(val, "on" | "off") => {
                let b = val == "on";
                if cfg.neural_rendering != b {
                    cfg.neural_rendering = b;
                    changed = true;
                }
            }
            "neural_rendering_scale" if matches!(val, "100%" | "75%" | "50%" | "25%") && cfg.neural_rendering_scale != val => {
                cfg.neural_rendering_scale = val.to_string();
                changed = true;
            }
            "hud_placement" if matches!(val, "centered" | "screen edges") && cfg.hud_placement != val => {
                cfg.hud_placement = val.to_string();
                changed = true;
            }
            "hud_scale" if matches!(val, "50%" | "75%" | "100%" | "125%" | "150%") && cfg.hud_scale != val => {
                cfg.hud_scale = val.to_string();
                changed = true;
            }
            "frame_generation" if matches!(val, "off" | "2x" | "3x" | "4x" | "5x" | "6x") && cfg.frame_gen != val => {
                cfg.frame_gen = val.to_string();
                changed = true;
            }
            "frame_generator" if matches!(val, "dlss" | "fsr" | "ditto" | "dittosr" | "mvfg" | "xess") => {
                let norm = if val == "dittosr" { "ditto" } else { val };
                if cfg.frame_generator != norm {
                    cfg.frame_generator = norm.to_string();
                    changed = true;
                }
            }
            "scaling_mode"
                if matches!(
                    val,
                    "1/1" | "1/2" | "2/3" | "3/4" | "4/5" | "5/6" | "7/8" | "9/10" | "11/12" | "14/15" | "29/30"
                ) && cfg.scaling_mode != val =>
            {
                cfg.scaling_mode = val.to_string();
                changed = true;
            }
            "nvapi_cvv" if matches!(val, "on" | "off") => {
                let b = EDITION != "amd" && val == "on";
                if cfg.nvapi_cvv != b {
                    cfg.nvapi_cvv = b;
                    changed = true;
                }
            }
            "reflex" if matches!(val, "off" | "on" | "boost") && cfg.reflex != val => {
                cfg.reflex = val.to_string();
                changed = true;
            }
            "frame_warp" if matches!(val, "on" | "off") => {
                let b = val == "on";
                if cfg.frame_warp != b {
                    cfg.frame_warp = b;
                    changed = true;
                }
            }
            "frame_warp_reach" if matches!(val, "1.0" | "1.5" | "1.9" | "2.5" | "3.0" | "4.0") && cfg.frame_warp_reach != val => {
                cfg.frame_warp_reach = val.to_string();
                changed = true;
            }
            "texture_detail" if matches!(val, "full" | "1 level down" | "2 levels down") && cfg.texture_detail != val => {
                cfg.texture_detail = val.to_string();
                changed = true;
            }
            "first_person" if matches!(val, "on" | "off") => {
                let b = val == "on";
                if cfg.first_person != b {
                    cfg.first_person = b;
                    changed = true;
                }
            }
            "first_person_fov"
                if matches!(
                    val,
                    "60" | "65" | "70" | "75" | "80" | "85" | "90" | "95" | "100" | "105" | "110" | "115" | "120"
                ) && cfg.first_person_fov != val =>
            {
                cfg.first_person_fov = val.to_string();
                changed = true;
            }
            "crowd_density" if cfg.crowd_density != val => {
                cfg.crowd_density = val.to_string();
                changed = true;
            }
            "traffic_density" if cfg.traffic_density != val => {
                cfg.traffic_density = val.to_string();
                changed = true;
            }
            "motion_blur" if matches!(val, "off" | "on") && cfg.motion_blur != val => {
                cfg.motion_blur = val.to_string();
                changed = true;
            }
            "motion_blur_limit" if matches!(val, "4" | "8" | "12" | "16" | "24" | "32") && cfg.motion_blur_limit != val => {
                cfg.motion_blur_limit = val.to_string();
                changed = true;
            }
            "motion_blur_scale" if matches!(val, "0.25" | "0.5" | "0.75" | "1" | "1.5" | "2") && cfg.motion_blur_scale != val => {
                cfg.motion_blur_scale = val.to_string();
                changed = true;
            }
            "gamma" if val.parse::<u32>().is_ok_and(|v| v <= 30) && cfg.gamma != val => {
                cfg.gamma = val.to_string();
                changed = true;
            }
            "sync_interval" if matches!(val, "1" | "2" | "3" | "4") && cfg.sync_interval != val => {
                cfg.sync_interval = val.to_string();
                changed = true;
            }
            "exposure" if cfg.exposure != val => {
                cfg.exposure = val.to_string();
                changed = true;
            }
            "color_filter"
                if matches!(val, "0%" | "25%" | "50%" | "75%" | "100%") && cfg.color_filter != val =>
            {
                cfg.color_filter = val.to_string();
                changed = true;
            }
            _ => {}
        }
    }
    changed
}

fn sync_picture_from_settings_ini_if_newer(cfg: &mut WhiskeyConfig, cfg_json_path: &Path) -> bool {
    if cfg.runtime_root.trim().is_empty() {
        return false;
    }
    let ini_path = settings_ini_path(&cfg.runtime_root, &cfg.data_dir);
    let Ok(ini_meta) = fs::metadata(&ini_path) else {
        return false;
    };
    let Ok(ini_mtime) = ini_meta.modified() else {
        return false;
    };
    if let Ok(cfg_mtime) = fs::metadata(cfg_json_path).and_then(|m| m.modified()) {
        if ini_mtime <= cfg_mtime {
            return false;
        }
    }
    let Ok(text) = fs::read_to_string(&ini_path) else {
        return false;
    };
    apply_picture_ini_to_config(cfg, &text)
}

fn menu_style_ini_path(runtime_root: &str, data_dir: &str) -> PathBuf {
    settings_ini_path(runtime_root, data_dir).with_file_name("menu_style.ini")
}

fn sync_menu_style_to_ini_at(path: &Path, style: &str) -> Result<(), String> {
    let norm = if style.trim().eq_ignore_ascii_case("classic") {
        "classic"
    } else {
        "new"
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing = fs::read_to_string(path).unwrap_or_default();
    let mut out_lines: Vec<String> = Vec::new();
    let mut wrote_style = false;
    for raw in existing.lines() {
        let t = raw.trim();
        if !t.is_empty() && !t.starts_with('#') && !t.starts_with(';') {
            if let Some((k, _)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case("style") {
                    if !wrote_style {
                        out_lines.push(format!("style = {norm}"));
                        wrote_style = true;
                    }
                    continue;
                }
            }
        }
        out_lines.push(raw.to_string());
    }
    if !wrote_style {
        out_lines.push(format!("style = {norm}"));
    }
    let content = out_lines.join("\n") + "\n";
    let tmp = path.with_extension("ini.tmp");
    if fs::write(&tmp, &content).and_then(|_| fs::rename(&tmp, path)).is_err() {
        fs::write(path, &content).map_err(|e| format!("Failed to sync menu_style.ini: {e}"))?;
    }
    Ok(())
}

fn sync_menu_style_to_ini(cfg: &WhiskeyConfig) -> Result<(), String> {
    if cfg.runtime_root.trim().is_empty() {
        return Ok(());
    }
    let path = menu_style_ini_path(&cfg.runtime_root, &cfg.data_dir);
    sync_menu_style_to_ini_at(&path, &cfg.f10_style)
}

fn sync_menu_style_from_ini_if_newer(cfg: &mut WhiskeyConfig, cfg_json_path: &Path) -> bool {
    if cfg.runtime_root.trim().is_empty() {
        return false;
    }
    let ini_path = menu_style_ini_path(&cfg.runtime_root, &cfg.data_dir);
    let Ok(ini_meta) = fs::metadata(&ini_path) else {
        return false;
    };
    let Ok(ini_mtime) = ini_meta.modified() else {
        return false;
    };
    if let Ok(cfg_mtime) = fs::metadata(cfg_json_path).and_then(|m| m.modified()) {
        if ini_mtime <= cfg_mtime {
            return false;
        }
    }
    let Ok(text) = fs::read_to_string(&ini_path) else {
        return false;
    };
    for raw in text.lines() {
        let t = raw.trim();
        if let Some((k, v)) = t.split_once('=') {
            if k.trim().eq_ignore_ascii_case("style") {
                let norm = if v.trim().eq_ignore_ascii_case("classic") {
                    "classic"
                } else {
                    "new"
                };
                if cfg.f10_style != norm {
                    cfg.f10_style = norm.to_string();
                    return true;
                }
            }
        }
    }
    false
}

fn canonical_untested_key(key: &str) -> &str {
    match key {
        "decoration_resolution_shift" => "decoration_texture_shift",
        "lod_scale" => "object_detail_distance",
        "tex_lod_scale_global" => "texture_distance_all",
        "tex_lod_scale_mat_high" => "texture_distance_high_mat",
        "tex_lod_scale_mat_med" => "texture_distance_medium_mat",
        "tex_lod_scale_mat_low" => "texture_distance_low_mat",
        "tex_lod_scale_buildings" => "texture_distance_buildings",
        "tex_lod_scale_objects" => "texture_distance_objects",
        "tex_lod_scale_hd" => "texture_distance_hd_models",
        "tex_lod_scale_orphan_hd" => "texture_distance_lone_hd",
        "tex_lod_scale_lod" => "texture_distance_distant",
        "tex_lod_scale_slod1" => "texture_distance_far_1",
        "tex_lod_scale_slod2" => "texture_distance_far_2",
        "tex_lod_scale_slod3" => "texture_distance_far_3",
        "tex_lod_scale_slod4" => "texture_distance_far_4",
        "max_tex_upgrades_per_frame" => "texture_upgrades_a_frame",
        "ped_max_texture_quality" => "people_texture_limit",
        "ped_prop_max_texture_quality" => "people_props_texture_limit",
        "vehicle_max_texture_quality" => "vehicle_texture_limit",
        "weapon_max_texture_quality" => "weapon_texture_limit",
        "manual_mip_bias" => "texture_level_bias",
        other => other,
    }
}

#[tauri::command]
fn load_untested_ini(runtime_root: String, data_dir: String) -> HashMap<String, String> {
    let path = settings_ini_path(&runtime_root, &data_dir);
    let mut map = HashMap::new();
    let Ok(text) = fs::read_to_string(&path) else {
        return map;
    };
    let mut in_untested = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_untested = line.eq_ignore_ascii_case("[untested]");
            continue;
        }
        if in_untested {
            if let Some((k, v)) = line.split_once('=') {
                let raw_key = k.trim();
                let val = v.split([';', '#']).next().unwrap_or("").trim();
                if !raw_key.is_empty() && !val.is_empty() {
                    let canon = canonical_untested_key(raw_key);
                    // Prefer canonical key if already present; otherwise migrate legacy key.
                    if canon == raw_key || !map.contains_key(canon) {
                        map.insert(canon.to_string(), val.to_string());
                    }
                }
            }
        }
    }
    map
}

#[tauri::command]
fn save_untested_ini(
    runtime_root: String,
    data_dir: String,
    values: HashMap<String, String>,
) -> ActionResult {
    let path = settings_ini_path(&runtime_root, &data_dir);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    // Normalize caller keys to canonical names so legacy aliases never get written back.
    let mut norm_values: HashMap<String, String> = HashMap::new();
    for (k, v) in values {
        let canon = canonical_untested_key(k.trim()).to_string();
        if canon == k.trim() || !norm_values.contains_key(&canon) {
            norm_values.insert(canon, v);
        }
    }

    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut out_lines: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut in_untested = false;
    let mut had_untested = false;

    for raw_line in existing.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_untested {
                // Append any newly set keys before leaving [untested]
                let mut missing: Vec<(&String, &String)> = norm_values
                    .iter()
                    .filter(|(k, v)| !seen.contains(*k) && v.as_str() != "default")
                    .collect();
                missing.sort_by(|a, b| a.0.cmp(b.0));
                for (k, v) in missing {
                    out_lines.push(format!("{k} = {v}"));
                    seen.insert(k.clone());
                }
            }
            in_untested = trimmed.eq_ignore_ascii_case("[untested]");
            if in_untested {
                had_untested = true;
            }
            out_lines.push(raw_line.to_string());
            continue;
        }

        if in_untested && !trimmed.is_empty() && !trimmed.starts_with(';') && !trimmed.starts_with('#') {
            if let Some((k, v)) = trimmed.split_once('=') {
                let raw_key = k.trim();
                let canon = canonical_untested_key(raw_key);
                if seen.contains(canon) {
                    // Drop duplicate legacy alias line once canonical key has been emitted.
                    continue;
                }
                if let Some(new_val) = norm_values.get(canon) {
                    out_lines.push(format!("{canon} = {new_val}"));
                    seen.insert(canon.to_string());
                    continue;
                }
                if canon != raw_key {
                    let existing_val = v.trim();
                    out_lines.push(format!("{canon} = {existing_val}"));
                    seen.insert(canon.to_string());
                    continue;
                }
            }
        }
        out_lines.push(raw_line.to_string());
    }

    if in_untested {
        let mut missing: Vec<(&String, &String)> = norm_values
            .iter()
            .filter(|(k, v)| !seen.contains(*k) && v.as_str() != "default")
            .collect();
        missing.sort_by(|a, b| a.0.cmp(b.0));
        for (k, v) in missing {
            out_lines.push(format!("{k} = {v}"));
        }
    } else if !had_untested {
        let mut to_add: Vec<(&String, &String)> = norm_values
            .iter()
            .filter(|(_, v)| v.as_str() != "default")
            .collect();
        if !to_add.is_empty() {
            to_add.sort_by(|a, b| a.0.cmp(b.0));
            if !out_lines.is_empty() {
                out_lines.push(String::new());
            }
            out_lines.push("[untested]".into());
            for (k, v) in to_add {
                out_lines.push(format!("{k} = {v}"));
            }
        }
    }

    let content = out_lines.join("\r\n") + "\r\n";
    let tmp = path.with_extension("ini.tmp");
    if let Err(e) = fs::write(&tmp, &content).and_then(|_| fs::rename(&tmp, &path)) {
        // Fallback direct write if rename fails
        if let Err(e2) = fs::write(&path, &content) {
            return ActionResult {
                ok: false,
                message: format!("Failed to write settings.ini: {e} / {e2}"),
            };
        }
    }

    ActionResult {
        ok: true,
        message: "Saved [untested] settings to settings.ini".into(),
    }
}

const R709_MEDIAFIRE_URL: &str = "https://www.mediafire.com/file/t5rl3x62tpmil39/";
const R709_ZIP_SHA256: &str = "0f817915a303d8cb4d06d5b4f240677c62ab032308b4b1c40e8c60bccf004ef0";
const R709_BACKUP_NAME: &str = "Subtitle-ID-a28d4e425a6423f9.cadangan.zip";

fn is_larp_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq larp.exe", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .to_ascii_lowercase()
                .contains("larp.exe")
        })
        .unwrap_or(false)
}

fn ensure_r709_runner(runtime_root: &Path) -> Result<PathBuf, String> {
    let base = runtime_root.join("cache").join("lang-id-r709");
    let runner = base.join("runner");
    if runner.join("python.exe").is_file()
        && runner.join("subtitle.py").is_file()
        && runner.join("Dialog-ID.zip").is_file()
    {
        return Ok(runner);
    }
    fs::create_dir_all(&base).map_err(|e| format!("Failed to create R709 cache folder: {e}"))?;

    let base_esc = base.to_string_lossy().replace('\'', "''");
    let root_esc = runtime_root.to_string_lossy().replace('\'', "''");
    let outer_dir = base.join("outer");
    let outer_esc = outer_dir.to_string_lossy().replace('\'', "''");
    let zip_path = base.join("r709.zip");
    let zip_esc = zip_path.to_string_lossy().replace('\'', "''");

    let fetch_ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$wantHash = '{R709_ZIP_SHA256}'
$dstZip = '{zip_esc}'
$outerDir = '{outer_esc}'
$found = $null

$candidates = @()
if (Test-Path $dstZip) {{ $candidates += Get-Item $dstZip }}
foreach ($dir in @((Join-Path $env:USERPROFILE 'Downloads'), (Join-Path $env:USERPROFILE 'Desktop'), '{root_esc}')) {{
  if (Test-Path $dir) {{
    $candidates += Get-ChildItem -Path $dir -Filter '*R709*.zip' -File -ErrorAction SilentlyContinue
  }}
}}
foreach ($c in $candidates) {{
  try {{
    $h = (Get-FileHash -Algorithm SHA256 -LiteralPath $c.FullName).Hash.ToLowerInvariant()
    if ($h -eq $wantHash) {{ $found = $c.FullName; break }}
  }} catch {{}}
}}

if ($found) {{
  if ($found -ne $dstZip) {{ Copy-Item -Force -LiteralPath $found -Destination $dstZip }}
}} else {{
  $resp = Invoke-WebRequest -Uri '{R709_MEDIAFIRE_URL}' -UseBasicParsing -Headers @{{ 'User-Agent' = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' }} -TimeoutSec 30
  $m = [regex]::Match($resp.Content, 'https?://download[0-9]+\.mediafire\.com/[^"''\s<>]+')
  if (-not $m.Success) {{ throw 'Could not resolve R709 direct download link from MediaFire.' }}
  $part = $dstZip + '.part'
  if (Test-Path $part) {{ Remove-Item -Force $part -ErrorAction SilentlyContinue }}
  $wc = New-Object System.Net.WebClient
  $wc.Headers.Add('User-Agent', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)')
  $wc.DownloadFile($m.Value, $part)
  $wc.Dispose()
  $dlHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $part).Hash.ToLowerInvariant()
  if ($dlHash -ne $wantHash) {{
    Remove-Item -Force $part -ErrorAction SilentlyContinue
    throw "Downloaded R709 archive SHA-256 mismatch ($dlHash)."
  }}
  Move-Item -Force -LiteralPath $part -Destination $dstZip
}}

if (Test-Path $outerDir) {{ Remove-Item -Recurse -Force $outerDir -ErrorAction SilentlyContinue }}
Expand-Archive -LiteralPath $dstZip -DestinationPath $outerDir -Force
"#
    );

    let out = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &fetch_ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to fetch R709 subtitle pack: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Failed to download or verify R709 subtitle pack.".into()
        } else {
            format!("R709 download failed: {err}")
        });
    }

    let exe_path = fs::read_dir(&outer_dir)
        .ok()
        .and_then(|it| {
            it.flatten().map(|e| e.path()).find(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            })
        })
        .ok_or_else(|| "R709 installer executable not found inside archive.".to_string())?;

    let exe_bytes = fs::read(&exe_path)
        .map_err(|e| format!("Failed to read R709 runner archive: {e}"))?;
    let pk_off = exe_bytes
        .windows(4)
        .position(|w| w == b"PK\x03\x04")
        .ok_or_else(|| "Embedded R709 runner archive header not found.".to_string())?;

    let inner_zip = base.join("inner.zip");
    fs::write(&inner_zip, &exe_bytes[pk_off..])
        .map_err(|e| format!("Failed to stage R709 runner ZIP: {e}"))?;

    if runner.exists() {
        let _ = fs::remove_dir_all(&runner);
    }
    let inner_esc = inner_zip.to_string_lossy().replace('\'', "''");
    let runner_esc = runner.to_string_lossy().replace('\'', "''");
    let unpack_ps = format!(
        "$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'; Expand-Archive -LiteralPath '{inner_esc}' -DestinationPath '{runner_esc}' -Force"
    );
    let unpack = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &unpack_ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to unpack R709 runner: {e}"))?;
    let _ = fs::remove_dir_all(&outer_dir);
    let _ = fs::remove_file(&inner_zip);
    let _ = fs::remove_file(&zip_path);
    if !unpack.status.success() {
        let err = String::from_utf8_lossy(&unpack.stderr).trim().to_string();
        return Err(format!("Failed to unpack R709 runner: {err}"));
    }

    if !runner.join("python.exe").is_file()
        || !runner.join("subtitle.py").is_file()
        || !runner.join("Dialog-ID.zip").is_file()
    {
        return Err("R709 runner files incomplete after extraction.".into());
    }
    let _ = base_esc;
    Ok(runner)
}

fn sync_r709_for_locale(runtime_root: &str, game_dir: &str, locale: &str) -> ActionResult {
    let rt_path = Path::new(runtime_root);
    let stale_overlay = rt_path.join("mods").join("lang-id");
    if stale_overlay.exists() {
        let _ = fs::remove_dir_all(&stale_overlay);
    }

    let trimmed = locale.trim();
    let want_id = trimmed.eq_ignore_ascii_case("id-id") || trimmed.eq_ignore_ascii_case("id");
    let game_path = Path::new(game_dir);
    let backup_exists = game_path.join(R709_BACKUP_NAME).is_file();

    if !want_id && !backup_exists {
        let label = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
            "Auto (Windows Default)"
        } else {
            trimmed
        };
        return ActionResult {
            ok: true,
            message: format!("Game language set to {label}"),
        };
    }

    if is_larp_running() {
        return ActionResult {
            ok: false,
            message: "Close the running game first before switching Bahasa Indonesia.".into(),
        };
    }
    if !game_path.join("data.rpf").is_file() {
        return ActionResult {
            ok: false,
            message: format!("data.rpf not found in Game Folder ({game_dir}). Set Game Folder first."),
        };
    }

    let runner = match ensure_r709_runner(rt_path) {
        Ok(r) => r,
        Err(e) => return ActionResult { ok: false, message: e },
    };

    let mode = if want_id { "pasang" } else { "pulihkan" };
    let out = match Command::new(runner.join("python.exe"))
        .args(["subtitle.py", mode, game_dir])
        .current_dir(&runner)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            return ActionResult {
                ok: false,
                message: format!("Failed to run R709 subtitle runner: {e}"),
            };
        }
    };

    if out.status.success() {
        let msg = if want_id {
            "Bahasa Indonesia R709 active (Sub by Arie Azhari)".into()
        } else {
            let label = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
                "Auto (Windows Default)"
            } else {
                trimmed
            };
            format!("Original subtitles restored · Game language set to {label}")
        };
        ActionResult {
            ok: true,
            message: msg,
        }
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !err.is_empty() { err } else { stdout };
        ActionResult {
            ok: false,
            message: if detail.is_empty() {
                format!("R709 {mode} failed.")
            } else {
                detail
            },
        }
    }
}

#[tauri::command]
fn get_indonesian_pack_status(game_dir: String) -> bool {
    Path::new(&game_dir).join(R709_BACKUP_NAME).is_file()
}

#[tauri::command]
async fn sync_game_locale_pack(
    runtime_root: String,
    game_dir: String,
    locale: String,
) -> ActionResult {
    match tauri::async_runtime::spawn_blocking(move || {
        sync_r709_for_locale(&runtime_root, &game_dir, &locale)
    })
    .await
    {
        Ok(res) => res,
        Err(e) => ActionResult {
            ok: false,
            message: format!("Subtitle sync task failed: {e}"),
        },
    }
}

#[cfg(target_os = "windows")]
fn harden_launcher_dll_search() {
    // LOAD_LIBRARY_SEARCH_SYSTEM32 (0x00000800): prevents proxy DLLs such as winmm.dll
    // sitting beside larp.exe from loading into or crashing Whiskey.exe while leaving
    // child larp.exe processes free to load game mods normally.
    #[link(name = "kernel32")]
    extern "system" {
        fn SetDefaultDllDirectories(directory_flags: u32) -> i32;
    }
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    harden_launcher_dll_search();
    tauri::Builder::default()
        .manage(AppState {
            game_pid: Mutex::new(None),
            prepare_pid: Arc::new(Mutex::new(None)),
            prepare_started: Arc::new(Mutex::new(None)),
            prepare_status: Arc::new(Mutex::new(PrepareStatus::default())),
        })
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            get_system_info,
            is_game_running,
            auto_detect_game_dir,
            resolve_game_folder,
            pick_folder,
            pick_file,
            open_in_explorer,
            open_url,
            open_popup_window,
            launch_game,
            stop_game,
            start_prepare_shaders,
            get_prepare_status,
            cancel_prepare_shaders,
            set_high_perf_gpu,
            set_shader_heap,
            list_fixed_drives,
            apply_pagefile_setting,
            open_pagefile_settings,
            trim_background_ram,
            get_addons_status,
            install_addon_local,
            update_addon_online,
            add_custom_addon,
            toggle_custom_addon,
            verify_addon,
            remove_addon,
            list_saves,
            backup_saves,
            import_saves,
            recover_zero_saves,
            clean_old_cache,
            clear_shader_cache,
            install_dlssg_runtime,
            install_latewarp_runtime,
            read_console_telemetry,
            read_latest_log,
            save_logs_as,
            check_app_update,
            list_app_releases,
            apply_app_update,
            load_untested_ini,
            save_untested_ini,
            get_indonesian_pack_status,
            sync_game_locale_pack
        ])
        .run(tauri::generate_context!())
        .expect("error while running Whiskey");
}

#[cfg(test)]
mod whiskey_launcher_tests {
    use super::*;

    #[test]
    fn wddm_2_7_hags_bits_and_restart_detection() {
        assert_eq!(decode_wddm_2_7_caps(0b00), KernelHagsCaps { supported: false, enabled: false });
        assert_eq!(decode_wddm_2_7_caps(0b01), KernelHagsCaps { supported: true, enabled: false });
        assert_eq!(decode_wddm_2_7_caps(0b11), KernelHagsCaps { supported: true, enabled: true });

        assert_eq!(
            classify_hags_state(Some(KernelHagsCaps { supported: true, enabled: true }), false),
            LiveHagsState::Active
        );
        assert_eq!(
            classify_hags_state(Some(KernelHagsCaps { supported: true, enabled: false }), true),
            LiveHagsState::NeedsRestart
        );
        assert_eq!(
            classify_hags_state(Some(KernelHagsCaps { supported: true, enabled: false }), false),
            LiveHagsState::Off
        );
        assert_eq!(classify_hags_state(None, true), LiveHagsState::Active);
        assert_eq!(classify_hags_state(None, false), LiveHagsState::Off);
    }

    #[test]
    fn fg_backend_respects_user_choice_on_nvidia_and_locks_ngx_on_amd() {
        assert_eq!(effective_fg_backend(false, "ngx", true, "3x"), "ngx");
        assert_eq!(effective_fg_backend(false, "ngx", true, "2x"), "ngx");
        assert_eq!(effective_fg_backend(false, "ngx", false, "4x"), "ngx");
        assert_eq!(effective_fg_backend(false, "native", true, "4x"), "ngx");
        assert_eq!(effective_fg_backend(false, "streamline", false, "2x"), "streamline");
        assert_eq!(effective_fg_backend(false, "streamline", true, "3x"), "streamline");
        assert_eq!(effective_fg_backend(true, "streamline", true, "3x"), "ngx");
    }

    #[test]
    fn console_telemetry_parses_full_log_anomalies_and_health() {
        let sample = "\x1b[32mINFO\x1b[0m times between presents over 60 frames: shortest 35.0 ms, longest 248.5 ms\n\
            24.2 fps, 41.3 ms/frame\n\
            INFO card memory summary card_mb=4912 budget_mb=5152 level=2 refused=3 card_over=true phys_free_mb=3200 commit_avail_mb=9500\n\
            INFO pipeline made wait_ms=145.2\n\
            INFO Streamline: DLSS Frame Generation switched on=true times=3\n\
            ERROR GPU device removed (0x887A0005)\n\
            INFO clean line error=0 refused=0\n";
        let tel = parse_console_telemetry(sample, false);
        assert!(tel.has_file);
        assert_eq!(tel.health.base_fps, Some(24.2));
        assert_eq!(tel.health.peak_vram_mb, Some(4912));
        assert_eq!(tel.health.vram_budget_mb, Some(5152));
        assert_eq!(tel.health.max_pressure_level, 2);
        assert_eq!(tel.health.total_refusals, 3);
        assert!((tel.health.max_freeze_ms - 248.5).abs() < 0.01);
        assert!((tel.health.longest_pso_ms - 145.2).abs() < 0.01);
        assert_eq!(tel.health.phys_free_mb, Some(3200));
        assert_eq!(tel.health.commit_avail_mb, Some(9500));
        assert_eq!(tel.health.fg_shown.as_deref(), Some("3x (Streamline)"));
        assert_eq!(tel.errors.len(), 1);
        assert_eq!(tel.warnings.len(), 3); // longest >= 200ms, card_over+refused, wait_ms >= 100ms
        assert!(tel.diagnostic_summary.contains("0x887A0005"));
    }

    #[test]
    fn remove_mfg_clears_root_and_legacy_bin_dirs() {
        let tmp = std::env::temp_dir().join(format!(
            "whiskey-mfg-remove-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("mfg")).unwrap();
        fs::create_dir_all(tmp.join("bin").join("mfg")).unwrap();
        fs::write(tmp.join("mfg").join("MFGUnlocker.dll"), b"dll").unwrap();
        fs::write(tmp.join("bin").join("mfg").join("winmm.dll"), b"dll").unwrap();
        assert!(is_mfg_installed(&tmp));

        let res = remove_addon(tmp.to_string_lossy().to_string(), "mfg".into());
        assert!(res.ok, "remove_addon failed: {}", res.message);
        assert!(!is_mfg_installed(&tmp), "MFG should report uninstalled after remove");
        assert!(!tmp.join("mfg").exists());
        assert!(!tmp.join("bin").join("mfg").exists());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn settings_ini_two_way_sync_preserves_f10_and_untested_keys() {
        let tmp = std::env::temp_dir().join(format!(
            "whiskey-settings-sync-test-{}.ini",
            std::process::id()
        ));
        let seed = "[picture]\r\ntaa = 2\r\ndraw_scale = 100%\r\n\r\n[untested]\r\nobject_detail_distance = 0.75\r\n";
        fs::write(&tmp, seed).unwrap();

        let mut cfg = WhiskeyConfig::default();
        cfg.fps_cap = "30".into();
        cfg.upscaler = "dlss".into();
        cfg.upscaler_scale = "0.58".into();
        cfg.scaling_mode = "3/4".into();
        cfg.sharpening = "0.7".into();
        cfg.frame_gen = "2x".into();
        cfg.frame_generator = "ditto".into();
        cfg.motion_blur = "off".into();
        cfg.motion_blur_limit = "24".into();
        cfg.motion_blur_scale = "0.25".into();
        cfg.gamma = "30".into();
        cfg.sync_interval = "2".into();
        cfg.exposure = "+1.0".into();
        cfg.hud_placement = "screen edges".into();
        cfg.hud_scale = "75%".into();
        cfg.crowd_density = "50%".into();
        cfg.traffic_density = "65%".into();

        sync_picture_to_settings_ini_at(&tmp, &cfg).unwrap();
        let written = fs::read_to_string(&tmp).unwrap();
        assert!(written.contains("taa = 2"), "{written}");
        assert!(written.contains("gamma = 30"), "{written}");
        assert!(written.contains("motion_blur_limit = 24"), "{written}");
        assert!(written.contains("motion_blur_scale = 0.25"), "{written}");
        assert!(written.contains("sync_interval = 2"), "{written}");
        assert!(written.contains("scaling_mode = 3/4"), "{written}");
        assert!(written.contains("frame_generator = ditto"), "{written}");
        assert!(written.contains("object_detail_distance = 0.75"), "{written}");
        assert!(!written.contains("draw_scale"), "stale key must be stripped: {written}");
        assert!(written.contains("neural_rendering = off"), "{written}");
        assert!(written.contains("neural_rendering_scale = 100%"), "{written}");
        assert!(written.contains("upscaler_mode = balanced"), "{written}");
        assert!(written.contains("hud_placement = screen edges"), "{written}");
        assert!(written.contains("hud_scale = 75%"), "{written}");
        assert!(written.contains("crowd_density = 50%"), "{written}");
        assert!(written.contains("traffic_density = 65%"), "{written}");
        assert!(written.contains("motion_blur = off"), "{written}");
        assert!(written.contains("exposure = +1.0"), "{written}");

        // Simulate F10 editing settings.ini in-game (including 6x FG) and reading back into Launcher
        let edited = written
            .replace("frame_rate = 30", "frame_rate = 40")
            .replace("frame_generation = 2x", "frame_generation = 6x")
            .replace("exposure = +1.0", "exposure = +0.5")
            .replace("gamma = 30", "gamma = 18")
            .replace("upscaler_mode = balanced", "upscaler_mode = quality")
            .replace("crowd_density = 50%", "crowd_density = 75%");
        let mut reloaded = WhiskeyConfig::default();
        assert!(apply_picture_ini_to_config(&mut reloaded, &edited));
        assert_eq!(reloaded.fps_cap, "40");
        assert_eq!(reloaded.frame_gen, "6x");
        assert_eq!(reloaded.frame_generator, "ditto");
        assert_eq!(reloaded.scaling_mode, "3/4");
        assert_eq!(reloaded.exposure, "+0.5");
        assert_eq!(reloaded.gamma, "18");
        assert_eq!(reloaded.motion_blur_limit, "24");
        assert_eq!(reloaded.motion_blur_scale, "0.25");
        assert_eq!(reloaded.sync_interval, "2");
        assert_eq!(reloaded.upscaler_scale, "0.667");
        assert_eq!(reloaded.hud_placement, "screen edges");
        assert_eq!(reloaded.hud_scale, "75%");
        assert_eq!(reloaded.crowd_density, "75%");
        assert_eq!(reloaded.traffic_density, "65%");
        assert_eq!(reloaded.motion_blur, "off");

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn updater_selects_edition_safely_with_amd64_and_self_heals_same_version() {
        assert_eq!(resolve_target_edition("nvidia"), "nvidia");
        assert_eq!(resolve_target_edition("AMD"), "amd");
        assert_eq!(resolve_target_edition(""), EDITION);

        // Same-version edition self-heal works when GPU vendor != running edition.
        assert!(!should_offer_update("0.7.6", "0.7.6", "nvidia", "nvidia"));
        assert!(should_offer_update("0.7.6", "0.7.6", "amd", "nvidia"));
        assert!(should_offer_update("0.7.6", "0.7.6", "nvidia", "amd"));
        assert!(should_offer_update("0.7.3", "0.7.3.1", "nvidia", "nvidia"));
        assert!(!should_offer_update("0.7.6", "0.7.5", "amd", "nvidia"));

        // Architecture suffix `amd64` must never reject NVIDIA packages or match AMD.
        let assets = vec![
            (
                "Whiskey-v0.7.6-NVIDIA-windows-amd64.zip".into(),
                "https://github.com/thelucyyferr/whiskey/releases/download/v0.7.6/Whiskey-v0.7.6-NVIDIA-windows-amd64.zip".into(),
            ),
            (
                "Whiskey-v0.7.6-AMD-windows-amd64.zip".into(),
                "https://github.com/thelucyyferr/whiskey/releases/download/v0.7.6/Whiskey-v0.7.6-AMD-windows-amd64.zip".into(),
            ),
        ];
        let nv = select_edition_asset(&assets, "nvidia").expect("select nvidia with amd64");
        assert!(nv.0.contains("NVIDIA"));
        assert_eq!(validate_update_url_for_edition(&nv.1, "nvidia"), Ok(true));
        assert!(validate_update_url_for_edition(&nv.1, "amd").is_err());

        let amd = select_edition_asset(&assets, "amd").expect("select amd with amd64");
        assert!(amd.0.contains("AMD"));
        assert_eq!(validate_update_url_for_edition(&amd.1, "amd"), Ok(true));
        assert!(validate_update_url_for_edition(&amd.1, "nvidia").is_err());
    }

    #[test]
    fn sanitize_config_repairs_invalid_values_cleanly() {
        let mut cfg = WhiskeyConfig::default();
        cfg.console = "xbox-360".into();
        cfg.frame_gen = "6x".into();
        cfg.frame_generator = "dittosr".into();
        cfg.gamma = "99".into();
        cfg.f10_style = "broken".into();
        cfg.color_filter = "999%".into();
        cfg.object_lod = "invalid".into();
        cfg.shader_rt_profile = "ultra-broken".into();
        assert!(sanitize_config(&mut cfg));
        assert_eq!(cfg.console, "series-s");
        assert_eq!(cfg.frame_gen, "6x");
        assert_eq!(cfg.frame_generator, "ditto");
        assert_eq!(cfg.gamma, "default");
        assert_eq!(cfg.f10_style, "new");
        assert_eq!(cfg.color_filter, "default");
        assert_eq!(cfg.object_lod, "default");
        assert_eq!(cfg.shader_rt_profile, "stock");
        assert!(!sanitize_config(&mut cfg));
    }

    #[test]
    fn menu_style_ini_sync_preserves_other_keys() {
        let tmp = std::env::temp_dir().join(format!(
            "whiskey-menu-style-test-{}.ini",
            std::process::id()
        ));
        fs::write(&tmp, "see = 20\nconsole = series-s\nstyle = new\n").unwrap();
        sync_menu_style_to_ini_at(&tmp, "classic").unwrap();
        let text = fs::read_to_string(&tmp).unwrap();
        assert!(text.contains("see = 20"), "{text}");
        assert!(text.contains("console = series-s"), "{text}");
        assert!(text.contains("style = classic"), "{text}");
        assert!(!text.contains("style = new"), "{text}");
        let _ = fs::remove_file(&tmp);
    }
}
