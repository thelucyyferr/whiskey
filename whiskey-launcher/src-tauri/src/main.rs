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
    if EDITION == "amd" {
        let _ = fs::create_dir_all(root.join("fsr"));
    } else {
        let _ = fs::create_dir_all(root.join("dlss"));
        let _ = fs::create_dir_all(root.join("streamline"));
        let _ = fs::create_dir_all(root.join("mfg"));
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

fn is_mfg_installed(root: &Path) -> bool {
    for dir in [root.join("mfg"), root.join("bin").join("mfg")] {
        if dir_has_dll(&dir, 2) {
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
    skip_intro: bool,
    trainer: bool,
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
    advisor: bool,
    texture_detail: String,
    motion_blur: String,
    exposure: String,

    // Upscaling & Frame Gen
    fps_cap: String,
    upscaler: String,
    upscaler_scale: String,
    dlss_preset: String,
    sharpening: String,
    frame_gen: String,
    frame_generator: String,
    fg_backend: String,
    reflex: String,
    mfg_unlocker: bool,
    #[serde(default)]
    frame_warp: bool,
    #[serde(default = "default_frame_warp_reach")]
    frame_warp_reach: String,
    #[serde(default = "default_frame_warp_edge_pad")]
    frame_warp_edge_pad: String,
    #[serde(default)]
    amd_rt_min_preset: bool,

    // Controls
    controls_mode: String,
    prompts: String,
    mouse_sens: String,
    invert_y: bool,
    wheel_invert: bool,
    vehicle_auto_center: String,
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
    #[serde(default)]
    submit_ahead: bool,
    #[serde(default = "default_dstorage_cache")]
    dstorage_cache_gb: String,
    #[serde(default = "default_pipeline_workers")]
    pipeline_workers: String,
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
fn default_frame_warp_reach() -> String { "1.9".into() }
fn default_frame_warp_edge_pad() -> String { "auto".into() }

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
            skip_intro: true,
            trainer: true,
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
            panel_opacity: "50".into(),
            panel_color: "black".into(),
            advisor: true,
            texture_detail: "full".into(),
            motion_blur: "default".into(),
            exposure: "default".into(),

            fps_cap: "Uncap".into(),
            upscaler: if is_amd { "fsr".into() } else { "dlss".into() },
            upscaler_scale: "0.58".into(),
            dlss_preset: "K".into(),
            sharpening: "0.3".into(),
            frame_gen: if is_amd { "off".into() } else { "2x".into() },
            frame_generator: if is_amd { "fsr".into() } else { "dlss".into() },
            fg_backend: "ngx".into(),
            reflex: if is_amd { "off".into() } else { "on".into() },
            mfg_unlocker: false,
            frame_warp: false,
            frame_warp_reach: "1.9".into(),
            frame_warp_edge_pad: "auto".into(),
            amd_rt_min_preset: false,

            controls_mode: "auto".into(),
            prompts: "auto".into(),
            mouse_sens: "1".into(),
            invert_y: false,
            wheel_invert: false,
            vehicle_auto_center: "1".into(),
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
            submit_ahead: false,
            dstorage_cache_gb: "Auto".into(),
            pipeline_workers: "Auto".into(),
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
            if changed {
                if let Ok(json) = serde_json::to_string_pretty(&cfg) {
                    let _ = fs::write(&path, json);
                }
            }
            return cfg;
        }
    }
    let cfg = WhiskeyConfig::default();
    ensure_runtime_layout(Path::new(&cfg.runtime_root));
    cfg
}

#[tauri::command]
fn save_config(cfg: WhiskeyConfig) -> ActionResult {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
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
    let hags = v["hags"].as_i64().unwrap_or(0) == 2;
    let gpu_pref = v["gpu_pref"].as_str().unwrap_or("");
    let overlays = v["overlays"].as_str().unwrap_or("").trim().to_string();
    let heap_txt = v["heap_txt"].as_str().unwrap_or("");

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

    let heap_ok = heap_txt.contains("1024") || heap_txt.contains("2048");
    checks.push(SystemCheckItem {
        id: "nv_heap".into(),
        title: "NVIDIA Shader Heap".into(),
        status: if heap_ok { "ok" } else { "warn" }.into(),
        detail: if heap_ok {
            "Expanded shader heap active in driver profile (prevents 0x887A0005 crashes).".into()
        } else {
            "Default 512 MiB driver heap. Raising to 1024 MiB prevents GPU device-lost crashes.".into()
        },
        fix_action: if heap_ok {
            None
        } else {
            Some("set_heap_1024".into())
        },
        fix_label: if heap_ok {
            None
        } else {
            Some("Set 1024 MiB (Admin)".into())
        },
    });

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
        id: "hags".into(),
        title: "Hardware GPU Scheduling".into(),
        status: if hags { "ok" } else { "warn" }.into(),
        detail: if hags {
            "Hardware-accelerated GPU scheduling is ON (required for DLSS Frame Gen).".into()
        } else {
            "Hardware-accelerated GPU scheduling is OFF. Turn it on in Windows Graphics Settings for Frame Gen.".into()
        },
        fix_action: None,
        fix_label: None,
    });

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
    cmd.arg("--");
    if cfg.skip_intro {
        cmd.arg("-skipToIIS");
    }

    // Core paths
    cmd.env("LARP_GAME_DIR", &cfg.game_dir);
    cmd.env("LARP_CACHE_DIR", &cache_dir);
    cmd.env("LARP_DATA_DIR", &data_dir);
    cmd.env("LARP_DLSS_PATH", resolve_runtime_subdir(&root, "dlss"));
    cmd.env("LARP_FSR_PATH", resolve_runtime_subdir(&root, "fsr"));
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

    // Game & Language
    if cfg.language != "default" {
        cmd.env("LARP_LANGUAGE", &cfg.language);
    }
    if cfg.first_person {
        cmd.env("LARP_FIRST_PERSON", "on");
    }

    // Graphics & HUD
    cmd.env("LARP_RESOLUTION", &cfg.resolution);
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
    if cfg.hud_placement != "default" {
        cmd.env("LARP_HUD_PLACEMENT", &cfg.hud_placement);
    }
    if cfg.hud_scale != "default" {
        cmd.env("LARP_HUD_SCALE", &cfg.hud_scale);
    }
    cmd.env("LARP_PERF_OVERLAY", &cfg.perf_overlay);
    cmd.env("LARP_PANEL_CORNER", &cfg.panel_corner);
    cmd.env("LARP_PANEL_SCALE", &cfg.panel_scale);
    cmd.env("LARP_PANEL_OPACITY", &cfg.panel_opacity);
    cmd.env("LARP_PANEL_COLOR", &cfg.panel_color);
    cmd.env("LARP_NO_ADVISOR", if cfg.advisor { "0" } else { "1" });
    if cfg.motion_blur != "default" {
        cmd.env("LARP_MOTION_BLUR", &cfg.motion_blur);
    }
    if cfg.exposure != "default" {
        cmd.env("LARP_EXPOSURE", &cfg.exposure);
    }

    // Upscaling & Frame Gen
    let fps_val = if cfg.fps_cap.eq_ignore_ascii_case("Uncap") {
        "240"
    } else {
        &cfg.fps_cap
    };
    cmd.env("LARP_FRAME_RATE", fps_val);
    cmd.env("LARP_UPSCALER", &cfg.upscaler);
    if cfg.upscaler != "off" {
        cmd.env("LARP_UPSCALER_SCALE", &cfg.upscaler_scale);
    }
    if cfg.upscaler == "dlss" && cfg.dlss_preset != "Default" {
        cmd.env("LARP_DLSS_PRESET", &cfg.dlss_preset);
    }
    cmd.env(
        "LARP_SHARPENING",
        if cfg.sharpening == "off" { "0" } else { &cfg.sharpening },
    );
    cmd.env("LARP_REFLEX", &cfg.reflex);
    cmd.env("LARP_TEXTURE_DETAIL", &cfg.texture_detail);

    // Enforce FG lock when MFG Unlocker is unavailable or on AMD Edition
    let mfg_ready = EDITION != "amd" && cfg.mfg_unlocker && is_mfg_installed(&root);
    let effective_fg = match cfg.frame_gen.as_str() {
        "3x" | "4x" | "5x" if !mfg_ready => {
            if EDITION == "amd" { "2x" } else { "2x" }
        }
        other => other,
    };
    cmd.env("LARP_FRAME_GENERATION", effective_fg);
    if effective_fg != "off" {
        let fg_gen = if EDITION == "amd" && cfg.frame_generator == "dlss" {
            "fsr"
        } else {
            &cfg.frame_generator
        };
        cmd.env("LARP_FRAME_GENERATOR", fg_gen);
        cmd.env("LARP_FG_BACKEND", if EDITION == "amd" { "ngx" } else { &cfg.fg_backend });
        cmd.env("LARP_PRESENT_QUEUE", "1");
    }
    cmd.env("LARP_MFG_UNLOCKER", if mfg_ready { "1" } else { "0" });

    // Reflex 2 Frame Warp (BETA, opt-in, NVIDIA Edition only)
    if EDITION != "amd" && cfg.frame_warp && is_latewarp_installed(&root) {
        cmd.env("LARP_FRAME_WARP", "1");
        if !cfg.frame_warp_reach.trim().is_empty() {
            cmd.env("LARP_FRAME_WARP_MAX_DEG", cfg.frame_warp_reach.trim());
        }
        let ep = cfg.frame_warp_edge_pad.trim();
        if !ep.is_empty() && !ep.eq_ignore_ascii_case("auto") {
            cmd.env("LARP_FRAME_WARP_EDGE_PAD", ep);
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
        cmd.env("LARP_QUAD_PREWARM", "1");
    } else {
        cmd.env("LARP_KEEP_DRAWN_PIPELINES", "0");
    }
    if cfg.anti_freeze_wait {
        cmd.env("LARP_PIPELINE_WAIT_MS", "16");
    }
    if cfg.streamline_vram_guard {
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
    cmd.env("LARP_SEND_AS_PREPARED", "0");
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
    if cfg.whiskey_low_ram_12gb {
        cmd.env("LARP_WHISKEY_LOW_RAM", "1");
        cmd.env("LARP_DRIVER_CACHE_QUIET", "1");
        cmd.env("LARP_DSTORAGE_STAGING_MB", "64");
        cmd.env("LARP_DSTORAGE_WORKERS", "4");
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
    if cfg.hide_pad_cursor {
        cmd.env("LARP_MAP_MOUSE", "0");
    }
    if cfg.dualsense {
        cmd.env("LARP_DS_TRIGGERS", "1");
        cmd.env("LARP_DS_HAPTICS", "1");
        cmd.env("LARP_DS_TRIGGER_STRENGTH", &cfg.ds_trigger_strength);
        cmd.env("LARP_DS_LIGHTBAR", &cfg.ds_lightbar);
        cmd.env("LARP_HAPTICS_GAIN_DB", &cfg.haptics_gain);
    } else {
        cmd.env("LARP_DUALSENSE", "0");
        cmd.env("LARP_DS_TRIGGERS", "0");
        cmd.env("LARP_DS_HAPTICS", "0");
    }

    // Advanced
    if cfg.no_tearing {
        cmd.env("LARP_NO_TEARING", "1");
    }
    if cfg.trainer {
        cmd.env("LARP_TRAINER", "1");
    }
    if let Ok(af) = cfg.force_af.parse::<u32>() {
        if af > 0 {
            cmd.env("LARP_FORCE_AF", af.to_string());
        }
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
        .env("LARP_FSR_PATH", resolve_runtime_subdir(&root, "fsr"))
        .env("LARP_RESOLUTION", &cfg.resolution)
        .env("LARP_UPSCALER", &cfg.upscaler)
        .env("LARP_TEXTURE_DETAIL", &cfg.texture_detail)
        .env("LARP_UI_HALF", if cfg.ui_half_res { "1" } else { "0" })
        .env("LARP_HOST_FLOAT", "1")
        .env("LARP_SHED_DXIL", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let sr_dir = resolve_shader_replace(&root);
    if sr_dir.exists() {
        cmd.env("LARP_SHADER_REPLACE", &sr_dir);
    }
    if cfg.whiskey_low_ram_12gb {
        cmd.env("LARP_WHISKEY_LOW_RAM", "1");
        cmd.env("LARP_DRIVER_CACHE_QUIET", "1");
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
        "try {{ Expand-Archive -LiteralPath '{z}' -DestinationPath '{t}' -Force; 'OK' }} catch {{ $_.Exception.Message }}"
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
try {{
  $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/{repo}/releases/latest' -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  $asset = $rel.assets | Where-Object {{ $_.name -match 'Runner-Bundle.*\.zip$' }} | Select-Object -First 1
  if (-not $asset) {{ $asset = $rel.assets | Where-Object {{ $_.name -match '\.zip$' }} | Select-Object -First 1 }}
  if (-not $asset) {{ $asset = $rel.assets | Where-Object {{ $_.name -match '\.dll$' }} | Select-Object -First 1 }}
  if (-not $asset) {{ throw 'No downloadable .zip/.dll asset found in latest release.' }}
  $tmp = Join-Path $env:TEMP ("whiskey-" + $asset.name)
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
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

    let tag = v["tag"].as_str().unwrap_or("latest");
    let file = PathBuf::from(v["file"].as_str().unwrap_or(""));
    let _ = dest_esc;
    let res = install_addon_local(runtime_root.clone(), addon_id.clone(), file.to_string_lossy().to_string());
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
        write_addon_meta(&dest, tag, repo);
        ActionResult {
            ok: true,
            message: format!("Installed/Updated {tag} cleanly from GitHub ({repo})"),
        }
    } else {
        res
    }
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

    SavesOverview {
        profile_dir: profile_dir.to_string_lossy().to_string(),
        slots,
        backups_count,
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

// ---------------- Console & Logs ----------------

#[tauri::command]
async fn read_latest_log(runtime_root: String) -> String {
    tauri::async_runtime::spawn_blocking(move || {
        use std::io::{Read, Seek, SeekFrom};
        let log_path = PathBuf::from(&runtime_root).join("logs").join("play.log");
        let Ok(mut file) = fs::File::open(&log_path) else {
            return "No logs\\play.log yet. Launch the game once to record telemetry.".into();
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        const MAX_TAIL: u64 = 262144;
        if len > MAX_TAIL {
            let _ = file.seek(SeekFrom::Start(len - MAX_TAIL));
        }
        let mut buf = Vec::new();
        if file.read_to_end(&mut buf).is_err() {
            return String::new();
        }
        let s = String::from_utf8_lossy(&buf);
        let lines: Vec<&str> = s.lines().collect();
        let start = lines.len().saturating_sub(1500);
        lines[start..].join("\n")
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

#[tauri::command]
async fn check_app_update() -> UpdateCheckResult {
    let edition_rx = if EDITION == "amd" {
        "Whiskey.*AMD.*\\.zip$"
    } else {
        "Whiskey.*NVIDIA.*\\.zip$"
    };
    let ps = format!(
        r#"
try {{
  $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/{GITHUB_REPO}/releases/latest' -Headers @{{ 'User-Agent' = 'Whiskey-Launcher' }}
  $asset = $rel.assets | Where-Object {{ $_.name -match '{edition_rx}' }} | Select-Object -First 1
  if (-not $asset) {{
    $asset = $rel.assets | Where-Object {{ $_.name -match 'Whiskey.*\.zip$|Whiskey\.exe$' }} | Select-Object -First 1
  }}
  [PSCustomObject]@{{
    ok = $true
    tag = $rel.tag_name
    notes = $rel.body
    html_url = $rel.html_url
    download_url = if ($asset) {{ $asset.browser_download_url }} else {{ '' }}
  }} | ConvertTo-Json -Compress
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
    let parse_ver = |s: &str| -> (u32, u32, u32) {
        let mut parts = s.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    let has_update = !latest_clean.is_empty() && parse_ver(&latest_clean) > parse_ver(CURRENT_VERSION);

    UpdateCheckResult {
        ok: true,
        has_update,
        current_version: CURRENT_VERSION.into(),
        latest_version: latest_clean,
        release_notes: v["notes"].as_str().unwrap_or("").to_string(),
        download_url: v["download_url"].as_str().unwrap_or("").to_string(),
        release_url: v["html_url"]
            .as_str()
            .unwrap_or(&format!("https://github.com/{GITHUB_REPO}/releases"))
            .to_string(),
        error: None,
    }
}

#[tauri::command]
fn apply_app_update(download_url: String, app: AppHandle) -> ActionResult {
    if download_url.trim().is_empty() {
        return ActionResult {
            ok: false,
            message: "No downloadable binary found in the latest release.".into(),
        };
    }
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
  if ('{url_esc}' -match '\.zip$') {{
    Expand-Archive -LiteralPath $tmpZip -DestinationPath $tmpDir -Force
    $newExe = Get-ChildItem -Path $tmpDir -Recurse -Filter 'Whiskey.exe' | Select-Object -First 1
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
    $newSr = Get-ChildItem -Path $tmpDir -Recurse -Directory -Filter 'shader-replace' | Select-Object -First 1
    if ($newSr -and '{exe_dir}') {{
      $dstSr = Join-Path '{exe_dir}' 'shader-replace'
      New-Item -ItemType Directory -Force -Path $dstSr | Out-Null
      Copy-Item -Path (Join-Path $newSr.FullName '*') -Destination $dstSr -Recurse -Force -ErrorAction SilentlyContinue
      $legacySr = Join-Path (Join-Path '{exe_dir}' 'bin') 'shader-replace'
      if (Test-Path $legacySr) {{
        Copy-Item -Path (Join-Path $newSr.FullName '*') -Destination $legacySr -Recurse -Force -ErrorAction SilentlyContinue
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
                let val = v.split([';', '#']).next().unwrap_or("").trim();
                if !k.trim().is_empty() && !val.is_empty() {
                    map.insert(k.trim().to_string(), val.to_string());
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
                let mut missing: Vec<(&String, &String)> = values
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
            if let Some((k, _)) = trimmed.split_once('=') {
                let key = k.trim();
                if let Some(new_val) = values.get(key) {
                    out_lines.push(format!("{key} = {new_val}"));
                    seen.insert(key.to_string());
                    continue;
                }
            }
        }
        out_lines.push(raw_line.to_string());
    }

    if in_untested {
        let mut missing: Vec<(&String, &String)> = values
            .iter()
            .filter(|(k, v)| !seen.contains(*k) && v.as_str() != "default")
            .collect();
        missing.sort_by(|a, b| a.0.cmp(b.0));
        for (k, v) in missing {
            out_lines.push(format!("{k} = {v}"));
        }
    } else if !had_untested {
        let mut to_add: Vec<(&String, &String)> = values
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

fn main() {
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
            clean_old_cache,
            clear_shader_cache,
            install_latewarp_runtime,
            read_latest_log,
            save_logs_as,
            check_app_update,
            apply_app_update,
            load_untested_ini,
            save_untested_ini
        ])
        .run(tauri::generate_context!())
        .expect("error while running Whiskey");
}
