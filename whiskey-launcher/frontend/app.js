const invoke = window.__TAURI__?.core?.invoke;

const INFO_DOCS = {
  console: {
    title: "Console Profile",
    body: "Chooses whether the game runs with Xbox Series S (lighter assets & VRAM) or Xbox Series X targets.",
    rec: "Recommended: Series S for 6–8 GB VRAM GPUs.",
  },
  resolution: {
    title: "Output Resolution",
    body: "The window and swapchain resolution the game presents at. Lowering this reduces VRAM and GPU load.",
    rec: "Recommended: 1920×1080 with DLSS.",
  },
  display_mode: {
    title: "Display Mode",
    body: "Borderless fills your monitor without exclusive fullscreen flickers; Windowed runs in a movable frame.",
    rec: "Recommended: Borderless.",
  },
  stretch: {
    title: "Stretch to Fill",
    body: "Stretches a lower resolution output (like 720p/900p) to cover the full screen.",
    rec: "Recommended: Off unless playing below native resolution.",
  },
  hdr: {
    title: "HDR10 Output",
    body: "Enables 10-bit HDR presentation when Windows HDR is active on your display.",
    rec: "Recommended: Off on SDR laptop screens.",
  },
  hdr_paper_white: {
    title: "HDR Paper White",
    body: "Controls the brightness of HUD and SDR UI elements in nits while HDR10 is active.",
    rec: "Recommended: 150 nits.",
  },
  texture_detail: {
    title: "Texture Detail",
    body: "Streams textures 1 or 2 mip levels coarser to save VRAM when approaching your GPU's memory limit.",
    rec: "Recommended: Full with 6 GB Optimization, or 1 level down if VRAM spills.",
  },
  crowd_density: {
    title: "Crowd Density (NPCs)",
    body: "Scales ambient pedestrian and scenario NPC spawn counts live (0% to 150%) without affecting scripted story characters. Lowering reduces CPU AI, draw calls, BVH RT load, and VRAM usage.",
    rec: "Recommended: 100% (Default), or 50%–75% to boost CPU & 6 GB VRAM FPS in busy city areas.",
  },
  traffic_density: {
    title: "Traffic Density (Vehicles)",
    body: "Scales road and parked vehicle spawn counts live (0% to 150%). Lowering reduces CPU physics, draw calls, BVH RT rebuilds, and streaming pressure while driving.",
    rec: "Recommended: 100% (Default), or 50%–75% for smoother high-speed driving on 6 GB VRAM / mid-range CPUs.",
  },
  motion_blur: {
    title: "Motion Blur",
    body: "Toggles the game's built-in camera motion blur pass.",
    rec: "Recommended: Off for sharper movement.",
  },
  motion_blur_limit: {
    title: "Motion Blur Limit",
    body: "Caps the maximum pixel length of camera motion blur streaks (title default is 16).",
    rec: "Recommended: Default (16) or 8 for tighter blur.",
  },
  motion_blur_scale: {
    title: "Motion Blur Scale",
    body: "Multiplier on the strength of the title's motion blur pass (title default is 1.0×).",
    rec: "Recommended: Default (1.0×) or 0.5× for lighter motion blur.",
  },
  exposure: {
    title: "Exposure (EV)",
    body: "Adjusts overall brightness offset in EV stops for the final image.",
    rec: "Recommended: Default (0.0 EV).",
  },
  gamma: {
    title: "Gamma",
    body: "Controls the title's output gamma curve (title default is 15 = γ 2.4; lower is brighter, higher is darker).",
    rec: "Recommended: Default (15).",
  },
  sync_interval: {
    title: "Sync Interval (VSync)",
    body: "Sets display refresh ticks per frame (1–4) when the frame-rate cap is uncapped.",
    rec: "Recommended: Default.",
  },
  color_filter: {
    title: "Colour Filter (Yellow-Cast Reduction)",
    body: "Live scene-only yellow-cast reduction applied before Frame Generation and UI overlays (SDR & HDR10). At 0% it allocates zero VRAM and adds zero GPU cost.",
    rec: "Recommended: Default (0%) for original look, or 50%–75% for a cleaner neutral tone.",
  },
  hud_placement: {
    title: "HUD Placement",
    body: "Controls radar and HUD horizontal anchor, especially useful on ultrawide monitors.",
    rec: "Recommended: Default.",
  },
  hud_scale: {
    title: "HUD Scale",
    body: "Scales the size of the radar and HUD elements.",
    rec: "Recommended: Default (100%).",
  },
  perf_overlay: {
    title: "Performance Panel (F9)",
    body: "Shows live FPS, frame-time graph, VRAM breakdown, and pipeline count in-game. Toggle anytime with F9.",
    rec: "Recommended: Off or Compact.",
  },
  panel_corner: {
    title: "Panel Corner",
    body: "Screen corner where the F9 performance panel is anchored.",
    rec: "Recommended: Top Left.",
  },
  panel_scale: {
    title: "Panel Size",
    body: "Scales the text and graph size of the F9 performance panel.",
    rec: "Recommended: 100%.",
  },
  panel_opacity: {
    title: "Panel Opacity",
    body: "Glass background opacity of the Cask Reserve F9 overlay, F10 menu, and pipeline banner.",
    rec: "Recommended: 75% (or 50% for lighter glass).",
  },
  panel_color: {
    title: "Panel Theme",
    body: "Color palette & accent tint for the Cask Reserve F9 overlay, F10 menu, and pipeline banner.",
    rec: "Recommended: Whiskey Amber or Whiskey Brown.",
  },
  f10_style: {
    title: "F10 Menu Style",
    body: "Switches between Nothing Dot Pro (centered floating modal) and the classic side panel layout for the in-game F10 menu.",
    rec: "Recommended: Nothing Dot Pro.",
  },
  panel_small_detail: {
    title: "Compact Panel Detail (F9)",
    body: "Shows extra telemetry details inside the compact F9 overlay strip (LARP_PANEL_SMALL_DETAIL).",
    rec: "Recommended: On.",
  },
  advisor: {
    title: "In-Game Advisor Hints",
    body: "Shows helpful runtime warnings if VRAM or pagefile hits critical thresholds.",
    rec: "Recommended: On.",
  },
  fps_cap: {
    title: "Frame Rate Cap",
    body: "Target frame rate cap for the game clock. Uncap lets Frame Gen run freely.",
    rec: "Recommended: Uncap (or 40/60 for consistent frame pacing).",
  },
  upscaler: {
    title: "Upscaler",
    body: "Renders internally at a lower resolution and reconstructs sharp output via NVIDIA DLSS, AMD FSR 3.1, or DittoSR.",
    rec: "Recommended: DLSS on RTX GPUs.",
  },
  upscaler_scale: {
    title: "Upscaler Scale",
    body: "Internal render percentage before upscaling. Lower scale gives higher FPS and lower VRAM usage.",
    rec: "Recommended: 53.3% (Balanced-Low) or 58% on RTX 4050.",
  },
  scaling_mode: {
    title: "Title Render Scale (Upscaler Off)",
    body: "Controls the title's own native render resolution ratio (1/2 to 1/1) when DLSS / FSR / DittoSR upscaling is turned Off.",
    rec: "Recommended: Default (only applies when Upscaler is Off).",
  },
  dlss_preset: {
    title: "DLSS Model Preset",
    body: "Selects the NVIDIA NGX DLSS neural model. Presets J/K (DLSS 4) and L/M (DLSS 4.5) use Transformer models for sharpest detail and motion stability. Presets A–F use lighter CNN models (Preset E is the fastest CNN for lowest GPU ms on 6 GB cards).",
    rec: "Recommended: Preset K (balanced), M (Performance), or E (lowest GPU ms).",
  },
  sharpening: {
    title: "Sharpening",
    body: "Post-upscale sharpening strength (NVIDIA Image Scaling under DLSS, RCAS under FSR).",
    rec: "Recommended: 0.3–0.5.",
  },
  frame_gen: {
    title: "Frame Generation",
    body: "Generates intermediate frames (2×, 3×, 4×, 5×, 6×) for smoother motion. 3×–6× on RTX 40 require MFG Unlocker.",
    rec: "Recommended: 2× or 3× (4×–6× if your base FPS is steady).",
  },
  frame_generator: {
    title: "Frame Generator",
    body: "Selects which frame generation engine runs: NVIDIA DLSS FG, AMD FSR FG, built-in MVFG (any GPU, up to 6×), or DittoSR FG.",
    rec: "Recommended: NVIDIA DLSS FG on RTX 40.",
  },
  fg_backend: {
    title: "Frame Gen Backend",
    body: "Native NGX hooks directly into NVIDIA NGX; Streamline uses sl.interposer.dll with inline ONLY_VALID_NOW anti-ghosting and Reflex 2 Frame Warp support.",
    rec: "Recommended: Streamline (for clean anti-ghosting & Reflex 2) or Native NGX (lowest VRAM).",
  },
  fg_camera: {
    title: "FG Camera Mode (Streamline)",
    body: "Chooses whether Streamline DLSS Frame Generation receives the title's real camera matrices (Default) or projection-only identity clip transforms.",
    rec: "Recommended: Auto / Real Camera (switch to Projection Only if you want to test alternative camera reprojection).",
  },
  reflex: {
    title: "NVIDIA Reflex",
    body: "Reduces input latency by pacing the CPU render queue. Boost keeps GPU clocks elevated.",
    rec: "Recommended: On.",
  },
  mfg_unlocker: {
    title: "MFG Unlocker (3×–6×)",
    body: "Enables the MFG Unlocker add-on to unlock 3×/4×/5×/6× Multi-Frame Generation on RTX 40 cards. Multipliers above 2× stay locked until MFG Unlocker is installed and enabled.",
    rec: "Recommended: Off unless you installed MFG Unlocker in Add-ons.",
  },
  frame_warp: {
    title: "Reflex 2 Frame Warp (BETA)",
    body: "Experimental NVIDIA RTX feature. Warps the 3D view right before scanout using your latest mouse/stick aim to reduce Frame Gen latency. Requires nvngx_latewarp.dll and an upscaler.",
    rec: "Recommended: Off by default (experimental BETA).",
  },
  frame_warp_reach: {
    title: "Frame Warp Reach (BETA)",
    body: "Maximum degrees (1.0°–4.0°) Frame Warp may shift a frame. Above 1.9° increases mirrored edge smear.",
    rec: "Recommended: 1.9°.",
  },
  frame_warp_edge_pad: {
    title: "Frame Warp Margin (BETA)",
    body: "Mirrored border padding (px) around the warped image. Auto picks 0 px on <=6 GB VRAM (~0.12 ms GPU, saves 25-45 MB VRAM), 48 px on 8 GB, and 96 px on 12 GB+.",
    rec: "Recommended: Auto (VRAM-Aware).",
  },
  object_lod: {
    title: "Object LOD Distance",
    body: "Controls how far away detailed 3D meshes and props stay sharp (official object_detail_distance). Lowering to 75%-85% cuts draw calls & CPU preparing time in dense city streets; raising to 125%-150% extends sharpness on 12-24 GB GPUs.",
    rec: "Recommended: 100% (Stock) or 75%-85% on 6 GB VRAM.",
  },
  neural_rendering: {
    title: "DLSS 5 Neural Rendering (BETA)",
    body: "Experimental NVIDIA DLSS 5 Neural Rendering (Feature 18) pass applied to the finished frame. Strictly opt-in with automatic VRAM headroom, driver (610.88+), and Authenticode/SHA-256 signature verification. Automatically pauses if VRAM runs tight.",
    rec: "Recommended: Off on 6-8 GB GPUs; experimental opt-in on 12 GB+ RTX GPUs with verified nvngx_dlssnr.dll.",
  },
  neural_rendering_scale: {
    title: "Neural Rendering Scale",
    body: "Internal model resolution for DLSS 5 Neural Rendering relative to output size. Lowering to 75% or 50% reduces GPU frame time and VRAM footprint.",
    rec: "Recommended: 100% on 16 GB+ GPUs, 75% on 12 GB GPUs.",
  },
  amd_rt_min_preset: {
    title: "AMD RT Minimum Preset (Anti-Hang)",
    body: "Applies a safe minimum Ray Tracing profile on AMD Radeon GPUs to prevent driver TDR timeouts/hangs and boost dense-city FPS.",
    rec: "Recommended: On for AMD Radeon GPUs.",
  },
  controls_mode: {
    title: "Input Mode",
    body: "Choose between automatic switching, Mouse & Keyboard focus, or Gamepad-only input.",
    rec: "Recommended: Auto.",
  },
  prompts: {
    title: "Button Prompts",
    body: "Overrides which controller/keyboard button icons appear in the game UI.",
    rec: "Recommended: Xbox (for Xbox / GameSir pads).",
  },
  mouse_sens: {
    title: "Mouse Sensitivity",
    body: "Multiplier for direct 1:1 mouse camera rotation.",
    rec: "Recommended: 1.0×.",
  },
  vehicle_auto_center: {
    title: "Vehicle Camera Auto-Center",
    body: "Automatically centers the camera behind your car while driving (also toggleable with F8).",
    rec: "Recommended: On or Auto.",
  },
  keyboard_driving: {
    title: "Keyboard Driving",
    body: "Overrides LARP_KEYBOARD_DRIVING for smooth WASD steering curves when driving on keyboard. Default respects controls.ini & F10.",
    rec: "Recommended: Default (or On if driving on keyboard).",
  },
  invert_y: {
    title: "Invert Mouse Y-Axis",
    body: "Reverses vertical mouse look direction.",
    rec: "Recommended: Off.",
  },
  wheel_invert: {
    title: "Invert Scroll Wheel",
    body: "Reverses mouse wheel direction for weapon/radio cycling.",
    rec: "Recommended: Off.",
  },
  hide_pad_cursor: {
    title: "Hide Mouse Cursor on Gamepad",
    body: "Automatically hides the Windows mouse cursor while playing with a controller.",
    rec: "Recommended: On.",
  },
  dualsense: {
    title: "DualSense Adaptive Triggers & Haptics",
    body: "Enables PlayStation 5 DualSense trigger resistance and audio haptics.",
    rec: "Recommended: Off for Xbox / GameSir controllers.",
  },
  ds_trigger_strength: {
    title: "Trigger Resistance",
    body: "Strength of DualSense L2/R2 adaptive trigger feedback.",
    rec: "Recommended: Medium.",
  },
  ds_lightbar: {
    title: "DualSense Lightbar",
    body: "Sets the PS5 controller LED color or lets it react dynamically.",
    rec: "Recommended: Dynamic.",
  },
  haptics_gain: {
    title: "Haptics Audio Gain",
    body: "Boosts DualSense haptic vibration strength in decibels.",
    rec: "Recommended: +8 dB.",
  },
  game_dir: {
    title: "Game Folder",
    body: "Folder containing game_scarlett_master.exe.",
    rec: "Keep on your fastest internal NVMe SSD.",
  },
  first_person: {
    title: "First-Person Camera (F7 / X+Down)",
    body: "Enables experimental first-person view on foot and while driving (toggle in-game with F7 on keyboard or X/Square + D-Pad Down on controller).",
    rec: "Recommended: Off by default.",
  },
  first_person_fov: {
    title: "First-Person FOV (Experimental)",
    body: "Sets horizontal 16:9 field of view (60°–120°) while in first-person view while preserving aim/zoom ratio. Build 1.0.2.1 only.",
    rec: "Recommended: Default (or 90°–100° when playing in First-Person).",
  },
  skip_intro: {
    title: "Skip Intro Logos",
    body: "Passes -skipToIIS so the game boots straight into the main menu.",
    rec: "Recommended: On.",
  },
  trainer: {
    title: "Built-In Trainer & Hidden Menus",
    body: "Maps the in-game trainer page inside the F10 menu.",
    rec: "Recommended: On.",
  },
  weather_fix: {
    title: "Dynamic Weather Fix (Experimental)",
    body: "Installs 10 atomic hooks to repair dynamic weather progression, seasonal cycles, and post-mission/save stuck weather locks so weather transitions naturally.",
    rec: "Recommended: Opt-in (On if you want live dynamic weather cycles).",
  },
  rain_fix: {
    title: "Free-Roam Rain Fix",
    body: "Remaps dry seasonal wet presets to working rainy weather (drizzle, rain, showers, storms) and syncs falling-rain intensity while preserving scripted mission/cutscene weather. Can also be toggled live in F10.",
    rec: "Recommended: Pair with Dynamic Weather Fix (0% FPS overhead).",
  },
  language: {
    title: "Overlay Language",
    body: "Display language for the in-game F10 menu and performance overlay.",
    rec: "Recommended: Windows Language (Auto).",
  },
  check_updates_at_start: {
    title: "Check Updates at Startup",
    body: "Automatically checks GitHub Releases when Whiskey opens.",
    rec: "Recommended: Off (manual check anytime in sidebar).",
  },
  runtime_root: {
    title: "Whiskey Runtime Folder",
    body: "Folder containing bin\\larp.exe, shader replacements, DLSS/FSR DLLs, and logs.",
    rec: "Default: Folder containing Whiskey.exe.",
  },
  cache_dir: {
    title: "Shader Cache Folder",
    body: "Where compiled D3D12 shader pipelines are stored. Point this to an existing cache folder to reuse compiled shaders without waiting again!",
    rec: "Keep on an internal SSD. Leave blank for <Whiskey>\\cache.",
  },
  data_dir: {
    title: "Data & Saves Folder",
    body: "Where GTA VI save slots (7952987A\\saves) and settings.ini live.",
    rec: "Leave blank for <Whiskey>\\data.",
  },
  streamline_dir: {
    title: "Streamline Folder",
    body: "Optional custom folder containing NVIDIA sl.interposer.dll for Streamline Frame Gen.",
    rec: "Leave blank for bin\\streamline.",
  },
  controls_ini: {
    title: "Custom Controls File",
    body: "Optional custom controls.ini file for mouse & keyboard keybindings.",
    rec: "Leave blank for default keybinds.",
  },
  keep_drawn_pipelines: {
    title: "Keep Drawn Pipelines & Quad Prewarm",
    body: "Keeps previously rendered graphics pipelines warm in memory and pre-warms quad mask variants to prevent micro-stutters on camera turns and interior entries.",
    rec: "Recommended: Off for <=12 GB RAM, On for 16-32 GB RAM.",
  },
  dstorage_cache_gb: {
    title: "DirectStorage NVMe Cache",
    body: "Controls how much NVMe SSD space stores decompressed city & interior assets. Larger caches speed up area streaming with zero visual loss.",
    rec: "Recommended: 4 GB (or 6 GB if SSD has plenty of space).",
  },
  pipeline_workers: {
    title: "Pipeline Compile Workers",
    body: "Number of CPU threads loading & compiling cached D3D12 pipelines at startup. Raising from 2 to 4 doubles startup speed on 12 GB RAM systems with a 16-24 GB SSD pagefile.",
    rec: "Recommended: 4 Workers.",
  },
  anti_freeze_wait: {
    title: "Anti-Freeze Shader Wait (LARP_PIPELINE_WAIT_MS=16)",
    body: "Limits per-frame wait for newly encountered graphics shaders to 16 ms so high-speed driving and races never freeze for seconds while shaders compile in the background.",
    rec: "Recommended: On.",
  },
  streamline_vram_guard: {
    title: "6 GB VRAM Anti-Spill Guard (LARP_STREAMLINE_VRAM_GUARD)",
    body: "Automatically reserves 384 MB of WDDM VRAM headroom on < 7 GB GPUs whenever Frame Generation is active (Native NGX, Streamline, or FSR) — or 256 MB without FG — keeping local VRAM safely below the WDDM Shared-RAM eviction cliff. Inactive on 8 GB+ GPUs.",
    rec: "Recommended: On for all 6 GB class GPUs.",
  },
  async_heap_reap: {
    title: "Background GPU Heap Teardown (WHISKEY_ASYNC_HEAP_REAP)",
    body: "Moves idle D3D12 heap release off the render sweep thread onto a low-priority background reaper thread, automatically bypassing under memory pressure so VRAM is freed immediately when tight.",
    rec: "Optional: Try On if you feel micro-hitches during long drives.",
  },
  dstorage_burst: {
    title: "DirectStorage Burst Unpack (WHISKEY_DSTORAGE_BURST)",
    body: "Spawns 2 additional low-priority DirectStorage worker threads alongside Whiskey's 2× faster SIMD BCPack decoder to accelerate texture & world streaming when entering dense districts.",
    rec: "Optional: Great on 8+ thread CPUs with NVMe SSDs.",
  },
  vrs_enabled: {
    title: "Variable-Rate Shading (VRS)",
    body: "Zero visual loss — enables hardware Variable-Rate Shading (vrs_enabled = on) on RTX 20/30/40/50 & RDNA2+ to lower pixel-shader ms.",
    rec: "Recommended ON for 6 GB / mid-range GPUs.",
  },
  unlock_ultimate_edition: {
    title: "Ultimate Edition Upgrade (LARP_OWNED: 9PN4LLBR8RCH)",
    body: "Passes Store ID 9PN4LLBR8RCH via LARP_OWNED so the offline store layer grants the Ultimate Edition Upgrade durable entitlement. Verification logs appear directly in Console.",
    rec: "Optional: Enable in Add-ons whenever you want Ultimate Edition bonus content.",
  },
  unlock_vice_pack: {
    title: "Vintage Vice City Pack (LARP_OWNED: 9PLVSSH8849X)",
    body: "Passes Store ID 9PLVSSH8849X via LARP_OWNED so the offline store layer grants the Vintage Vice City Pack bonus content entitlement. Verification logs appear directly in Console.",
    rec: "Optional: Enable in Add-ons whenever you want Vintage Vice City Pack items.",
  },
  optimize_6gb_vram: {
    title: "6 GB VRAM Optimization",
    body: "Activates Tier-A ray tracing & roughness trims to prevent VRAM overflow on 6 GB GPUs.",
    rec: "Recommended: On for RTX 4050 (6 GB).",
  },
  ui_half_res: {
    title: "UI Half-Res Targets",
    body: "Allocates 1080p host UI targets instead of 4K console targets (~420 MB VRAM saved). Disable if Pause Menu UI glitches.",
    rec: "Recommended: On (turn Off if Pause Menu has artifacts).",
  },
  shader_rt_profile: {
    title: "Shader & RT Profile",
    body: "Stock uses vanilla RT; Balanced enables safe Tier-A trims without LOD/GI compromises; Extreme aggressively cuts RT & GI cadence for maximum FPS (may cause GI, LOD, foliage, or specular shimmer).",
    rec: "Recommended: Balanced for 6 GB VRAM.",
  },
  vol_raymarch_low: {
    title: "Lower Volumetric Raymarch",
    body: "Reduces volumetric fog/cloud raymarch cost with minimal visual difference.",
    rec: "Recommended: On.",
  },
  alpha_trans_low: {
    title: "Lower Alpha Transmission",
    body: "Lightens foliage/cloth light transmission passes for smoother outdoor FPS.",
    rec: "Recommended: On.",
  },
  rt_fast_trace: {
    title: "RT Fast-Trace TLAS",
    body: "Optimizes ray-tracing acceleration structure traversal for faster RT frames.",
    rec: "Recommended: On.",
  },
  whiskey_low_ram_12gb: {
    title: "Whiskey ≤12 GB RAM Mode",
    body: "Caps pipeline compile workers, quietly trims NVIDIA DXCache, and caps dstorage staging to 48 MB to protect 12 GB RAM systems.",
    rec: "Recommended: On for ≤12 GB RAM.",
  },
  inflate_cache_mb: {
    title: "UI Asset Cache (Phone / Pause Fix)",
    body: "Keeps decoded zlib UI assets in RAM so opening the Phone and Pause Menu doesn't stall reading from SSD.",
    rec: "Recommended: 64 MB on 12 GB RAM.",
  },
  kept_mips_mb: {
    title: "Kept Mips VRAM Cap",
    body: "Limits how much VRAM is used by kept texture mips so the GPU stays under budget.",
    rec: "Recommended: 128 MB on 6 GB VRAM.",
  },
  xma_audio_buffer_ms: {
    title: "XMA Audio Buffer",
    body: "Controls XMA audio decode-ahead ring buffer latency. 60 ms runs on P-cores with Windows Pro Audio (MMCSS); raise to 100 ms only on older 4-6 core CPUs if NPC/radio audio crackles.",
    rec: "Recommended: 60 ms.",
  },
  stream_budget: {
    title: "Stream Pool Budget",
    body: "Sets the soft category streaming target in MB while preserving the native total pool so animations and required assets never fail to load.",
    rec: "Recommended: Auto (Smart Category Scaling).",
  },
  card_budget: {
    title: "Card VRAM Budget",
    body: "Overrides the GPU VRAM budget (--card-budget) used for texture mip trimming and eviction pressure.",
    rec: "Recommended: Auto (uses your GPU's real DXGI budget).",
  },
  nvapi_cvv: {
    title: "NVAPI CPU-Visible VRAM (CVV)",
    body: "Opt-in NVIDIA NVAPI CPU-Visible VRAM fallback for Resizable BAR / expanded BAR1 (>256 MiB) when D3D12 GPU_UPLOAD is unavailable (e.g. RTX 20 Turing or pre-24H2 Windows). Takes effect on next launch.",
    rec: "Recommended: Off by default (leave off on Windows 11 24H2+ RTX 40/50).",
  },
  force_af: {
    title: "Force Anisotropic Filtering",
    body: "Forces sharp angled road and ground textures across all samplers.",
    rec: "Recommended: 16× (virtually zero FPS cost).",
  },
  game_locale: {
    title: "Game Subtitle & UI Language",
    body: "Overrides GetUserDefaultLocaleName & GetUserDefaultGeoName (LARP_GAME_LOCALE) for all 13 built-in languages. Selecting Bahasa Indonesia automatically downloads, verifies, and applies R709 (Sub by Arie Azhari) in the background; switching to any other language automatically restores original files.",
    rec: "Recommended: Auto, any of the 13 built-in languages, or Bahasa Indonesia (100% automatic).",
  },
  no_tearing: {
    title: "Disable DXGI Tearing",
    body: "Disables allow-tearing presentation if you experience brightness pulsing or stutter while focused.",
    rec: "Recommended: Off (enable only if screen pulses).",
  },
  after_launch: {
    title: "After Launch Behavior",
    body: "Choose whether Whiskey minimizes to taskbar, stays open, or closes when the game starts.",
    rec: "Recommended: Minimize.",
  },
  extra_switches: {
    title: "Extra Environment Switches",
    body: "Pass any extra KEY=VALUE runtime environment variables (automatically prefixed with LARP_ if omitted).",
    rec: "Leave blank unless testing custom flags.",
  },
  pf_drive: {
    title: "Pagefile Drive",
    body: "Internal fixed SSD/drive where Windows stores pagefile.sys. External USB drives are hidden because Windows does not support stable paging over USB.",
    rec: "Recommended: Your fastest internal NVMe SSD with at least 26+ GB free.",
  },
  pf_size: {
    title: "Pagefile Size",
    body: "Amount of virtual memory reserved on your SSD to extend 12 GB RAM and prevent 0x8007000E out-of-memory crashes.",
    rec: "Recommended: 24 GB for 12 GB RAM PCs.",
  },
};

let cfg = {};
let lastSysInfo = null;
let rawLogLines = [];
let logFilter = "all";
let prepPollTimer = null;
let pendingUpdateUrl = "";
let toastTimer = null;
let pinnedInfoBtn = null;

function showToast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { el.hidden = true; }, 3400);
}

function applyAppearance() {
  const html = document.documentElement;
  html.setAttribute("data-theme", cfg.theme || "dark");
  html.setAttribute("data-accent", cfg.accent || "amber");
  html.setAttribute("data-radius", cfg.radius || "rounded");
  html.setAttribute("data-density", cfg.density || "comfortable");
  html.setAttribute("data-glass", cfg.glass_ui === false ? "off" : "on");
  const scale = Number(cfg.font_scale || 100);
  document.documentElement.style.setProperty("--font-size", `${(13.5 * scale / 100).toFixed(2)}px`);

  document.querySelectorAll("#accent-swatches .swatch").forEach((sw) => {
    sw.classList.toggle("active", sw.dataset.accent === (cfg.accent || "amber"));
  });
}

function syncSegGroups() {
  document.querySelectorAll(".seg-group[data-bind]").forEach((group) => {
    const key = group.dataset.bind;
    const val = String(cfg[key] ?? "");
    group.querySelectorAll(".seg-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.val === val);
    });
  });
}

function setVal(id, v) {
  const el = document.getElementById(id);
  if (el) el.value = v ?? "";
}

function setChk(id, v) {
  const el = document.getElementById(id);
  if (el) el.checked = !!v;
}

function populateForm() {
  // Play quick controls
  setVal("play-res", cfg.resolution);
  setChk("play-6gb", cfg.optimize_6gb_vram);
  setChk("play-12gb", cfg.whiskey_low_ram_12gb);
  setChk("play-skip-intro", cfg.skip_intro);

  // Graphics
  setVal("cfg-resolution", cfg.resolution);
  setChk("cfg-stretch", cfg.stretch);
  setChk("cfg-hdr", cfg.hdr);
  setVal("cfg-hdr-pw", cfg.hdr_paper_white);
  setVal("cfg-object-lod", cfg.object_lod || "default");
  setVal("cfg-crowd-density", cfg.crowd_density || "100%");
  setVal("cfg-traffic-density", cfg.traffic_density || "100%");
  setVal("cfg-mb-limit", cfg.motion_blur_limit || "default");
  setVal("cfg-mb-scale", cfg.motion_blur_scale || "default");
  setVal("cfg-exposure", cfg.exposure);
  setVal("cfg-gamma", cfg.gamma || "default");
  setVal("cfg-sync-interval", cfg.sync_interval || "default");
  setVal("cfg-color-filter", cfg.color_filter || "default");
  setVal("cfg-hud-place", cfg.hud_placement);
  setVal("cfg-hud-scale", cfg.hud_scale);
  setVal("cfg-panel-corner", cfg.panel_corner);
  setVal("cfg-panel-scale", cfg.panel_scale);
  setVal("cfg-panel-opacity", cfg.panel_opacity);
  setVal("cfg-panel-color", cfg.panel_color);
  setVal("cfg-f10-style", cfg.f10_style || "new");
  setChk("cfg-panel-small-detail", cfg.panel_small_detail !== false);
  setChk("cfg-advisor", cfg.advisor);

  // Upscaling & FG
  setVal("cfg-upscaler-scale", cfg.upscaler_scale);
  setVal("cfg-scaling-mode", cfg.scaling_mode || "default");
  setVal("cfg-dlss-preset", cfg.dlss_preset);
  setVal("cfg-sharpening", cfg.sharpening);
  setVal("cfg-fg-gen", cfg.frame_generator);
  setVal("cfg-fg-backend", cfg.fg_backend || "ngx");
  setVal("cfg-fg-camera", cfg.fg_camera || "default");
  setChk("cfg-mfg", cfg.mfg_unlocker);
  setChk("cfg-frame-warp", !!cfg.frame_warp);
  setVal("cfg-frame-warp-reach", cfg.frame_warp_reach || "1.9");
  setVal("cfg-frame-warp-edge-pad", cfg.frame_warp_edge_pad || "auto");
  setChk("cfg-neural-rendering", !!cfg.neural_rendering);
  setVal("cfg-neural-rendering-scale", cfg.neural_rendering_scale || "100%");

  // Controls
  setVal("cfg-prompts", cfg.prompts);
  setVal("cfg-mouse-sens", cfg.mouse_sens);
  setChk("cfg-invert-y", cfg.invert_y);
  setChk("cfg-wheel-invert", cfg.wheel_invert);
  setChk("cfg-hide-cursor", cfg.hide_pad_cursor);
  setChk("cfg-dualsense", cfg.dualsense);
  setVal("cfg-ds-strength", cfg.ds_trigger_strength);
  setVal("cfg-ds-lightbar", cfg.ds_lightbar);
  setVal("cfg-haptics-gain", cfg.haptics_gain);

  // Game & Folders
  setVal("cfg-gamedir", cfg.game_dir);
  setChk("cfg-first-person", cfg.first_person);
  setVal("cfg-fp-fov", cfg.first_person_fov || "default");
  setChk("cfg-skip-intro", cfg.skip_intro);
  setChk("cfg-trainer", cfg.trainer);
  setChk("cfg-weather-fix", !!cfg.weather_fix);
  setChk("cfg-rain-fix", !!cfg.rain_fix);
  setVal("cfg-language", cfg.language);
  setChk("cfg-check-updates-start", cfg.check_updates_at_start);
  setVal("cfg-runtimeroot", cfg.runtime_root);
  setVal("cfg-cachedir", cfg.cache_dir);
  setVal("cfg-datadir", cfg.data_dir);
  setVal("cfg-streamlinedir", cfg.streamline_dir);
  setVal("cfg-controlsini", cfg.controls_ini);

  // Whiskey Tuning (fresh defaults start OFF)
  setChk("cfg-6gb", !!cfg.optimize_6gb_vram);
  setChk("cfg-ui-half", !!cfg.ui_half_res);
  setChk("cfg-vol-low", !!cfg.vol_raymarch_low);
  setChk("cfg-alpha-low", !!cfg.alpha_trans_low);
  setChk("cfg-rt-fast", !!cfg.rt_fast_trace);
  setChk("cfg-keep-drawn", !!cfg.keep_drawn_pipelines);
  setChk("cfg-anti-freeze", !!cfg.anti_freeze_wait);
  setChk("cfg-sl-vram-guard", !!cfg.streamline_vram_guard);
  setChk("cfg-amd-rt-min", !!cfg.amd_rt_min_preset);
  setChk("cfg-async-heap-reap", !!cfg.async_heap_reap);
  setChk("cfg-dstorage-burst", !!cfg.dstorage_burst);
  setChk("cfg-vrs-enabled", !!cfg.vrs_enabled);
  setChk("cfg-12gb", !!cfg.whiskey_low_ram_12gb);
  setVal("cfg-inflate-mb", cfg.inflate_cache_mb || "0");
  setVal("cfg-kept-mips", cfg.kept_mips_mb || "Auto");
  setVal("cfg-stream-budget", cfg.stream_budget || "Auto");
  setVal("cfg-card-budget", cfg.card_budget || "Auto");
  setChk("cfg-nvapi-cvv", !!cfg.nvapi_cvv);
  setVal("cfg-dstorage-cache", cfg.dstorage_cache_gb || "Auto");
  setVal("cfg-pipeline-workers", cfg.pipeline_workers || "Auto");
  setVal("cfg-xma-buffer", cfg.xma_audio_buffer_ms || "60");

  // Advanced
  prevGameLocale = cfg.game_locale || "auto";
  setVal("cfg-game-locale", prevGameLocale);
  setChk("cfg-no-tearing", cfg.no_tearing);
  setVal("cfg-extra", cfg.extra_switches);

  // Add-ons
  setChk("addon-mfg-toggle", cfg.mfg_unlocker);
  setChk("addon-vise-toggle", cfg.vise_enabled);
  setChk("addon-ultimate-toggle", !!cfg.unlock_ultimate_edition);
  setChk("addon-vice-toggle", !!cfg.unlock_vice_pack);

  // Appearance
  setChk("cfg-glass", cfg.glass_ui !== false);

  syncSegGroups();
  syncCustomDropdowns();
  applyEditionAndLocks();
  applyAppearance();
  refreshIndonesianPackStatus();
  applyUiLanguage();
  updateHeroPills();
}

let mfgInstalledKnown = null;

function applyEditionAndLocks() {
  const edition = (lastSysInfo?.edition || "nvidia").toLowerCase();
  document.body.dataset.edition = edition;
  const pill = document.getElementById("edition-pill");
  if (pill) pill.textContent = edition === "amd" ? "AMD" : "NVIDIA";

  // In AMD Edition, ensure upscaler/FG never stay on NVIDIA-only DLSS
  if (edition === "amd") {
    if (cfg.upscaler === "dlss") cfg.upscaler = "fsr";
    if (cfg.frame_generator === "dlss") cfg.frame_generator = "fsr";
    if (cfg.fg_backend === "streamline") cfg.fg_backend = "ngx";
    if (cfg.nvapi_cvv) cfg.nvapi_cvv = false;
  }

  // Lock MFG Unlocker switch & 3x / 4x / 5x / 6x Frame Gen until MFG Unlocker is installed (NVIDIA Edition).
  // Unlocks automatically as soon as MFG Unlocker is installed — subtle hover nudge & tooltip only.
  const mfgInstalled = mfgInstalledKnown !== null ? mfgInstalledKnown : !!lastSysInfo?.mfg_installed;
  const mfgKnown = mfgInstalledKnown !== null || lastSysInfo !== null;
  const mfgUnlocked = edition !== "amd" && mfgInstalled;
  const mfgLocked = mfgKnown ? !mfgUnlocked : false;
  let autoCorrected = false;

  const mfgLockTip = cfg.ui_lang === "id"
    ? "Download MFG Unlocker dulu di tab Add-ons."
    : "Download MFG Unlocker first in the Add-ons tab.";
  for (const chkId of ["cfg-mfg", "addon-mfg-toggle"]) {
    const chk = document.getElementById(chkId);
    if (!chk) continue;
    chk.disabled = mfgLocked;
    if (mfgLocked) {
      chk.checked = false;
    } else if (mfgInstalled) {
      chk.checked = !!cfg.mfg_unlocker;
    }
    const sw = chk.closest(".switch");
    if (sw) {
      sw.classList.toggle("switch-locked", mfgLocked);
      if (mfgLocked) {
        sw.dataset.lockTip = mfgLockTip;
      } else {
        delete sw.dataset.lockTip;
      }
    }
    const row = chk.closest(".toggle-row") || chk.closest(".addon-toggle-wrap");
    if (row) row.classList.toggle("toggle-locked", mfgLocked);
  }
  if (mfgLocked && cfg.mfg_unlocker) {
    cfg.mfg_unlocker = false;
    autoCorrected = true;
  }

  const fgGroup = document.getElementById("fg-mult-group");
  if (fgGroup) {
    fgGroup.querySelectorAll('.seg-btn[data-requires-mfg="1"]').forEach((btn) => {
      const base = btn.dataset.val;
      const isLocked = mfgLocked;
      btn.classList.toggle("locked", isLocked);
      btn.disabled = false;
      btn.setAttribute("aria-disabled", String(isLocked));
      btn.textContent = base;
      if (!isLocked) {
        delete btn.dataset.lockTip;
        btn.title = `Multi-Frame Generation ${base}`;
      } else {
        btn.removeAttribute("title");
        btn.dataset.lockTip = cfg.ui_lang === "id"
          ? `Download MFG Unlocker di tab Add-ons dulu untuk membuka ${base}.`
          : `Download MFG Unlocker first in the Add-ons tab to unlock ${base}.`;
      }
    });
  }
  const lockHint = document.getElementById("fg-lock-hint");
  if (lockHint) {
    lockHint.hidden = true;
  }
  const mfgHint = document.getElementById("mfg-status-hint");
  if (mfgHint) {
    mfgHint.classList.toggle("mfg-warn-hint", mfgLocked);
    if (mfgLocked) {
      mfgHint.textContent = cfg.ui_lang === "id"
        ? "Download MFG Unlocker dulu di tab Add-ons untuk membuka switch ini & Frame Gen 3x / 4x / 5x / 6x."
        : "Download MFG Unlocker first in the Add-ons tab to unlock this switch & 3x / 4x / 5x / 6x.";
    } else if (mfgInstalled) {
      mfgHint.textContent = cfg.mfg_unlocker
        ? (cfg.ui_lang === "id"
            ? "MFG Unlocker aktif — Frame Gen 3x / 4x / 5x / 6x terbuka."
            : "MFG Unlocker active — 3x / 4x / 5x / 6x unlocked.")
        : (cfg.ui_lang === "id"
            ? "MFG Unlocker terpasang — nyalakan switch atau pilih 3x / 4x / 5x / 6x untuk mengaktifkan."
            : "MFG Unlocker installed — turn on or select 3x / 4x / 5x / 6x to activate.");
    } else {
      mfgHint.textContent = cfg.ui_lang === "id"
        ? "Memeriksa status MFG Unlocker…"
        : "Checking MFG Unlocker status…";
    }
  }

  // Only clamp saved 3x/4x/5x/6x back to 2x AFTER disk detection confirmed MFG is missing
  if (mfgLocked && ["3x", "4x", "5x", "6x"].includes(cfg.frame_gen)) {
    cfg.frame_gen = "2x";
    autoCorrected = true;
    syncSegGroups();
    updateHeroPills();
  }
  if (autoCorrected && cfg.has_configured && invoke) {
    invoke("save_config", { cfg }).catch(() => {});
  }

  // Reflex 2 Frame Warp (BETA) lock when nvngx_latewarp.dll is missing
  const lwInstalled = !!lastSysInfo?.latewarp_installed;
  const lwChk = document.getElementById("cfg-frame-warp");
  const lwHint = document.getElementById("latewarp-status-hint");
  const lwInstallRow = document.getElementById("latewarp-install-row");
  if (lwChk) {
    lwChk.disabled = !lwInstalled;
    if (!lwInstalled && lwChk.checked) {
      lwChk.checked = false;
      cfg.frame_warp = false;
    }
  }
  if (lwHint) {
    lwHint.textContent = lwInstalled
      ? "Reflex 2 runtime detected (nvngx_latewarp.dll). Experimental — keep OFF if you hit VRAM pressure on 6 GB GPUs."
      : "Locked — nvngx_latewarp.dll not found. Click Install below to download the signed Reflex 2 runtime (~0.9 MB).";
  }
  if (lwInstallRow) lwInstallRow.hidden = lwInstalled;

  // Dynamic subtitle in Whiskey Tuning showing user's detected CPU/GPU/RAM
  const sub = document.getElementById("tuning-hw-subtitle");
  if (sub && lastSysInfo) {
    sub.textContent = `Detected: ${lastSysInfo.gpu_name} (${lastSysInfo.gpu_vram_gb} GB VRAM) · ${lastSysInfo.ram_total_gb} GB RAM · ${lastSysInfo.cpu_threads} Threads — click Auto-Apply to tune for your PC.`;
  }
}

// ---------------- EN / ID Localization ----------------
const I18N = {
  en: {
    nav_play: "Play",
    nav_system: "System",
    nav_settings: "Settings",
    nav_addons: "Add-ons",
    nav_saves: "Saves",
    nav_console: "Console",
    nav_appearance: "Appearance",
    check_update: "Check Update",
    prepare_shaders: "Prepare Shaders",
    play_btn: "Play",
    stop_btn: "Stop",
    addons_title: "Add-ons",
    addons_sub: "Install official releases directly from GitHub or add your own custom add-ons from Windows Explorer.",
    add_custom_addon: "+ Add Custom Add-on",
    load_with_game: "Load with game",
    install: "Install",
    update: "Update",
    verify: "Verify",
    remove: "Remove",
    installing: "Installing…",
    updating: "Updating…",
    not_installed: "Not installed",
    checking_upd: "Checking for Updates…",
    contacting_gh: "Contacting GitHub Releases…",
    up_to_date: "Whiskey is Up to Date",
    upd_now: "Update Now",
    upd_later: "Update Later",
    close: "Close",
    done: "Done",
    cancel: "Cancel",
    preparing_shaders: "Preparing Shaders",
    preparing_sub: "Pre-compiling D3D12 pipelines into your shader cache",
  },
  id: {
    nav_play: "Main",
    nav_system: "Sistem",
    nav_settings: "Pengaturan",
    nav_addons: "Add-ons",
    nav_saves: "Simpanan",
    nav_console: "Konsol",
    nav_appearance: "Tampilan",
    check_update: "Cek Update",
    prepare_shaders: "Siapkan Shader",
    play_btn: "Mainkan",
    stop_btn: "Berhenti",
    addons_title: "Add-ons",
    addons_sub: "Install rilis resmi langsung dari GitHub atau tambahkan add-on kustom sendiri lewat Windows Explorer.",
    add_custom_addon: "+ Tambah Add-on Kustom",
    load_with_game: "Muat saat main",
    install: "Install",
    update: "Update",
    verify: "Verifikasi",
    remove: "Hapus",
    installing: "Menginstall…",
    updating: "Mengupdate…",
    not_installed: "Belum terpasang",
    checking_upd: "Mengecek Update…",
    contacting_gh: "Menghubungi GitHub Releases…",
    up_to_date: "Whiskey Sudah Paling Baru",
    upd_now: "Update Sekarang",
    upd_later: "Nanti Saja",
    close: "Tutup",
    done: "Selesai",
    cancel: "Batal",
    preparing_shaders: "Menyiapkan Shader",
    preparing_sub: "Mempersiapkan pipeline D3D12 ke shader cache agar main lebih lancar",
  },
};

function t(key) {
  const lang = cfg.ui_lang === "id" ? "id" : "en";
  return I18N[lang][key] || I18N.en[key] || key;
}

const INFO_DOCS_ID = {
  console: {
    title: "Profil Konsol",
    body: "Memilih apakah game berjalan dengan profil Xbox Series S (aset & VRAM lebih ringan) atau Xbox Series X.",
    rec: "Rekomendasi: Series S untuk GPU 6–8 GB VRAM.",
  },
  resolution: {
    title: "Resolusi Output",
    body: "Ukuran jendela dan swapchain tampilan game. Menurunkan resolusi meringankan beban VRAM & GPU.",
    rec: "Rekomendasi: 1920×1080 dengan DLSS.",
  },
  display_mode: {
    title: "Mode Tampilan",
    body: "Borderless mengisi layar penuh tanpa kedipan alt-tab; Windowed berjalan dalam jendela biasa.",
    rec: "Rekomendasi: Borderless.",
  },
  stretch: {
    title: "Regangkan Penuh Layar",
    body: "Meregangkan output resolusi lebih rendah (misal 720p/900p) agar memenuhi layar penuh.",
    rec: "Rekomendasi: Off kecuali main di bawah resolusi native.",
  },
  hdr: {
    title: "Output HDR10",
    body: "Mengaktifkan tampilan 10-bit HDR saat Windows HDR menyala di monitor kamu.",
    rec: "Rekomendasi: Off pada layar laptop SDR.",
  },
  hdr_paper_white: {
    title: "HDR Paper White",
    body: "Mengatur kecerahan HUD dan elemen UI SDR dalam satuan nits saat HDR10 aktif.",
    rec: "Rekomendasi: 150 nits.",
  },
  texture_detail: {
    title: "Detail Tekstur",
    body: "Menurunkan level mip tekstur 1 atau 2 tingkat untuk menghemat VRAM (~75% lebih hemat pada tekstur terdekat).",
    rec: "Rekomendasi: 1 Down pada GPU 6 GB VRAM agar bebas lag gedung & menu.",
  },
  crowd_density: {
    title: "Kepadatan Kerumunan (NPC)",
    body: "Mengatur kepadatan NPC pejalan kaki & kerumunan secara live (0%–150%) tanpa mengganggu karakter misi. Menurunkan opsi ini memangkas beban CPU AI, draw call, BVH Ray Tracing, dan VRAM.",
    rec: "Rekomendasi: 100% (Default), atau 50%–75% untuk menaikkan FPS di pusat kota padat.",
  },
  traffic_density: {
    title: "Kepadatan Lalu Lintas (Kendaraan)",
    body: "Mengatur jumlah mobil/kendaraan yang melintas & terparkir secara live (0%–150%). Mengurangi beban fisika CPU, draw call, BVH RT, dan stutter streaming saat menyetir cepat.",
    rec: "Rekomendasi: 100% (Default), atau 50%–75% untuk menyetir lebih mulus di VRAM 6 GB.",
  },
  motion_blur: {
    title: "Motion Blur",
    body: "Mengaktifkan atau mematikan efek blur pergerakan kamera bawaan game.",
    rec: "Rekomendasi: Off agar gambar lebih tajam.",
  },
  motion_blur_limit: {
    title: "Batas Panjang Motion Blur",
    body: "Membatasi panjang maksimum garis motion blur kamera (bawaan game: 16).",
    rec: "Rekomendasi: Default (16) atau 8 agar blur lebih rapi.",
  },
  motion_blur_scale: {
    title: "Kekuatan Motion Blur",
    body: "Pengali kekuatan motion blur bawaan game (bawaan: 1.0×).",
    rec: "Rekomendasi: Default (1.0×) atau 0.5× untuk efek lebih halus.",
  },
  exposure: {
    title: "Eksposur (EV)",
    body: "Mengatur kecerahan gambar akhir dalam satuan EV secara langsung.",
    rec: "Rekomendasi: Default (0.0 EV).",
  },
  gamma: {
    title: "Gamma",
    body: "Mengatur kurva gamma gambar (bawaan 15 = γ 2.4; makin kecil makin terang, makin besar makin gelap).",
    rec: "Rekomendasi: Default (15).",
  },
  sync_interval: {
    title: "Sync Interval (VSync)",
    body: "Jumlah refresh layar per frame (1–4) saat batas FPS tidak dikunci.",
    rec: "Rekomendasi: Default.",
  },
  color_filter: {
    title: "Filter Warna (Kurangi Tone Kuning)",
    body: "Mengurangi tone kekuningan pada scene secara live sebelum Frame Generation & UI (mendukung SDR & HDR10). Di 0% nol VRAM dan nol beban GPU.",
    rec: "Rekomendasi: Default (0%) untuk warna bawaan, atau 50%–75% agar warna lebih netral.",
  },
  hud_placement: {
    title: "Posisi HUD",
    body: "Mengatur letak radar dan HUD, berguna terutama di monitor ultrawide.",
    rec: "Rekomendasi: Default.",
  },
  hud_scale: {
    title: "Skala HUD",
    body: "Mengubah ukuran radar dan elemen HUD di layar.",
    rec: "Rekomendasi: Default (100%).",
  },
  perf_overlay: {
    title: "Panel Performa (F9)",
    body: "Menampilkan FPS, grafik frame-time, VRAM, dan jumlah pipeline secara live. Bisa buka/tutup pakai F9.",
    rec: "Rekomendasi: Off atau Compact.",
  },
  panel_corner: {
    title: "Sudut Panel",
    body: "Memilih pojok layar tempat panel performa F9 ditempatkan.",
    rec: "Rekomendasi: Top Left.",
  },
  panel_scale: {
    title: "Ukuran Panel",
    body: "Mengatur skala teks dan grafik panel performa F9.",
    rec: "Rekomendasi: 100%.",
  },
  panel_opacity: {
    title: "Transparansi Panel",
    body: "Mengatur tingkat transparansi kaca panel performa F9, menu F10, dan banner pipeline.",
    rec: "Rekomendasi: 75% (atau 50% biar lebih transparan).",
  },
  panel_color: {
    title: "Tema Warna Panel",
    body: "Memilih nuansa warna & aksen panel performa F9, menu F10, dan banner pipeline.",
    rec: "Rekomendasi: Whiskey Amber atau Whiskey Brown.",
  },
  f10_style: {
    title: "Gaya Menu F10",
    body: "Memilih tampilan menu F10 antara Nothing Dot Pro (kotak melayang di tengah) atau panel samping klasik.",
    rec: "Rekomendasi: Nothing Dot Pro.",
  },
  panel_small_detail: {
    title: "Detail Panel Ringkas (F9)",
    body: "Menampilkan detail telemetri tambahan pada mode ringkas panel F9 (LARP_PANEL_SMALL_DETAIL).",
    rec: "Rekomendasi: On.",
  },
  advisor: {
    title: "Peringatan Advisor In-Game",
    body: "Menampilkan pemberitahuan otomatis jika VRAM atau pagefile mendekati batas kritis.",
    rec: "Rekomendasi: On.",
  },
  fps_cap: {
    title: "Batas Frame Rate",
    body: "Target batas FPS game. Pilih Uncap agar Frame Generation bisa berjalan bebas.",
    rec: "Rekomendasi: Uncap (atau 40/60 untuk frame pacing stabil).",
  },
  upscaler: {
    title: "Upscaler",
    body: "Merender di resolusi internal lebih rendah lalu menajamkannya dengan NVIDIA DLSS, AMD FSR 3.1, atau DittoSR.",
    rec: "Rekomendasi: DLSS untuk GPU RTX.",
  },
  upscaler_scale: {
    title: "Skala Kualitas Upscaler",
    body: "Persentase resolusi render internal sebelum upscaling. Makin rendah, FPS makin tinggi & VRAM makin hemat.",
    rec: "Rekomendasi: 53.3% (Balanced-Low) atau 58% pada RTX 4050.",
  },
  scaling_mode: {
    title: "Skala Render Bawaan Game (Upscaler Off)",
    body: "Mengatur rasio resolusi render bawaan game (1/2 hingga 1/1) saat upscaler DLSS / FSR / DittoSR dimatikan.",
    rec: "Rekomendasi: Default (hanya aktif saat Upscaler = Off).",
  },
  dlss_preset: {
    title: "Preset Model DLSS",
    body: "Memilih model neural NVIDIA NGX DLSS. Preset J/K (DLSS 4) & L/M (DLSS 4.5) memakai model Transformer yang paling tajam dan stabil. Preset A–F memakai model CNN yang lebih ringan (Preset E paling cepat untuk menekan ms GPU di kartu 6 GB).",
    rec: "Rekomendasi: Preset K (seimbang), M (Performance), atau E (ms paling rendah).",
  },
  sharpening: {
    title: "Penajaman (Sharpening)",
    body: "Kekuatan penajaman gambar setelah upscaling (NVIDIA Image Scaling di DLSS, RCAS di FSR).",
    rec: "Rekomendasi: 0.3–0.5.",
  },
  frame_gen: {
    title: "Frame Generation",
    body: "Menghasilkan frame tambahan (2×, 3×, 4×, 5×, 6×) agar gerakan lebih mulus. 3×–6× di RTX 40 butuh MFG Unlocker.",
    rec: "Rekomendasi: 2× atau 3× (4×–6× jika base FPS sudah stabil).",
  },
  frame_generator: {
    title: "Mesin Frame Generator",
    body: "Memilih engine frame generation: NVIDIA DLSS FG, AMD FSR FG, MVFG bawaan (semua GPU, hingga 6×), atau DittoSR FG.",
    rec: "Rekomendasi: NVIDIA DLSS FG di RTX 40.",
  },
  fg_backend: {
    title: "Backend Frame Gen",
    body: "Native NGX langsung ke driver NVIDIA; Streamline memakai sl.interposer.dll dengan anti-ghosting inline ONLY_VALID_NOW dan dukungan Reflex 2 Frame Warp.",
    rec: "Rekomendasi: Streamline (anti-ghosting terbaik & Reflex 2) atau Native NGX (VRAM paling irit).",
  },
  fg_camera: {
    title: "Mode Kamera FG (Streamline)",
    body: "Memilih apakah Streamline DLSS FG memakai matriks kamera asli game (Default) atau projection-only.",
    rec: "Rekomendasi: Auto / Real Camera.",
  },
  reflex: {
    title: "NVIDIA Reflex",
    body: "Mengurangi input lag dengan menyinkronkan antrean render CPU. Mode Boost menjaga clock GPU tetap tinggi.",
    rec: "Rekomendasi: On.",
  },
  mfg_unlocker: {
    title: "MFG Unlocker (3×–6×)",
    body: "Mengaktifkan add-on MFG Unlocker untuk membuka 3×/4×/5×/6× Multi-Frame Generation di seri RTX 40.",
    rec: "Rekomendasi: Off kecuali sudah menginstall MFG Unlocker di tab Add-ons.",
  },
  frame_warp: {
    title: "Reflex 2 Frame Warp (BETA)",
    body: "Fitur eksperimental NVIDIA RTX yang menggeser kamera 3D sesaat sebelum ditampilkan untuk memangkas input lag Frame Gen. Butuh nvngx_latewarp.dll.",
    rec: "Rekomendasi: Off secara default (BETA), aman dicoba dengan Margin Auto.",
  },
  frame_warp_reach: {
    title: "Jangkauan Frame Warp (BETA)",
    body: "Batas sudut maksimum (1.0°–4.0°) pergeseran kamera Frame Warp. Di atas 1.9° bisa menambah artefak pinggir layar.",
    rec: "Rekomendasi: 1.9°.",
  },
  frame_warp_edge_pad: {
    title: "Margin Frame Warp (BETA)",
    body: "Padding pinggir (px) untuk mengurangi smear tepi layar. Auto memakai 0 px di VRAM <=6 GB (~0.12 ms GPU, hemat 25-45 MB VRAM), 48 px di 8 GB, dan 96 px di 12 GB+.",
    rec: "Rekomendasi: Auto (VRAM-Aware).",
  },
  object_lod: {
    title: "Jarak Detail Objek (Object LOD)",
    body: "Mengatur seberapa jauh mesh 3D & properti kota tetap detail (key resmi object_detail_distance). Menurunkan ke 75%-85% mengurangi beban draw call & CPU preparing di pusat kota; menaikkan ke 125%-150% memperjauh ketajaman untuk GPU 12-24 GB.",
    rec: "Rekomendasi: 100% (Stock Default) atau 75%-85% di VRAM 6 GB.",
  },
  neural_rendering: {
    title: "DLSS 5 Neural Rendering (BETA)",
    body: "Pass eksperimental NVIDIA DLSS 5 Neural Rendering (Feature 18) pada frame akhir. Default MATI dengan pengaman VRAM otomatis, verifikasi driver (610.88+), dan verifikasi tanda tangan nvngx_dlssnr.dll. Otomatis pause kalau VRAM mepet.",
    rec: "Rekomendasi: Off di GPU 6-8 GB; khusus eksperimen di RTX 12 GB+ yang punya runtime nvngx_dlssnr.dll.",
  },
  neural_rendering_scale: {
    title: "Skala Resolusi Neural Rendering",
    body: "Resolusi internal model DLSS 5 Neural Rendering relatif terhadap resolusi layar. Menurunkan ke 75% atau 50% mengurangi beban GPU dan pemakaian VRAM.",
    rec: "Rekomendasi: 100% (16 GB+), 75% (12 GB).",
  },
  controls_mode: {
    title: "Mode Kontrol",
    body: "Memilih deteksi otomatis, fokus Mouse & Keyboard, atau khusus Gamepad saja.",
    rec: "Rekomendasi: Auto.",
  },
  prompts: {
    title: "Ikon Tombol (Prompts)",
    body: "Memaksa ikon tombol kontroler/keyboard yang tampil di dalam game.",
    rec: "Rekomendasi: Xbox (untuk stik Xbox / GameSir).",
  },
  mouse_sens: {
    title: "Sensitivitas Mouse",
    body: "Pengali kecepatan putaran kamera mouse 1:1.",
    rec: "Rekomendasi: 1.0×.",
  },
  vehicle_auto_center: {
    title: "Auto-Center Kamera Kendaraan",
    body: "Otomatis meluruskan kamera ke belakang mobil saat menyetir (bisa diubah cepat pakai F8).",
    rec: "Rekomendasi: On atau Auto.",
  },
  keyboard_driving: {
    title: "Menyetir Keyboard (Keyboard Driving)",
    body: "Mengatur LARP_KEYBOARD_DRIVING untuk kurva belok WASD yang lebih halus saat menyetir pakai keyboard. Default mengikuti controls.ini & F10.",
    rec: "Rekomendasi: Default (atau On jika menyetir pakai keyboard).",
  },
  invert_y: {
    title: "Balik Sumbu Y Mouse",
    body: "Membalik arah pandang atas/bawah mouse.",
    rec: "Rekomendasi: Off.",
  },
  wheel_invert: {
    title: "Balik Scroll Mouse",
    body: "Membalik arah scroll roda mouse untuk ganti senjata/radio.",
    rec: "Rekomendasi: Off.",
  },
  hide_pad_cursor: {
    title: "Sembunyikan Kursor saat Pakai Stik",
    body: "Otomatis menyembunyikan kursor mouse Windows saat bermain memakai gamepad.",
    rec: "Rekomendasi: On.",
  },
  dualsense: {
    title: "Adaptive Triggers & Haptics DualSense",
    body: "Mengaktifkan fitur getaran haptics & trigger adaptif khusus stik PS5 DualSense.",
    rec: "Rekomendasi: Off untuk stik Xbox / GameSir.",
  },
  ds_trigger_strength: {
    title: "Kekuatan Trigger DualSense",
    body: "Mengatur tingkat tahanan tombol L2/R2 pada DualSense.",
    rec: "Rekomendasi: Medium.",
  },
  ds_lightbar: {
    title: "Warna Lightbar DualSense",
    body: "Mengatur warna lampu LED stik PS5 atau membiarkannya dinamis.",
    rec: "Rekomendasi: Dynamic.",
  },
  haptics_gain: {
    title: "Penguatan Audio Haptics",
    body: "Menaikkan intensitas getaran haptics DualSense dalam satuan dB.",
    rec: "Rekomendasi: +8 dB.",
  },
  game_dir: {
    title: "Folder Game",
    body: "Folder tempat file executable game disimpan.",
    rec: "Simpan di NVMe SSD internal tercepat.",
  },
  first_person: {
    title: "Kamera Orang Pertama (F7 / X+Bawah)",
    body: "Mengaktifkan mode sudut pandang orang pertama saat jalan & menyetir (tekan F7 di keyboard atau X/Kotak + D-Pad Bawah di stik).",
    rec: "Rekomendasi: Off secara default.",
  },
  first_person_fov: {
    title: "FOV Orang Pertama (Eksperimental)",
    body: "Mengatur sudut pandang horizontal 16:9 (60°–120°) saat mode First-Person sambil menjaga rasio zoom/aim. Khusus build 1.0.2.1.",
    rec: "Rekomendasi: Default (atau 90°–100° saat pakai First-Person).",
  },
  skip_intro: {
    title: "Lewati Logo Intro",
    body: "Langsung masuk ke menu utama tanpa menonton animasi intro.",
    rec: "Rekomendasi: On.",
  },
  trainer: {
    title: "Trainer Bawaan & Menu Tersembunyi",
    body: "Mengaktifkan halaman trainer di dalam menu F10.",
    rec: "Rekomendasi: On.",
  },
  weather_fix: {
    title: "Fix Cuaca Dinamis (Eksperimental)",
    body: "Memasang 10 hook atomik untuk memperbaiki transisi cuaca dinamis, jadwal musim, dan bug cuaca nyangkut pasca-misi/save supaya cuaca hidup dan berganti alami.",
    rec: "Rekomendasi: Nyalakan jika ingin cuaca dinamis berjalan hidup.",
  },
  rain_fix: {
    title: "Fix Hujan Free-Roam",
    body: "Memperbaiki preset hujan musiman yang kering menjadi hujan nyata (gerimis, hujan, badai) dan menyinkronkan intensitas rintik hujan tanpa mengganggu cuaca misi/cutscene. Bisa diubah live di F10.",
    rec: "Rekomendasi: Pasangkan dengan Fix Cuaca Dinamis (0% beban FPS).",
  },
  language: {
    title: "Bahasa Overlay In-Game",
    body: "Bahasa tampilan untuk menu F10 dan panel performa di dalam game.",
    rec: "Rekomendasi: Bahasa Windows (Auto).",
  },
  check_updates_at_start: {
    title: "Cek Update saat Startup",
    body: "Otomatis mengecek GitHub Releases setiap kali Whiskey dibuka.",
    rec: "Rekomendasi: Off (bisa cek manual kapan saja di sidebar).",
  },
  runtime_root: {
    title: "Folder Runtime Whiskey",
    body: "Folder berisi bin\\larp.exe, shader-replace, DLL DLSS/FSR, dan logs.",
    rec: "Default: Folder tempat Whiskey.exe berada.",
  },
  cache_dir: {
    title: "Folder Shader Cache",
    body: "Lokasi penyimpanan pipeline shader terkompilasi. Arahkan ke folder cache lama agar tidak perlu compile ulang dari awal!",
    rec: "Simpan di SSD internal. Kosongkan untuk <Whiskey>\\cache.",
  },
  data_dir: {
    title: "Folder Data & Simpanan",
    body: "Lokasi folder save slot (7952987A\\saves) dan settings.ini.",
    rec: "Kosongkan untuk <Whiskey>\\data.",
  },
  streamline_dir: {
    title: "Folder Streamline",
    body: "Folder kustom berisi sl.interposer.dll NVIDIA untuk Streamline Frame Gen.",
    rec: "Kosongkan untuk bin\\streamline.",
  },
  controls_ini: {
    title: "File Kontrol Kustom (controls.ini)",
    body: "File controls.ini kustom untuk keybinding mouse & keyboard.",
    rec: "Kosongkan untuk keybind bawaan.",
  },
  keep_drawn_pipelines: {
    title: "Keep Drawn Pipelines & Quad Prewarm",
    body: "Menahan pipeline yang sudah digambar tetap hangat di memori & pre-warm varian quad agar tidak ada micro-stutter saat muter kamera atau masuk gedung.",
    rec: "Rekomendasi: Off untuk RAM <=12 GB, On untuk RAM 16-32 GB.",
  },
  dstorage_cache_gb: {
    title: "Cache DirectStorage NVMe",
    body: "Ukuran cache aset terdekompresi di SSD NVMe. Cache lebih besar mempercepat streaming kota & bangunan tanpa menurunkan detail grafik.",
    rec: "Rekomendasi: 4 GB (atau 6 GB jika SSD lega).",
  },
  pipeline_workers: {
    title: "Worker Compile Pipeline",
    body: "Jumlah thread CPU untuk memuat pipeline D3D12 saat startup. 4 Worker bikin loading awal 2× lebih cepat (aman dengan pagefile SSD 16-24 GB).",
    rec: "Rekomendasi: 4 Workers.",
  },
  anti_freeze_wait: {
    title: "Anti-Freeze Shader Wait (16 ms)",
    body: "Membatasi waktu tunggu shader baru maksimal 16 ms per frame agar mobil saat balapan/ngebut tidak pernah beku berdetik-detik sambil shader di-compile di background.",
    rec: "Rekomendasi: On.",
  },
  streamline_vram_guard: {
    title: "6 GB VRAM Anti-Spill Guard",
    body: "Menyisakan ruang aman WDDM 384 MB di GPU < 7 GB saat Frame Generation aktif (Native NGX, Streamline, maupun FSR) — atau 256 MB tanpa FG — agar VRAM tidak meluber ke Shared RAM. Otomatis tidak aktif di GPU 8 GB+.",
    rec: "Rekomendasi: On untuk semua GPU kelas 6 GB.",
  },
  async_heap_reap: {
    title: "Background GPU Heap Teardown",
    body: "Memindahkan proses pelepasan heap D3D12 yang menganggur ke thread background prioritas rendah supaya tidak bikin micro-stutter saat ngebut. Otomatis dibypass jika memori sedang mepet.",
    rec: "Opsional: Coba nyalakan kalau terasa stutter halus saat berkendara lama.",
  },
  dstorage_burst: {
    title: "DirectStorage Burst Unpack (+2 Workers)",
    body: "Menambah 2 worker dekompresi tekstur SIMD prioritas rendah untuk mempercepat loading aset kota saat melaju kencang.",
    rec: "Opsional: Cocok untuk CPU 8+ thread dengan SSD NVMe.",
  },
  vrs_enabled: {
    title: "Variable-Rate Shading (VRS)",
    body: "0% turun kualitas — mengaktifkan VRS hardware RTX/RDNA2+ untuk memangkas ms pixel shader tanpa mengorbankan detail.",
    rec: "Direkomendasikan ON untuk GPU 6 GB.",
  },
  unlock_ultimate_edition: {
    title: "Ultimate Edition Upgrade (9PN4LLBR8RCH)",
    body: "Mengirim Store ID 9PN4LLBR8RCH lewat LARP_OWNED agar konten bonus Ultimate Edition aktif otomatis (status granted muncul di Console).",
    rec: "Opsional: Aktifkan di tab Add-ons sesuai kebutuhan.",
  },
  unlock_vice_pack: {
    title: "Vintage Vice City Pack (9PLVSSH8849X)",
    body: "Mengirim Store ID 9PLVSSH8849X lewat LARP_OWNED agar item, outfit & mobil bonus Vintage Vice City Pack aktif otomatis (status granted muncul di Console).",
    rec: "Opsional: Aktifkan di tab Add-ons sesuai kebutuhan.",
  },
  optimize_6gb_vram: {
    title: "Optimasi 6 GB VRAM",
    body: "Mengaktifkan pemangkasan RT Tier-A agar VRAM tidak meluap di GPU 6 GB.",
    rec: "Rekomendasi: On untuk RTX 4050 (6 GB).",
  },
  ui_half_res: {
    title: "Target UI Half-Res",
    body: "Mengalokasikan target UI 1080p alih-alih 4K konsol (hemat ~420 MB VRAM). Matikan jika menu Pause glitch.",
    rec: "Rekomendasi: On (matikan jika UI bermasalah).",
  },
  shader_rt_profile: {
    title: "Profil Shader & RT",
    body: "Stock memakai RT bawaan; Balanced memakai optimasi Tier-A aman tanpa memangkas GI/LOD; Extreme memangkas beban RT & GI maksimal untuk FPS tertinggi (bisa memicu shimmer/kedip GI, daun, atau specular).",
    rec: "Rekomendasi: Balanced untuk 6 GB VRAM.",
  },
  vol_raymarch_low: {
    title: "Turunkan Volumetric Raymarch",
    body: "Meringankan beban kabut & awan volumetrik tanpa menurunkan visual secara mencolok.",
    rec: "Rekomendasi: On.",
  },
  alpha_trans_low: {
    title: "Turunkan Alpha Transmission",
    body: "Meringankan cahaya tembus dedaunan & kain agar FPS outdoor lebih mulus.",
    rec: "Rekomendasi: On.",
  },
  rt_fast_trace: {
    title: "RT Fast-Trace TLAS",
    body: "Mengoptimalkan traversal ray-tracing agar frame RT lebih cepat.",
    rec: "Rekomendasi: On.",
  },
  whiskey_low_ram_12gb: {
    title: "Mode Whiskey ≤12 GB RAM",
    body: "Membatasi worker compile, memangkas DXCache NVIDIA, dan membatasi DirectStorage staging ke 48 MB untuk laptop RAM 12 GB.",
    rec: "Rekomendasi: On untuk RAM ≤12 GB.",
  },
  inflate_cache_mb: {
    title: "Cache Aset UI (Fix Lag HP / Pause)",
    body: "Menyimpan aset UI zlib di RAM agar buka HP, Map, dan Pause Menu tidak lemot baca SSD.",
    rec: "Rekomendasi: 64 MB pada RAM 12 GB.",
  },
  kept_mips_mb: {
    title: "Batas VRAM Kept Mips",
    body: "Membatasi porsi VRAM untuk cache mip tekstur agar GPU tetap lega.",
    rec: "Rekomendasi: 128 MB pada 6 GB VRAM.",
  },
  xma_audio_buffer_ms: {
    title: "Buffer Audio XMA",
    body: "Mengatur jendela decode-ahead audio XMA. Default 60 ms berjalan di P-core dengan Windows Pro Audio (MMCSS); naikkan ke 100 ms di CPU 4-6 core lawas jika suara NPC/radio masih brebet.",
    rec: "Rekomendasi: 60 ms.",
  },
  stream_budget: {
    title: "Batas Stream Pool",
    body: "Mengatur target kategori streaming (MB) tanpa memotong total pool bawaan sehingga animasi dan aset penting tidak pernah gagal dimuat.",
    rec: "Rekomendasi: Auto (Smart Category Scaling).",
  },
  card_budget: {
    title: "Batas VRAM Kartu Grafis",
    body: "Menentukan batas VRAM (--card-budget) yang dipakai engine untuk trimming mip tekstur dan eviksi memori.",
    rec: "Rekomendasi: Auto (mengikuti budget DXGI asli GPU).",
  },
  nvapi_cvv: {
    title: "NVAPI CPU-Visible VRAM (CVV)",
    body: "Fallback opsional NVIDIA NVAPI CPU-Visible VRAM untuk Resizable BAR / BAR1 >256 MiB saat D3D12 GPU_UPLOAD tidak tersedia (misal RTX 20 Turing atau Windows pra-24H2). Aktif di launch berikutnya.",
    rec: "Rekomendasi: Off secara default (biarkan mati di Windows 11 24H2+ RTX 40/50).",
  },
  force_af: {
    title: "Paksa Anisotropic Filtering",
    body: "Membuat tekstur jalanan dan lantai dari sudut miring jauh lebih tajam.",
    rec: "Rekomendasi: 16× (hampir nol beban FPS).",
  },
  game_locale: {
    title: "Bahasa Subtitle & UI Game",
    body: "Mengganti GetUserDefaultLocaleName & GetUserDefaultGeoName (LARP_GAME_LOCALE) untuk 13 bahasa resmi. Memilih Bahasa Indonesia otomatis mengunduh, memverifikasi, dan memasang R709 (Sub by Arie Azhari) di background; mengganti ke bahasa lain otomatis memulihkan file asli.",
    rec: "Rekomendasi: Auto, salah satu dari 13 bahasa resmi, atau Bahasa Indonesia (100% otomatis).",
  },
  no_tearing: {
    title: "Matikan DXGI Tearing",
    body: "Mematikan mode tearing jika layar berkedip/stutter saat jendela game aktif.",
    rec: "Rekomendasi: Off (nyalakan hanya jika layar berkedip).",
  },
  after_launch: {
    title: "Aksi Setelah Launch",
    body: "Memilih apakah Whiskey otomatis minimize ke taskbar, tetap terbuka, atau menutup saat game mulai.",
    rec: "Rekomendasi: Minimize.",
  },
  extra_switches: {
    title: "Switch Environment Tambahan",
    body: "Tambahkan variabel KEY=VALUE kustom (otomatis ditambah awalan LARP_ jika belum ada).",
    rec: "Kosongkan kecuali sedang menguji flag khusus.",
  },
  pf_drive: {
    title: "Drive Pagefile",
    body: "SSD internal tempat Windows menyimpan pagefile.sys. Drive USB eksternal otomatis disembunyikan karena Windows tidak mendukung pagefile stabil di USB.",
    rec: "Rekomendasi: NVMe SSD internal dengan ruang kosong minimal 26+ GB.",
  },
  pf_size: {
    title: "Ukuran Pagefile",
    body: "Besarnya virtual memory di SSD untuk membantu RAM 12 GB agar bebas dari crash Out-of-Memory (0x8007000E).",
    rec: "Rekomendasi: 24 GB untuk PC RAM 12 GB.",
  },
};

const PHRASE_ID = {
  "Ready to launch": "Siap dijalankan",
  "Graphics Card": "Kartu Grafis",
  "System Memory": "Memori Sistem (RAM)",
  "Pagefile": "Pagefile",
  "Shader Cache": "Shader Cache",
  "Quick Launch Options": "Opsi Launch Cepat",
  "Memory & Session Guards": "Pelindung Memori & Sesi",
  "Console Profile": "Profil Konsol",
  "Resolution": "Resolusi",
  "Frame Rate Cap": "Batas FPS",
  "After Launch": "Setelah Launch",
  "Minimize": "Perkecil",
  "Keep Open": "Tetap Buka",
  "Close": "Tutup",
  "6 GB VRAM Optimization": "Optimasi 6 GB VRAM",
  "Whiskey ≤12 GB RAM Mode": "Mode Whiskey ≤12 GB RAM",
  "Skip Intro Logos": "Lewati Logo Intro",
  "Trim Background RAM": "Bersihkan RAM Latar",
  "Refresh Status": "Segarkan Status",
  "System Check": "Pemeriksaan Sistem",
  "What on this PC can slow the game down or cause crashes, and 1-click fixes.": "Cek kondisi PC yang bisa bikin lag/crash, lengkap dengan perbaikan 1-klik.",
  "Check Again": "Cek Ulang",
  "Apply Recommended": "Terapkan Rekomendasi",
  "Graphics": "Grafis",
  "Upscaling & Frame Gen": "Upscaling & Frame Gen",
  "Upscaling & Frame Generation": "Upscaling & Frame Generation",
  "Controls": "Kontrol",
  "Game & Folders": "Game & Folder",
  "Whiskey Tuning": "Tuning Whiskey",
  "Advanced": "Lanjutan",
  "Untested": "Untested",
  "Untested Engine Settings": "Pengaturan Engine Untested",
  "Reset Tab": "Reset Tab",
  "Reset All to Default": "Reset Semua ke Default",
  "Display & Output": "Layar & Output",
  "Display Mode": "Mode Tampilan",
  "Borderless": "Borderless",
  "Windowed": "Windowed",
  "Stretch to Fill Window": "Regangkan Penuh Layar",
  "HDR10 Output": "Output HDR10",
  "HDR Paper White (nits)": "HDR Paper White (nits)",
  "Texture Detail": "Detail Tekstur",
  "Motion Blur": "Motion Blur",
  "Motion Blur Limit": "Batas Motion Blur",
  "Motion Blur Scale": "Kekuatan Motion Blur",
  "Exposure (EV)": "Eksposur (EV)",
  "Gamma": "Gamma",
  "Sync Interval (VSync)": "Sync Interval (VSync)",
  "F10 Menu Style": "Gaya Menu F10",
  "Compact Panel Detail (F9)": "Detail Panel Ringkas (F9)",
  "Title Render Scale (Upscaler Off)": "Skala Render Bawaan (Upscaler Off)",
  "Keyboard Driving": "Menyetir Keyboard",
  "Card VRAM Budget": "Batas VRAM Kartu Grafis",
  "HUD & Performance Overlay": "HUD & Panel Performa",
  "HUD Placement": "Posisi HUD",
  "HUD Scale": "Skala HUD",
  "Performance Panel (F9)": "Panel Performa (F9)",
  "Panel Corner": "Sudut Panel",
  "Panel Size": "Ukuran Panel",
  "Panel Opacity": "Transparansi Panel",
  "Panel Theme": "Tema Panel",
  "In-Game Advisor Hints": "Peringatan Advisor In-Game",
  "Super Resolution": "Super Resolution",
  "Frame Generation & Latency": "Frame Generation & Latensi",
  "Upscaler": "Upscaler",
  "Upscaler Quality / Scale": "Kualitas / Skala Upscaler",
  "DLSS Model Preset": "Preset Model DLSS",
  "Sharpening": "Penajaman",
  "Frame Generation": "Frame Generation",
  "Frame Generator": "Mesin Frame Generator",
  "Frame Gen Backend": "Backend Frame Gen",
  "NVIDIA Reflex": "NVIDIA Reflex",
  "Input & Mouse": "Input & Mouse",
  "DualSense Controller": "Kontroler DualSense",
  "Input Mode": "Mode Kontrol",
  "Button Prompts": "Ikon Tombol",
  "Mouse Sensitivity": "Sensitivitas Mouse",
  "Vehicle Camera Auto-Center": "Auto-Center Kamera Mobil",
  "Invert Mouse Y-Axis": "Balik Sumbu Y Mouse",
  "Invert Scroll Wheel": "Balik Scroll Mouse",
  "Hide Mouse Cursor on Gamepad": "Sembunyikan Kursor saat Pakai Stik",
  "Trigger Resistance": "Kekuatan Trigger",
  "Lightbar Color": "Warna Lightbar",
  "Haptics Audio Gain": "Gain Audio Haptics",
  "Game Options": "Opsi Game",
  "Game Folder": "Folder Game",
  "First-Person Camera (F7)": "Kamera Orang Pertama (F7)",
  "Built-In Trainer & Hidden Menus (F10)": "Trainer Bawaan & Menu F10",
  "Dynamic Weather Fix": "Fix Cuaca Dinamis",
  "Free-Roam Rain Fix": "Fix Hujan Free-Roam",
  "Overlay Language": "Bahasa Overlay In-Game",
  "Check for Updates at Startup": "Cek Update saat Startup",
  "Folders & Shader Cache": "Folder & Shader Cache",
  "Whiskey Runtime Folder": "Folder Runtime Whiskey",
  "Shader Cache Folder": "Folder Shader Cache",
  "Data & Saves Folder": "Folder Data & Simpanan",
  "Streamline Folder": "Folder Streamline",
  "Custom Controls File (controls.ini)": "File Kontrol Kustom (controls.ini)",
  "Change…": "Ubah…",
  "Open Cache Folder": "Buka Folder Cache",
  "Clean Temporary Cache": "Bersihkan Cache Sementara",
  "Check for Updates": "Cek Update",
  "VRAM & Shader / RT Profile": "Profil VRAM & Shader / RT",
  "Memory & Streaming Budgets": "Batas Memori & Streaming",
  "UI Half-Res Targets": "Target UI Half-Res",
  "Shader & RT Profile": "Profil Shader & RT",
  "Lower Volumetric Raymarch": "Turunkan Volumetric Raymarch",
  "Lower Alpha Transmission": "Turunkan Alpha Transmission",
  "RT Fast-Trace TLAS": "RT Fast-Trace TLAS",
  "UI Asset Cache (Phone / Pause Fix)": "Cache Aset UI (Fix HP / Pause)",
  "Kept Mips VRAM Cap": "Batas VRAM Kept Mips",
  "Stream Pool Budget": "Batas Stream Pool",
  "Pin High-Perf GPU": "Kunci GPU Performa Tinggi",
  "Force Anisotropic Filtering": "Paksa Anisotropic Filtering",
  "Disable DXGI Tearing": "Matikan DXGI Tearing",
  "After Launch Behavior": "Aksi Setelah Launch",
  "Extra Environment Switches (one KEY=VALUE per line)": "Switch Environment Tambahan (satu KEY=VALUE per baris)",
  "Saves": "Simpanan",
  "Open Saves Folder": "Buka Folder Simpanan",
  "Backup Saves": "Backup Simpanan",
  "Import Saves…": "Import Simpanan…",
  "Console": "Konsol",
  "Open Logs Folder": "Buka Folder Log",
  "Save Logs": "Simpan Log",
  "All": "Semua",
  "Warnings": "Peringatan",
  "Errors": "Error",
  "Auto-scroll": "Gulir Otomatis",
  "Refresh": "Segarkan",
  "Appearance": "Tampilan",
  "Customize Whiskey's theme, accent palette, corner geometry, density, and typography.": "Atur tema, warna aksen, kelengkungan sudut, kepadatan UI, dan ukuran teks Whiskey.",
  "Reset Defaults": "Reset Bawaan",
  "Theme & Accent": "Tema & Aksen",
  "Surface Theme": "Tema Permukaan",
  "Accent Color": "Warna Aksen",
  "Geometry & Layout": "Bentuk & Tata Letak",
  "Corner Style": "Gaya Sudut",
  "UI Density": "Kepadatan UI",
  "Text Size": "Ukuran Teks",
  "Ambient Surface Depth": "Kedalaman Permukaan",
  "Quality & Lighting": "Kualitas & Pencahayaan",
  "Shadows & Ray Tracing": "Bayangan & Ray Tracing",
  "Textures, LOD & Streaming": "Tekstur, LOD & Streaming",
  "Water & Volumetrics": "Air & Volumetrik",
  "Windows Pagefile Manager": "Pengelola Pagefile Windows",
  "Pagefile Drive": "Drive Pagefile",
  "Pagefile Size": "Ukuran Pagefile",
  "Apply Pagefile (Admin)": "Terapkan Pagefile (Admin)",
  "Open Virtual Memory": "Buka Virtual Memory",
};

function translateTextNode(el, lang) {
  // Translate only the direct text node(s) so child icons/(i) buttons stay intact
  for (const node of el.childNodes) {
    if (node.nodeType === Node.TEXT_NODE) {
      const raw = node.nodeValue;
      const trimmed = raw.trim();
      if (!trimmed) continue;
      if (!node._enOrig) node._enOrig = trimmed;
      const en = node._enOrig;
      const next = lang === "id" ? (PHRASE_ID[en] || en) : en;
      if (trimmed !== next) {
        node.nodeValue = raw.replace(trimmed, next);
      }
    }
  }
}

function applyUiLanguage() {
  const lang = cfg.ui_lang === "id" ? "id" : "en";
  document.querySelectorAll("#lang-pill .lang-btn").forEach((b) => {
    b.classList.toggle("active", b.dataset.lang === lang);
  });

  const navMap = {
    play: "nav_play",
    system: "nav_system",
    settings: "nav_settings",
    addons: "nav_addons",
    saves: "nav_saves",
    console: "nav_console",
    appearance: "nav_appearance",
  };
  document.querySelectorAll(".nav-item").forEach((item) => {
    const lbl = item.querySelector(".nav-label");
    if (lbl && navMap[item.dataset.tab]) lbl.textContent = t(navMap[item.dataset.tab]);
  });

  const setTxt = (sel, key) => {
    const el = document.querySelector(sel);
    if (el) el.textContent = t(key);
  };
  setTxt("#btn-check-update span", "check_update");
  setTxt("#btn-prepare-shaders span", "prepare_shaders");
  setTxt("#btn-play span", "play_btn");
  setTxt("#btn-stop span", "stop_btn");
  setTxt("#btn-add-custom-addon", "add_custom_addon");
  setTxt("#sp-title", "preparing_shaders");
  setTxt("#sp-sub", "preparing_sub");

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });

  // Translate all headings, labels, subtabs, buttons, and metrics across the entire UI
  document.querySelectorAll("h1, h2, .subtitle, .metric-label, .field-label, .subtab span, .btn, .seg-btn, .inline-switch span").forEach((el) => {
    if (el.closest("#lang-pill") || el.classList.contains("info-btn") || el.hasAttribute("data-i18n")) return;
    translateTextNode(el, lang);
  });

  const utSearch = document.getElementById("untested-search");
  if (utSearch) {
    utSearch.placeholder = lang === "id" ? "Cari pengaturan untested…" : "Filter settings…";
  }
}

// ---------------- Custom Interactive Whiskey Dropdowns ----------------
let openDropdownMenu = null;
let openDropdownWrap = null;

function closeActiveDropdown() {
  if (openDropdownMenu) {
    openDropdownMenu.remove();
    openDropdownMenu = null;
  }
  if (openDropdownWrap) {
    openDropdownWrap.classList.remove("open");
    openDropdownWrap = null;
  }
}

function syncCustomDropdowns() {
  document.querySelectorAll("select.select-input").forEach((sel) => {
    const wrap = sel._whiskeyDd;
    if (!wrap) return;
    const opt = sel.options[sel.selectedIndex];
    const lbl = wrap.querySelector(".w-dd-label");
    if (lbl) lbl.textContent = opt ? opt.textContent : sel.value;
  });
}

function upgradeAllSelects() {
  document.querySelectorAll("select.select-input").forEach((sel) => {
    if (sel._whiskeyDd) return;
    sel.classList.add("w-native-hidden");

    const wrap = document.createElement("div");
    wrap.className = "w-dd";
    const trig = document.createElement("button");
    trig.type = "button";
    trig.className = "w-dd-trigger";
    trig.innerHTML = `<span class="w-dd-label"></span><svg class="w-dd-chev" viewBox="0 0 20 20" fill="none"><path d="M5.5 7.5 10 12l4.5-4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    wrap.appendChild(trig);
    sel.insertAdjacentElement("afterend", wrap);
    sel._whiskeyDd = wrap;

    trig.addEventListener("click", (e) => {
      e.stopPropagation();
      const wasOpen = openDropdownWrap === wrap;
      closeActiveDropdown();
      if (wasOpen) return;

      wrap.classList.add("open");
      openDropdownWrap = wrap;

      const menu = document.createElement("div");
      menu.className = "w-dd-menu";
      const rect = trig.getBoundingClientRect();
      menu.style.width = `${Math.max(rect.width, 210)}px`;

      Array.from(sel.options).forEach((opt) => {
        const item = document.createElement("button");
        item.type = "button";
        item.className = "w-dd-item" + (opt.value === sel.value ? " selected" : "");
        item.innerHTML = `<span>${opt.textContent}</span><svg class="w-dd-check" viewBox="0 0 18 18" fill="none"><path d="M3.8 9.4 7.2 12.8 14.2 5.4" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
        item.addEventListener("click", (ev) => {
          ev.stopPropagation();
          sel.value = opt.value;
          sel.dispatchEvent(new Event("change", { bubbles: true }));
          syncCustomDropdowns();
          closeActiveDropdown();
        });
        menu.appendChild(item);
      });

      document.body.appendChild(menu);
      const mh = Math.min(menu.scrollHeight + 12, 260);
      let top = rect.bottom + 6;
      if (top + mh > window.innerHeight - 12) {
        top = Math.max(12, rect.top - mh - 6);
      }
      let left = rect.left;
      if (left + rect.width > window.innerWidth - 12) {
        left = Math.max(12, window.innerWidth - rect.width - 12);
      }
      menu.style.top = `${top}px`;
      menu.style.left = `${left}px`;
      openDropdownMenu = menu;
    });
  });
  syncCustomDropdowns();
}

function updateHeroPills() {
  document.getElementById("pill-console").textContent = cfg.console === "series-s" ? "Series S" : "Series X";
  document.getElementById("pill-res").textContent = cfg.resolution || "1920x1080";
  const up = (cfg.upscaler || "dlss").toUpperCase();
  const fg = cfg.frame_gen && cfg.frame_gen !== "off" ? ` · ${cfg.frame_gen} FG` : "";
  document.getElementById("pill-upscaler").textContent = `${up}${fg}`;
}

async function persistConfig() {
  cfg.has_configured = true;
  if (!invoke) return;
  await invoke("save_config", { cfg });
  updateHeroPills();
}

// ---------------- Tabs & Sub-tabs ----------------
function switchTab(tabId) {
  document.querySelectorAll(".nav-item").forEach((b) => b.classList.toggle("active", b.dataset.tab === tabId));
  document.querySelectorAll(".tab-panel").forEach((p) => p.classList.toggle("active", p.id === `tab-${tabId}`));
  document.getElementById("settings-subtabs").hidden = tabId !== "settings";
  if (tabId !== "settings" && typeof closeChangedSheet === "function") {
    closeChangedSheet();
  }

  if (tabId === "console") {
    reloadLog(true);
  }
  if (tabId === "addons") refreshAddons();
  if (tabId === "saves") refreshSaves();
  if (tabId === "system") refreshSystemInfo();
}

function switchSubtab(subId) {
  document.querySelectorAll(".subtab").forEach((b) => b.classList.toggle("active", b.dataset.subtab === subId));
  document.querySelectorAll(".subtab-panel").forEach((p) => p.classList.toggle("active", p.id === `subtab-${subId}`));
  if (subId === "untested") loadUntestedSettings();
}

// ---------------- Untested settings.ini Builder ----------------
const Q_LEVELS = ["default", "low", "medium", "high", "ultra"];
const OFF_ON = ["default", "off", "on"];
const DIST_STD = ["default", "0.25", "0.5", "0.75", "1", "1.5", "2", "4"];

const UNTESTED_GROUPS = [
  {
    title: "Quality & Lighting",
    items: [
      { key: "global_illumination_quality", label: "Global Illumination", vals: Q_LEVELS, desc: "Quality of global illumination bounce lighting." },
      { key: "lighting_quality", label: "Lighting Quality", vals: Q_LEVELS, desc: "General scene lighting precision." },
      { key: "reflection_quality", label: "Reflection Quality", vals: Q_LEVELS, desc: "Quality of world reflections." },
      { key: "mirror_quality", label: "Mirror Quality", vals: Q_LEVELS, desc: "Quality of mirror reflections." },
      { key: "particle_quality", label: "Particle Quality", vals: Q_LEVELS, desc: "Density and lighting of particles." },
      { key: "subsurface_scatter_quality", label: "Subsurface Scattering", vals: Q_LEVELS, desc: "Skin and translucent surface shading." },
      { key: "tessellation", label: "Tessellation", vals: Q_LEVELS, desc: "Surface geometric tessellation level." },
      { key: "alpha_transmission", label: "Alpha Transmission", vals: Q_LEVELS, desc: "Light through thin surfaces (leaves, cloth)." },
      { key: "bvh_quality", label: "RT BVH Structure", vals: Q_LEVELS, desc: "Ray-tracing acceleration structure quality." },
      { key: "decal_quality", label: "Decal Quality", vals: Q_LEVELS, desc: "Surface decals detail." },
      { key: "deepsurface_quality", label: "Deep Surface", vals: Q_LEVELS, desc: "Deformable sand, mud, and snow quality." },
      { key: "fur_display_quality", label: "Fur Quality", vals: Q_LEVELS, desc: "Fur rendering detail." },
      { key: "hair_gpu_memory_budget", label: "Hair GPU Memory", vals: Q_LEVELS, desc: "VRAM budget allocated to hair." },
      { key: "hair_simulation_quality", label: "Hair Simulation", vals: Q_LEVELS, desc: "Hair physics simulation quality." },
      { key: "pom_quality", label: "Parallax Occlusion", vals: Q_LEVELS, desc: "Parallax occlusion mapping detail." },
      { key: "ssro_sample_count", label: "SSRO Samples", vals: ["default", "1", "2", "4", "8"], desc: "Screen-space reflection & occlusion samples." },
      { key: "tree_quality", label: "Tree Quality", vals: Q_LEVELS, desc: "Foliage and tree mesh detail." },
      { key: "tree_tessellation_enabled", label: "Tree Tessellation", vals: OFF_ON, desc: "Geometric tessellation on tree trunks." },
      { key: "imposter_quality", label: "Imposter Quality", vals: Q_LEVELS, desc: "Distant flat stand-in object quality." },
      { key: "damage_models_enabled", label: "Damage Models", vals: OFF_ON, desc: "Vehicle and object deformation models." },
      { key: "vrs_enabled", label: "Variable-Rate Shading", vals: OFF_ON, desc: "Enables VRS shading optimization." },
      { key: "async_compute_enabled", label: "Async Compute", vals: OFF_ON, desc: "Allows title work on async compute queue." },
      { key: "transfer_queues_enabled", label: "Transfer Queues", vals: OFF_ON, desc: "Allows title copy/transfer queues." },
      { key: "map_msaa", label: "Map MSAA", vals: OFF_ON, desc: "Multisampling on the in-game map." },
      { key: "timecycle_quality", label: "Time-of-Day Quality", vals: Q_LEVELS, desc: "Atmospheric timecycle effects quality." },
    ],
  },
  {
    title: "Shadows & Ray Tracing",
    items: [
      { key: "directional_shadow_quality", label: "Sun Shadow Quality", vals: Q_LEVELS, desc: "Quality of directional sun shadows." },
      { key: "local_shadow_quality", label: "Local Shadow Quality", vals: Q_LEVELS, desc: "Quality of local point/spot light shadows." },
      { key: "directional_screen_space_shadow_quality", label: "Sun Screen-Space Shadows", vals: ["default", "0", "1", "2", "3"], desc: "Screen-space contact shadows for the sun." },
      { key: "rt_directional_shadows", label: "RT Sun Shadows", vals: Q_LEVELS, desc: "Ray-traced directional sun shadows." },
      { key: "rt_local_shadows", label: "RT Local Shadows", vals: Q_LEVELS, desc: "Ray-traced local light shadows." },
      { key: "rt_lod_light_shadows", label: "RT Distant Light Shadows", vals: OFF_ON, desc: "Ray-traced shadows from distant lights." },
      { key: "rt_dynamic_shadows", label: "RT Dynamic Shadows", vals: OFF_ON, desc: "Ray-traced shadows of moving objects." },
      { key: "shadow_alpha_shadow_quality", label: "Alpha Shadow Quality", vals: Q_LEVELS, desc: "Shadows cast by transparent surfaces." },
      { key: "shadow_alpha_tinted_shadows", label: "Tinted Alpha Shadows", vals: OFF_ON, desc: "Colored shadows through translucent surfaces." },
      { key: "shadow_grass_shadows", label: "Grass Shadows", vals: Q_LEVELS, desc: "Shadows cast by grass blades." },
      { key: "shadow_long_shadows", label: "Long Shadows", vals: OFF_ON, desc: "Extended low-angle sun shadows." },
      { key: "shadow_particle_shadows", label: "Particle Shadows", vals: OFF_ON, desc: "Shadows cast by smoke and particles." },
      { key: "shadow_soft_shadows", label: "Soft Shadows", vals: Q_LEVELS, desc: "Shadow edge softening filter quality." },
      { key: "world_height_shadow_quality", label: "World Height Shadows", vals: ["default", "0", "1", "2", "3"], desc: "Terrain height-map shadow quality." },
    ],
  },
  {
    title: "Textures, LOD & Streaming",
    items: [
      { key: "grass_lod", label: "Grass Detail Distance", vals: DIST_STD, desc: "Distance scale of detailed grass." },
      { key: "lod_scale", label: "Object Detail Distance", vals: DIST_STD, desc: "Distance scale for high-detail objects." },
      { key: "small_cull_threshold", label: "Small Object Cull Size", vals: ["default", "0", "0.5", "1", "2", "4"], desc: "Size under which small objects are culled." },
      { key: "decoration_resolution_shift", label: "Decoration Texture Shift", vals: ["default", "0", "1", "2", "3"], desc: "Power-of-two downshift for decoration textures." },
      { key: "tex_lod_scale_global", label: "Texture Distance (All)", vals: DIST_STD, desc: "Global texture detail distance scale." },
      { key: "tex_lod_scale_buildings", label: "Texture Distance (Buildings)", vals: DIST_STD, desc: "Building texture detail distance." },
      { key: "tex_lod_scale_objects", label: "Texture Distance (Objects)", vals: DIST_STD, desc: "Prop and object texture detail distance." },
      { key: "tex_lod_scale_hd", label: "Texture Distance (HD Models)", vals: DIST_STD, desc: "High-detail model texture distance." },
      { key: "tex_lod_scale_lod", label: "Texture Distance (Distant)", vals: ["default", "0.5", "1", "1.5", "2", "3", "4", "8"], desc: "Distant model texture distance." },
      { key: "max_tex_upgrades_per_frame", label: "Texture Upgrades / Frame", vals: ["default", "1", "2", "5", "10", "20", "40"], desc: "Max mip upgrades per frame." },
      { key: "texture_streaming_quality", label: "Texture Streaming Quality", vals: Q_LEVELS, desc: "Overall texture streamer aggressiveness." },
      { key: "manual_mip_bias", label: "Texture Mip Bias", vals: ["default", "-2", "-1", "-0.5", "0", "0.5", "1"], desc: "Manual mip bias (negative sharper, positive softer)." },
      { key: "ped_max_texture_quality", label: "People Texture Limit", vals: Q_LEVELS, desc: "Max texture quality for characters." },
      { key: "ped_prop_max_texture_quality", label: "People Props Texture Limit", vals: Q_LEVELS, desc: "Max texture quality for character props." },
      { key: "vehicle_max_texture_quality", label: "Vehicle Texture Limit", vals: Q_LEVELS, desc: "Max texture quality for vehicles." },
      { key: "vehicle_lod_bias", label: "Vehicle LOD Bias", vals: ["default", "-1", "-0.5", "0", "0.5", "1"], desc: "Detail bias for vehicles." },
      { key: "vehicle_hd_count", label: "High-Detail Vehicles", vals: ["default", "0", "1", "2", "3", "4", "6", "8"], desc: "Max simultaneous HD vehicles." },
      { key: "weapon_max_texture_quality", label: "Weapon Texture Limit", vals: Q_LEVELS, desc: "Max texture quality for weapons." },
    ],
  },
  {
    title: "Water & Volumetrics",
    items: [
      { key: "volumetrics_quality", label: "Volumetrics Quality", vals: Q_LEVELS, desc: "Fog, clouds, and light shaft quality." },
      { key: "volumetrics_lighting_quality", label: "Volumetric Lighting", vals: Q_LEVELS, desc: "Lighting precision inside volumetric effects." },
      { key: "volumetrics_raymarch_resolution_unclamped", label: "Volumetric Full-Res Raymarch", vals: OFF_ON, desc: "Unclamped volumetric raymarching resolution." },
      { key: "water_quality", label: "Water Quality", vals: Q_LEVELS, desc: "Overall water rendering quality." },
      { key: "water_lighting_quality", label: "Water Lighting", vals: Q_LEVELS, desc: "Water shading and lighting precision." },
      { key: "water_reflection_res_x", label: "Water Reflection Width", vals: ["default", "256", "512", "1024", "2048"], desc: "Horizontal water reflection buffer size." },
      { key: "water_reflection_res_y", label: "Water Reflection Height", vals: ["default", "128", "256", "512", "1024"], desc: "Vertical water reflection buffer size." },
      { key: "water_reflection_ssr", label: "Water SSR", vals: OFF_ON, desc: "Screen-space reflections on water surfaces." },
      { key: "water_simulation_quality", label: "Water Simulation", vals: Q_LEVELS, desc: "Water physics simulation detail." },
      { key: "water_surface_wave_sim_quality", label: "Water Wave Simulation", vals: Q_LEVELS, desc: "Surface wave simulation quality." },
      { key: "water_tessellation_quality", label: "Water Tessellation", vals: Q_LEVELS, desc: "Water surface mesh tessellation." },
      { key: "lens_flares_screen_res_div_exponent", label: "Lens Flare Res Shift", vals: ["default", "0", "1", "2", "3", "4"], desc: "Power-of-two resolution divider for lens flares." },
    ],
  },
];

let untestedValues = {};
let untestedRendered = false;

function buildUntestedUI() {
  if (untestedRendered) return;
  const grid = document.getElementById("untested-grid");
  if (!grid) return;
  grid.innerHTML = "";

  for (const grp of UNTESTED_GROUPS) {
    const card = document.createElement("div");
    card.className = "card untested-group-card";
    card.innerHTML = `<h2>${grp.title}</h2>`;
    for (const item of grp.items) {
      INFO_DOCS[`ut_${item.key}`] = {
        title: item.label,
        body: item.desc,
        rec: `INI key: [untested] ${item.key} (default leaves title value unchanged)`,
      };
      const row = document.createElement("div");
      row.className = "form-row untested-row";
      row.dataset.search = `${item.label} ${item.key} ${grp.title}`.toLowerCase();
      const optsHtml = item.vals
        .map((v) => `<option value="${v}">${v === "default" ? "Default (Title)" : v}</option>`)
        .join("");
      row.innerHTML = `
        <label class="field-label">${item.label} <button type="button" class="info-btn" data-info="ut_${item.key}">i</button></label>
        <select class="select-input untested-sel" data-ut-key="${item.key}">${optsHtml}</select>
      `;
      card.appendChild(row);
    }
    grid.appendChild(card);
  }

  upgradeAllSelects();

  // Wire info buttons & change handlers for untested controls
  grid.querySelectorAll(".info-btn").forEach((btn) => {
    btn.addEventListener("mouseenter", () => { if (!pinnedInfoBtn) showInfoPopover(btn); });
    btn.addEventListener("mouseleave", hideInfoPopover);
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      if (pinnedInfoBtn === btn) {
        btn.classList.remove("active");
        pinnedInfoBtn = null;
        hideInfoPopover();
      } else {
        if (pinnedInfoBtn) pinnedInfoBtn.classList.remove("active");
        pinnedInfoBtn = btn;
        btn.classList.add("active");
        showInfoPopover(btn);
      }
    });
  });

  grid.querySelectorAll(".untested-sel").forEach((sel) => {
    sel.addEventListener("change", async () => {
      untestedValues[sel.dataset.utKey] = sel.value;
      const res = await invoke("save_untested_ini", {
        runtimeRoot: cfg.runtime_root,
        dataDir: cfg.data_dir || "",
        values: untestedValues,
      });
      if (!res.ok) showToast(res.message);
    });
  });

  const search = document.getElementById("untested-search");
  if (search) {
    search.addEventListener("input", () => {
      const q = search.value.trim().toLowerCase();
      grid.querySelectorAll(".untested-row").forEach((r) => {
        r.hidden = q.length > 0 && !r.dataset.search.includes(q);
      });
    });
  }

  const resetBtn = document.getElementById("btn-reset-untested");
  if (resetBtn) {
    resetBtn.addEventListener("click", async () => {
      for (const grp of UNTESTED_GROUPS) {
        for (const item of grp.items) {
          untestedValues[item.key] = "default";
        }
      }
      grid.querySelectorAll(".untested-sel").forEach((s) => { s.value = "default"; });
      syncCustomDropdowns();
      const res = await invoke("save_untested_ini", {
        runtimeRoot: cfg.runtime_root,
        dataDir: cfg.data_dir || "",
        values: untestedValues,
      });
      showToast(res.ok ? "Reset all [untested] settings to Default" : res.message);
    });
  }

  untestedRendered = true;
  applyUiLanguage();
}

async function loadUntestedSettings() {
  buildUntestedUI();
  if (!invoke) return;
  const loaded = await invoke("load_untested_ini", {
    runtimeRoot: cfg.runtime_root,
    dataDir: cfg.data_dir || "",
  });
  untestedValues = { ...loaded };
  document.querySelectorAll(".untested-sel").forEach((sel) => {
    const k = sel.dataset.utKey;
    sel.value = untestedValues[k] || "default";
  });
  syncCustomDropdowns();
}

// ---------------- System Info & Diagnostics ----------------
async function refreshSystemInfo() {
  if (!invoke) return;
  const info = await invoke("get_system_info", {
    gameDir: cfg.game_dir || "",
    runtimeRoot: cfg.runtime_root || "",
    cacheDir: cfg.cache_dir || "",
  });
  lastSysInfo = info;
  mfgInstalledKnown = !!info.mfg_installed;

  document.getElementById("brand-ver").textContent = `v${info.version}`;
  applyEditionAndLocks();
  document.getElementById("stat-gpu").textContent = `${info.gpu_name} (${info.gpu_vram_gb} GB)`;
  document.getElementById("stat-driver").textContent = `Driver ${info.gpu_driver}`;
  document.getElementById("stat-ram").textContent = `${info.ram_free_gb} / ${info.ram_total_gb} GB free`;
  const usedPct = info.ram_total_gb > 0 ? Math.min(100, Math.round(((info.ram_total_gb - info.ram_free_gb) / info.ram_total_gb) * 100)) : 0;
  document.getElementById("ram-fill").style.width = `${usedPct}%`;
  document.getElementById("stat-pf").textContent = `${info.pagefile_gb} GB`;
  document.getElementById("stat-commit").textContent = `${(info.ram_total_gb + info.pagefile_gb).toFixed(1)} GB commit`;
  document.getElementById("stat-cache").textContent = `${info.cache_size_mb} MB`;
  document.getElementById("stat-disk").textContent = `C: ${info.c_free_gb} GB · D: ${info.d_free_gb} GB`;

  // Log hardware & check summary into developer Console
  logEvent(
    "info",
    `System: ${info.gpu_name} (${info.gpu_vram_gb} GB VRAM, Driver ${info.gpu_driver}) | ${info.ram_total_gb} GB RAM + ${info.pagefile_gb} GB PF | ${info.cpu_threads}T`
  );
  for (const c of info.checks || []) {
    if (c.status === "problem") logEvent("error", `[Check] ${c.title}: ${c.detail}`);
    else if (c.status === "warn") logEvent("warn", `[Check] ${c.title}: ${c.detail}`);
  }

  const pfCheck = (info.checks || []).find((c) => c.id === "pagefile");
  const alertPf = document.getElementById("alert-pf");
  if (alertPf) {
    alertPf.hidden = !pfCheck || pfCheck.status === "ok";
    const pfDetailEl = document.getElementById("alert-pf-detail");
    if (pfDetailEl && pfCheck?.detail) pfDetailEl.textContent = pfCheck.detail;
  }
  if (info.running_from_zip && !sessionStorage.getItem("whiskey_zip_warned")) {
    sessionStorage.setItem("whiskey_zip_warned", "1");
    showToast(
      cfg.ui_lang === "id"
        ? "Whiskey dibuka langsung dari dalam ZIP! Extract All dulu ke folder SSD agar bin\\larp.exe & shader-replace terbaca."
        : "Whiskey is running from inside a ZIP archive! Extract All to an SSD folder first.",
      8000
    );
  }
  const heapCheck = (info.checks || []).find((c) => c.id === "shader_heap");
  if (heapCheck && heapCheck.status !== "ok" && !sessionStorage.getItem("whiskey_heap_prompted")) {
    sessionStorage.setItem("whiskey_heap_prompted", "1");
    showToast(
      cfg.ui_lang === "id"
        ? "Tip: Buka tab System → klik 'Set 1024 MiB' untuk NVIDIA 1 GB Shader Heap biar loading & FPS jauh lebih kenceng!"
        : "Tip: Open System tab → click 'Set 1024 MiB' for NVIDIA 1 GB Shader Heap to boost FPS & shader loading!",
      7000
    );
  }
  document.getElementById("hero-subtitle").textContent = info.game_found && info.larp_found
    ? `Tuned for ${info.gpu_vram_gb} GB VRAM & ${info.ram_total_gb} GB RAM · ${info.cpu_threads} Threads`
    : "Check Game & Folders to verify game_scarlett_master.exe and bin\\larp.exe";

  document.getElementById("bottom-hint").textContent =
    `${info.gpu_name} (${info.gpu_vram_gb} GB) · ${info.ram_total_gb} GB RAM + ${info.pagefile_gb} GB Pagefile`;

  document.getElementById("btn-stop").hidden = !info.game_running;
  document.getElementById("btn-play").hidden = info.game_running;

  const badge = document.getElementById("badge-system");
  badge.hidden = info.issues_count === 0;
  badge.textContent = `${info.issues_count} to fix`;

  // System tab details
  document.getElementById("sys-issues-title").textContent =
    info.issues_count === 0 ? "All checks passed — ready to play" : `${info.issues_count} item${info.issues_count > 1 ? "s" : ""} recommended to fix`;

  document.getElementById("sys-spec-grid").innerHTML = `
    <div class="sys-spec-box"><span>GPU</span><strong>${info.gpu_name} (${info.gpu_vram_gb} GB)</strong></div>
    <div class="sys-spec-box"><span>Driver</span><strong>${info.gpu_driver}</strong></div>
    <div class="sys-spec-box"><span>Memory</span><strong>${info.ram_total_gb} GB RAM + ${info.pagefile_gb} GB PF</strong></div>
    <div class="sys-spec-box"><span>Free Space</span><strong>C: ${info.c_free_gb} GB · D: ${info.d_free_gb} GB</strong></div>
  `;

  const list = document.getElementById("sys-checks-list");
  list.innerHTML = "";
  for (const item of info.checks) {
    const row = document.createElement("div");
    row.className = "check-item";
    row.innerHTML = `
      <div class="check-left">
        <span class="check-dot ${item.status}"></span>
        <div>
          <div class="check-title-row">
            <strong>${item.title}</strong>
            <span class="check-tag ${item.status}">${item.status === "ok" ? "OK" : item.status === "warn" ? "Warning" : "Problem"}</span>
          </div>
          <div class="check-detail">${item.detail}</div>
        </div>
      </div>
      ${item.fix_action ? `<button class="btn btn-soft" data-fix="${item.fix_action}">${item.fix_label}</button>` : ""}
    `;
    list.appendChild(row);
  }

  list.querySelectorAll("button[data-fix]").forEach((btn) => {
    btn.addEventListener("click", () => runSystemFix(btn.dataset.fix));
  });

  await refreshFixedDrives();
  renderPlayRecommendation(info);
}

function computeRecommendedProfile(info) {
  const edition = (info?.edition || "nvidia").toLowerCase();
  const vram = Number(info?.gpu_vram_gb || 6);
  const ram = Number(info?.ram_total_gb || 12);
  const threads = Number(info?.cpu_threads || 8);
  const isAmdEdition = edition === "amd";
  const isNvidia = !isAmdEdition && (
    (info?.gpu_name || "").toLowerCase().includes("nvidia") ||
    (info?.gpu_name || "").toLowerCase().includes("rtx") ||
    (info?.gpu_name || "").toLowerCase().includes("gtx")
  );
  const isLowRam = ram <= 13;
  const pipeWorkers = isLowRam ? "4" : (threads >= 12 ? "6" : "4");
  const dsCache = "8";

  if (vram <= 6.5) {
    return {
      tier: `${isNvidia ? "NVIDIA" : "AMD"} 6 GB VRAM · ${ram} GB RAM · ${threads}T`,
      patch: {
        console: "series-s",
        resolution: "1920x1080",
        fps_cap: "30",
        upscaler: isNvidia ? "dlss" : "fsr",
        upscaler_scale: "0.58",
        dlss_preset: "K",
        sharpening: "0.5",
        frame_gen: isNvidia ? "2x" : "off",
        frame_generator: isNvidia ? "dlss" : "fsr",
        fg_backend: "ngx",
        reflex: isNvidia ? "on" : "off",
        frame_warp: false,
        frame_warp_edge_pad: "auto",
        texture_detail: "1 level down",
        crowd_density: "65%",
        traffic_density: "65%",
        motion_blur: "off",
        optimize_6gb_vram: true,
        ui_half_res: true,
        whiskey_low_ram_12gb: isLowRam,
        shader_rt_profile: "balanced",
        vol_raymarch_low: true,
        alpha_trans_low: true,
        rt_fast_trace: true,
        amd_rt_min_preset: isAmdEdition,
        keep_drawn_pipelines: true,
        anti_freeze_wait: true,
        streamline_vram_guard: true,
        async_heap_reap: true,
        dstorage_burst: true,
        inflate_cache_mb: isLowRam ? "64" : "192",
        kept_mips_mb: "128",
        stream_budget: "Auto",
        dstorage_cache_gb: dsCache,
        pipeline_workers: pipeWorkers,
        xma_audio_buffer_ms: "60",
        controls_mode: "auto",
        prompts: "auto",
      },
      summaryEn: `Series S · 1080p · ${isNvidia ? "DLSS K Balanced · Smart Category Pool" : "FSR 3.1 Balanced · AMD RT Min"} · 128 MB Kept Mips · ${isLowRam ? "≤12 GB RAM Mode" : "16+ GB RAM"}`,
      summaryId: `Series S · 1080p · ${isNvidia ? "DLSS K Balanced · Smart Category Pool" : "FSR 3.1 Balanced · AMD RT Min"} · Kept Mips 128 MB · ${isLowRam ? "Mode RAM ≤12 GB" : "RAM 16+ GB"}`,
    };
  }
  if (vram <= 9) {
    return {
      tier: `${isNvidia ? "NVIDIA" : "AMD"} 8 GB VRAM · ${ram} GB RAM · ${threads}T`,
      patch: {
        console: "series-s",
        resolution: "1920x1080",
        fps_cap: "40",
        upscaler: isNvidia ? "dlss" : "fsr",
        upscaler_scale: "0.58",
        dlss_preset: "K",
        sharpening: "0.3",
        frame_gen: isNvidia ? "2x" : "off",
        frame_generator: isNvidia ? "dlss" : "fsr",
        fg_backend: "ngx",
        reflex: isNvidia ? "on" : "off",
        frame_warp: false,
        texture_detail: "full",
        motion_blur: "off",
        optimize_6gb_vram: false,
        ui_half_res: false,
        whiskey_low_ram_12gb: isLowRam,
        shader_rt_profile: "balanced",
        vol_raymarch_low: false,
        alpha_trans_low: false,
        rt_fast_trace: true,
        amd_rt_min_preset: isAmdEdition,
        keep_drawn_pipelines: true,
        anti_freeze_wait: true,
        streamline_vram_guard: false,
        async_heap_reap: true,
        dstorage_burst: true,
        inflate_cache_mb: isLowRam ? "128" : "192",
        kept_mips_mb: "256",
        stream_budget: "Auto",
        dstorage_cache_gb: dsCache,
        pipeline_workers: pipeWorkers,
        controls_mode: "auto",
        prompts: "auto",
      },
      summaryEn: `Series S · 1080p · ${isNvidia ? "DLSS K Balanced · 2x FG" : "FSR 3.1 Balanced · AMD RT Min"} · Full Textures · ${threads}T Optimized`,
      summaryId: `Series S · 1080p · ${isNvidia ? "DLSS K Balanced · 2x FG" : "FSR 3.1 Balanced · AMD RT Min"} · Tekstur Full · Optimal ${threads}T`,
    };
  }
  return {
    tier: `${isNvidia ? "NVIDIA" : "AMD"} ${Math.round(vram)} GB VRAM · ${ram} GB RAM · ${threads}T`,
    patch: {
      console: "series-x",
      resolution: vram >= 15 ? "2560x1440" : "1920x1080",
      fps_cap: "60",
      upscaler: isNvidia ? "dlss" : "fsr",
      upscaler_scale: "0.667",
      dlss_preset: "K",
      sharpening: "0.3",
      frame_gen: isNvidia ? "2x" : "off",
      frame_generator: isNvidia ? "dlss" : "fsr",
      fg_backend: "ngx",
      reflex: isNvidia ? "on" : "off",
      frame_warp: false,
      texture_detail: "full",
      motion_blur: "off",
      optimize_6gb_vram: false,
      ui_half_res: false,
      whiskey_low_ram_12gb: isLowRam,
      shader_rt_profile: "stock",
      vol_raymarch_low: false,
      alpha_trans_low: false,
      rt_fast_trace: false,
      amd_rt_min_preset: isAmdEdition,
      keep_drawn_pipelines: true,
      anti_freeze_wait: true,
      streamline_vram_guard: false,
      async_heap_reap: true,
      dstorage_burst: true,
      inflate_cache_mb: "192",
      kept_mips_mb: "256",
      stream_budget: "Auto",
      dstorage_cache_gb: "8",
      pipeline_workers: pipeWorkers,
      controls_mode: "auto",
      prompts: "auto",
    },
    summaryEn: `Series X · ${vram >= 15 ? "1440p" : "1080p"} · ${isNvidia ? "DLSS K Quality · 2x FG" : "FSR 3.1 Quality · AMD RT Min"} · Full Textures`,
    summaryId: `Series X · ${vram >= 15 ? "1440p" : "1080p"} · ${isNvidia ? "DLSS K Quality · 2x FG" : "FSR 3.1 Quality · AMD RT Min"} · Tekstur Full`,
  };
}

function renderPlayRecommendation(info) {
  const banner = document.getElementById("play-rec-banner");
  const titleEl = document.getElementById("play-rec-title");
  const tierEl = document.getElementById("play-rec-tier");
  const descEl = document.getElementById("play-rec-desc");
  const btnEl = document.getElementById("btn-play-apply-rec");
  if (!banner || !titleEl || !descEl || !btnEl || !info) return;

  // Only show recommendation banner for first-time users who haven't configured Whiskey yet
  if (cfg.has_configured) {
    banner.hidden = true;
    return;
  }
  banner.hidden = false;

  const rec = computeRecommendedProfile(info);
  const isId = cfg.ui_lang === "id";
  const shortGpu = (info.gpu_name || "Your GPU").replace("NVIDIA GeForce ", "");
  titleEl.textContent = isId
    ? `Rekomendasi untuk ${shortGpu} (${info.gpu_vram_gb} GB) · ${info.ram_total_gb} GB RAM`
    : `Recommended for ${shortGpu} (${info.gpu_vram_gb} GB) · ${info.ram_total_gb} GB RAM`;
  if (tierEl) tierEl.textContent = rec.tier;
  descEl.textContent = isId ? rec.summaryId : rec.summaryEn;
  btnEl.textContent = isId ? "Terapkan Rekomendasi" : "Apply Recommended";
  btnEl.classList.remove("applied");
}

async function applyPlayRecommended() {
  if (!lastSysInfo) return;
  const rec = computeRecommendedProfile(lastSysInfo);
  Object.assign(cfg, rec.patch, { has_configured: true });
  populateForm();
  await persistConfig();
  const btnEl = document.getElementById("btn-play-apply-rec");
  const banner = document.getElementById("play-rec-banner");
  const isId = cfg.ui_lang === "id";
  if (btnEl) {
    btnEl.classList.add("applied");
    btnEl.textContent = isId ? "Diterapkan ✓" : "Applied ✓";
  }
  showToast(isId ? `Rekomendasi (${rec.tier}) diterapkan!` : `Recommended settings (${rec.tier}) applied!`);
  setTimeout(() => {
    if (banner) banner.hidden = true;
  }, 1600);
}

async function runBootSplash() {
  const splash = document.getElementById("boot-splash");
  const shell = document.querySelector(".app-shell");
  const brandMark = document.querySelector(".brand-mark");
  const logoWrap = document.getElementById("splash-logo-wrap");
  const stepEl = document.getElementById("splash-step");
  const barEl = document.getElementById("splash-progress-fill");
  const titleEl = document.getElementById("splash-title");
  const skipEl = document.getElementById("splash-skip-hint");
  if (!splash || !shell || !logoWrap) return;

  const isId = cfg.ui_lang === "id";
  if (titleEl) titleEl.textContent = isId ? "Selamat Datang di Whiskey" : "Welcome to Whiskey";
  if (skipEl) skipEl.textContent = isId ? "Klik di mana saja untuk lewati" : "Click anywhere to skip";

  shell.classList.add("splash-revealing");
  if (brandMark) brandMark.classList.add("morph-hidden");

  let skipped = false;
  const finishMorph = () => {
    if (splash.dataset.morphed === "1") return;
    splash.dataset.morphed = "1";

    // Measure exact distance from splash center logo to top-left sidebar logo
    const src = logoWrap.getBoundingClientRect();
    const dst = brandMark ? brandMark.getBoundingClientRect() : { left: 20, top: 20, width: 38, height: 38 };
    const dx = (dst.left + dst.width / 2) - (src.left + src.width / 2);
    const dy = (dst.top + dst.height / 2) - (src.top + src.height / 2);
    const scale = Math.max(0.28, dst.width / Math.max(1, src.width));

    splash.classList.add("is-morphing");
    shell.classList.remove("splash-revealing");
    logoWrap.style.transform = `translate(${dx.toFixed(1)}px, ${dy.toFixed(1)}px) scale(${scale.toFixed(3)})`;

    setTimeout(() => {
      if (brandMark) brandMark.classList.remove("morph-hidden");
      splash.classList.add("is-done");
      setTimeout(() => { splash.hidden = true; }, 420);
    }, 640);
  };

  splash.addEventListener("click", () => {
    skipped = true;
    finishMorph();
  }, { once: true });

  const isFirstRun = !cfg.has_configured;
  const stages = isFirstRun
    ? isId
      ? [
          [16, "Mendeteksi prosesor & arsitektur CPU…", 950],
          [38, "Menganalisis GPU, VRAM & versi driver…", 1050],
          [62, "Memeriksa RAM sistem, pagefile & storage…", 1050],
          [84, "Mengkalibrasi shader cache & guard runtime…", 1050],
          [100, "Giving recommendation settings for you…", 1250],
        ]
      : [
          [16, "Detecting CPU cores & instruction set…", 950],
          [38, "Analyzing GPU model, VRAM & driver…", 1050],
          [62, "Checking system RAM, pagefile & storage…", 1050],
          [84, "Calibrating shader cache & runtime guards…", 1050],
          [100, "Giving recommendation settings for you…", 1250],
        ]
    : isId
    ? [
        [34, "Memverifikasi hardware & shader cache…", 720],
        [74, "Memuat profil Whiskey tersimpan…", 760],
        [100, "Siap dijalankan", 620],
      ]
    : [
        [34, "Verifying hardware & shader cache…", 720],
        [74, "Loading your saved Whiskey profile…", 760],
        [100, "Ready to launch", 620],
      ];

  for (const [pct, text, waitMs] of stages) {
    if (skipped) return;
    if (stepEl) stepEl.textContent = text;
    if (barEl) barEl.style.width = `${pct}%`;
    await new Promise((r) => setTimeout(r, waitMs));
  }
  if (!skipped) finishMorph();
}

async function refreshFixedDrives() {
  if (!invoke) return;
  const sel = document.getElementById("pf-drive-select");
  if (!sel) return;
  const drives = await invoke("list_fixed_drives");
  if (!drives || !drives.length) return;
  const prev = sel.value;
  sel.innerHTML = drives
    .map((d) => `<option value="${d.letter}">${d.letter} (${d.label}) — ${d.free_gb} GB free${d.has_pagefile ? " · Active" : ""}</option>`)
    .join("");
  const active = drives.find((d) => d.has_pagefile);
  if (prev && drives.some((d) => d.letter === prev)) {
    sel.value = prev;
  } else if (active) {
    sel.value = active.letter;
  }
  syncCustomDropdowns();
}

async function runAutoScanGame(deep, triggerBtn = null) {
  if (!invoke) return false;
  const prevHtml = triggerBtn ? triggerBtn.innerHTML : null;
  if (triggerBtn) {
    triggerBtn.classList.add("loading");
    triggerBtn.disabled = true;
    triggerBtn.innerHTML = `<span class="spinner"></span><span>${cfg.ui_lang === "id" ? "Mencari…" : "Scanning…"}</span>`;
  }
  logEvent("info", deep ? "Scanning fixed drives for game_scarlett_master.exe..." : "Quick auto-detecting game_scarlett_master.exe...");
  let found = null;
  try {
    found = await invoke("auto_detect_game_dir", { deep });
  } catch (e) {
    logEvent("warn", `Auto-scan failed: ${e}`);
  } finally {
    if (triggerBtn) {
      triggerBtn.classList.remove("loading");
      triggerBtn.disabled = false;
      triggerBtn.innerHTML = prevHtml;
    }
  }
  if (found) {
    cfg.game_dir = found;
    populateForm();
    await persistConfig();
    logEvent("info", `Auto-detected game folder: ${found}`);
    showToast(
      cfg.ui_lang === "id"
        ? `Folder game ditemukan otomatis: ${found}`
        : `Auto-detected game folder: ${found}`,
      5500
    );
    await refreshSystemInfo();
    return true;
  }
  if (deep) {
    logEvent("warn", "Auto-scan did not find game_scarlett_master.exe on fixed drives.");
    showToast(
      cfg.ui_lang === "id"
        ? "game_scarlett_master.exe tidak ditemukan otomatis — silakan pilih manual lewat Change…"
        : "game_scarlett_master.exe not found automatically — please select it with Change…",
      5500
    );
  }
  return false;
}

async function pickAndResolveGameFolder() {
  const dir = await invoke("pick_folder", {
    title: "Select Game folder (game_scarlett_master.exe)",
    initialDir: cfg.game_dir || cfg.runtime_root,
  });
  if (!dir) return false;
  const resolved = await invoke("resolve_game_folder", { selectedDir: dir });
  const finalDir = resolved || dir;
  cfg.game_dir = finalDir;
  populateForm();
  await persistConfig();
  if (resolved && resolved.toLowerCase() !== dir.toLowerCase()) {
    logEvent("info", `Auto-resolved game subfolder: ${resolved}`);
    showToast(
      cfg.ui_lang === "id"
        ? `Otomatis diarahkan ke subfolder game: ${resolved}`
        : `Found game_scarlett_master.exe in subfolder: ${resolved}`,
      5000
    );
  }
  await refreshSystemInfo();
  return true;
}

async function runSystemFix(action) {
  if (!invoke) return;
  logEvent("info", `Running system action: ${action}`);
  if (action === "install_dlssg") {
    showToast(cfg.ui_lang === "id" ? "Mengunduh nvngx_dlssg.dll (verifikasi SHA-256)..." : "Downloading nvngx_dlssg.dll (SHA-256 verified)...", 4000);
    const res = await invoke("install_dlssg_runtime", { runtimeRoot: cfg.runtime_root });
    logEvent(res.ok ? "info" : "error", `install_dlssg_runtime: ${res.message}`);
    showToast(res.message, 5500);
  } else if (action === "set_heap_1024" || action === "set_heap_2048") {
    const mb = action === "set_heap_2048" ? 2048 : 1024;
    const res = await invoke("set_shader_heap", { runtimeRoot: cfg.runtime_root, mb });
    logEvent(res.ok ? "info" : "error", `set_shader_heap(${mb}): ${res.message}`);
    showToast(res.message);
  } else if (action === "open_core_isolation") {
    await invoke("open_url", { url: "windowsdefender://coreisolation" });
    return;
  } else if (action === "open_power_plan") {
    await invoke("open_url", { url: "ms-settings:powersleep" });
    return;
  } else if (action === "set_high_perf_gpu") {
    const res = await invoke("set_high_perf_gpu", { runtimeRoot: cfg.runtime_root });
    logEvent(res.ok ? "info" : "error", `set_high_perf_gpu: ${res.message}`);
    showToast(res.message);
  } else if (action === "open_pagefile") {
    const res = await invoke("open_pagefile_settings");
    logEvent(res.ok ? "info" : "warn", `open_pagefile_settings: ${res.message}`);
    showToast(res.message);
  } else if (action === "trim_ram") {
    const res = await invoke("trim_background_ram");
    logEvent(res.ok ? "info" : "warn", `trim_background_ram: ${res.message}`);
    showToast(res.message);
  } else if (action === "auto_scan_game") {
    const ok = await runAutoScanGame(true);
    if (!ok) {
      await pickAndResolveGameFolder();
    }
    return;
  } else if (action === "pick_game") {
    await pickAndResolveGameFolder();
    return;
  } else if (action === "apply_whiskey_6_12") {
    cfg.console = "series-s";
    cfg.texture_detail = "1 level down";
    cfg.crowd_density = "65%";
    cfg.traffic_density = "65%";
    cfg.optimize_6gb_vram = true;
    cfg.whiskey_low_ram_12gb = true;
    cfg.keep_drawn_pipelines = true;
    cfg.ui_half_res = true;
    cfg.shader_rt_profile = "balanced";
    cfg.vol_raymarch_low = true;
    cfg.alpha_trans_low = true;
    cfg.rt_fast_trace = true;
    cfg.inflate_cache_mb = "64";
    cfg.kept_mips_mb = "128";
    cfg.streamline_vram_guard = true;
    cfg.xma_audio_buffer_ms = "60";
    populateForm();
    await persistConfig();
    showToast("Applied Whiskey 6 GB VRAM & 12 GB RAM recommended settings");
  }
  await refreshSystemInfo();
}

// ---------------- Add-ons ----------------
async function refreshAddons() {
  if (!invoke) return;
  const list = await invoke("get_addons_status", { runtimeRoot: cfg.runtime_root });
  let installedCount = 0;
  const customGrid = document.getElementById("custom-addons-grid");
  if (customGrid) customGrid.innerHTML = "";

  for (const a of list) {
    if (a.installed) installedCount++;
    if (!a.is_custom) {
      if (a.id === "mfg") {
        mfgInstalledKnown = !!a.installed;
        if (lastSysInfo) lastSysInfo.mfg_installed = !!a.installed;
      }
      const metaEl = document.getElementById(`addon-${a.id}-meta`);
      if (metaEl) {
        metaEl.textContent = a.installed
          ? `${a.version} · ${a.files_count} files (${a.size_kb} KB)`
          : t("not_installed");
      }
      const btn = document.getElementById(`btn-${a.id}-install`);
      if (btn && !btn.classList.contains("loading")) {
        btn.disabled = false;
        btn.textContent = a.installed ? t("update") : t("install");
      }
    } else if (customGrid) {
      const card = document.createElement("div");
      card.className = "card addon-card";
      card.innerHTML = `
        <div class="addon-top">
          <div>
            <h2>${a.name}</h2>
            <span class="addon-meta">${a.version} · ${a.files_count} files (${a.size_kb} KB)</span>
          </div>
          <div class="addon-toggle-wrap">
            <span class="muted">${t("load_with_game")}</span>
            <label class="switch"><input type="checkbox" class="custom-addon-toggle" data-id="${a.id}" ${a.enabled ? "checked" : ""} /><span class="slider"></span></label>
          </div>
        </div>
        <p class="addon-desc">Custom user add-on installed in <code>${a.install_dir}</code>.</p>
        <div class="addon-actions">
          <button class="btn btn-ghost custom-addon-verify" data-id="${a.id}">${t("verify")}</button>
          <button class="btn btn-danger-ghost custom-addon-remove" data-id="${a.id}">${t("remove")}</button>
        </div>
      `;
      customGrid.appendChild(card);
    }
  }

  if (customGrid) {
    customGrid.querySelectorAll(".custom-addon-toggle").forEach((chk) => {
      chk.addEventListener("change", async () => {
        const res = await invoke("toggle_custom_addon", {
          runtimeRoot: cfg.runtime_root,
          addonId: chk.dataset.id,
          enabled: chk.checked,
        });
        showToast(res.message);
      });
    });
    customGrid.querySelectorAll(".custom-addon-verify").forEach((b) => {
      b.addEventListener("click", async () => {
        const res = await invoke("verify_addon", { runtimeRoot: cfg.runtime_root, addonId: b.dataset.id });
        showToast(res.message);
      });
    });
    customGrid.querySelectorAll(".custom-addon-remove").forEach((b) => {
      b.addEventListener("click", async () => {
        const res = await invoke("remove_addon", { runtimeRoot: cfg.runtime_root, addonId: b.dataset.id });
        showToast(res.message);
        await refreshAddons();
      });
    });
  }

  const badge = document.getElementById("badge-addons");
  if (badge) badge.textContent = `${installedCount} in`;
  applyEditionAndLocks();
}

// ---------------- Saves ----------------
async function refreshSaves() {
  if (!invoke) return;
  const data = await invoke("list_saves", {
    runtimeRoot: cfg.runtime_root,
    dataDir: cfg.data_dir || "",
  });
  document.getElementById("saves-path-label").textContent = data.profile_dir;
  document.getElementById("saves-backup-count").textContent = `${data.backups_count} Backup${data.backups_count === 1 ? "" : "s"}`;

  const list = document.getElementById("saves-list");
  const recoverBanner =
    data.stray_zero_saves > 0
      ? `<div class="save-row" style="border:1px solid var(--accent);background:rgba(226,147,59,0.08);margin-bottom:8px;">
          <div>
            <strong>${cfg.ui_lang === "id" ? `Ditemukan ${data.stray_zero_saves} file save nyasar di data\\00000000` : `Found ${data.stray_zero_saves} stray save files in data\\00000000`}</strong>
            <div class="muted" style="font-size:12px">${cfg.ui_lang === "id" ? "Klik pulihkan untuk memindahkan ke profil aktif data\\7952987A." : "Click recover to move them into your active data\\7952987A profile."}</div>
          </div>
          <button type="button" class="btn btn-primary btn-sm" id="btn-recover-zero-saves">${cfg.ui_lang === "id" ? "Pulihkan Save" : "Recover Saves"}</button>
        </div>`
      : "";
  if (!data.slots.length) {
    list.innerHTML =
      recoverBanner +
      `<div class="muted" style="padding:14px 4px">No save slots found yet. Play once or click <strong>Import Saves…</strong> to bring in existing saves.</div>`;
  } else {
    list.innerHTML =
      recoverBanner +
      data.slots
        .map((s) => `<div class="save-row"><strong>${s.name}</strong><span>${s.size_kb} KB · ${s.modified}</span></div>`)
        .join("");
  }
  const recBtn = document.getElementById("btn-recover-zero-saves");
  if (recBtn) {
    recBtn.addEventListener("click", async () => {
      recBtn.disabled = true;
      const res = await invoke("recover_zero_saves", {
        runtimeRoot: cfg.runtime_root,
        dataDir: cfg.data_dir || "",
      });
      logEvent(res.ok ? "info" : "error", `recover_zero_saves: ${res.message}`);
      showToast(res.message, 5000);
      await refreshSaves();
    });
  }
}

// ---------------- Console ----------------
function classifyLogLine(line) {
  const s = line.trim();
  if (!s) return "info";
  const up = s.toUpperCase();
  // Exclude benign diagnostic counters like error=0 / failure=0 / errors: 0
  const benignZero = /(?:ERROR|FAILURE|ERRORS)\s*[=:]\s*0\b/i.test(s);
  if (
    !benignZero &&
    (/\b(ERROR|FATAL|PANIC|CRASH|UNHANDLED EXCEPTION|ACCESS VIOLATION)\b/.test(up) ||
      up.includes("[ERROR]") ||
      up.includes("ERR:") ||
      /\bFAILED\b/.test(up))
  ) {
    return "error";
  }
  if (/\b(WARN|WARNING)\b/.test(up) || up.includes("[WARN]")) {
    return "warn";
  }
  return "info";
}

let sessionHasLogs = false;
let launcherLogLines = [];
let consoleTelemetry = null;
let consoleSearchQuery = "";
let consoleLoadAll = false;

function logEvent(level, msg) {
  const d = new Date();
  const ts = `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}:${String(d.getSeconds()).padStart(2, "0")}`;
  const tag = level === "error" ? "ERROR" : level === "warn" ? "WARN" : "INFO";
  launcherLogLines.push(`[${ts}] ${tag} [Whiskey] ${msg}`);
  if (launcherLogLines.length > 300) launcherLogLines.shift();
  const view = document.getElementById("tab-console");
  if (view && view.classList.contains("active")) {
    renderConsole();
  }
}

window.addEventListener("error", (ev) => {
  if (ev?.message) logEvent("error", `UI Error: ${ev.message}`);
});
window.addEventListener("unhandledrejection", (ev) => {
  const reason = ev?.reason?.message || String(ev?.reason || "Unknown rejection");
  logEvent("error", `Unhandled Promise: ${reason}`);
});

function setHealthPill(id, text, level = "") {
  const el = document.getElementById(id);
  if (!el) return;
  el.textContent = text;
  const pill = el.closest(".health-pill");
  if (pill) {
    pill.classList.remove("warn", "err");
    if (level) pill.classList.add(level);
  }
}

function updateConsoleHealthBar(h) {
  if (!h) return;
  setHealthPill("th-fps", h.base_fps ? `${h.base_fps.toFixed(1)} fps` : "—");
  const fgTxt = h.fg_shown || "—";
  setHealthPill("th-fg", fgTxt, fgTxt.includes("Native!") ? "warn" : "");
  const vramTxt = h.peak_vram_mb
    ? (h.vram_budget_mb ? `${h.peak_vram_mb}/${h.vram_budget_mb} MB` : `${h.peak_vram_mb} MB`)
    : "—";
  const vramOver = h.peak_vram_mb && h.vram_budget_mb && h.peak_vram_mb > h.vram_budget_mb;
  setHealthPill("th-vram", vramTxt, vramOver ? "warn" : "");
  setHealthPill("th-pressure", h.total_lines ? `L${h.max_pressure_level}` : "—", h.max_pressure_level >= 3 ? "warn" : "");
  setHealthPill("th-refusals", h.total_lines ? String(h.total_refusals) : "—", h.total_refusals > 0 ? "warn" : "");
  setHealthPill("th-freeze", h.max_freeze_ms > 0 ? `${h.max_freeze_ms.toFixed(0)} ms` : "—", h.max_freeze_ms >= 200 ? "warn" : "");
  setHealthPill("th-pso", h.longest_pso_ms > 0 ? `${h.longest_pso_ms.toFixed(0)} ms` : "—", h.longest_pso_ms >= 100 ? "warn" : "");
  setHealthPill("th-ram", h.phys_free_mb ? `${(h.phys_free_mb / 1024).toFixed(1)} GB` : "—", h.phys_free_mb && h.phys_free_mb < 1500 ? "warn" : "");
}

function renderConsole() {
  const box = document.getElementById("console-output");
  if (!box) return;
  const launcherClassified = launcherLogLines
    .filter((l) => l.length > 0)
    .map((l) => ({ text: l, kind: classifyLogLine(l) }));
  const launcherWarns = launcherClassified.filter((i) => i.kind === "warn");
  const launcherErrs = launcherClassified.filter((i) => i.kind === "error");

  const rtAll = consoleTelemetry?.all_lines || [];
  const rtWarns = consoleTelemetry?.warnings || [];
  const rtErrs = consoleTelemetry?.errors || [];
  const h = consoleTelemetry?.health;

  const totalAll = launcherClassified.length + (h ? h.total_lines : rtAll.length);
  const totalWarn = launcherWarns.length + rtWarns.length;
  const totalErr = launcherErrs.length + rtErrs.length;

  const cAll = document.getElementById("log-count-all");
  const cWarn = document.getElementById("log-count-warn");
  const cErr = document.getElementById("log-count-err");
  if (cAll) cAll.textContent = String(totalAll);
  if (cWarn) cWarn.textContent = String(totalWarn);
  if (cErr) cErr.textContent = String(totalErr);

  const loadFullBtn = document.getElementById("btn-load-full-log");
  if (loadFullBtn) {
    loadFullBtn.hidden = !(logFilter === "all" && h?.truncated_all);
  }
  updateConsoleHealthBar(h);

  let items =
    logFilter === "error"
      ? [...launcherErrs, ...rtErrs]
      : logFilter === "warn"
      ? [...launcherWarns, ...rtWarns]
      : [...launcherClassified, ...rtAll];

  const q = consoleSearchQuery.trim().toLowerCase();
  if (q) {
    items = items.filter((item) => item.text.toLowerCase().includes(q));
  }

  if (items.length === 0) {
    const isId = cfg.ui_lang === "id";
    const msg = q
      ? (isId ? `Tidak ada baris log yang cocok dengan "${q}".` : `No log lines matching "${q}".`)
      : logFilter === "error"
      ? (isId ? "Tidak ada error pada sesi ini." : "No errors in this session.")
      : logFilter === "warn"
      ? (isId ? "Tidak ada warning pada sesi ini." : "No warnings in this session.")
      : (isId ? "Belum ada logs\\play.log — jalankan game sekali untuk merekam telemetri." : "No logs\\play.log yet — launch the game once to record telemetry.");
    box.innerHTML = `<div class="console-empty">${msg}</div>`;
  } else {
    box.innerHTML = items
      .map((item) => {
        const safe = item.text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
        return `<div class="log-line ${item.kind}">${safe}</div>`;
      })
      .join("");
  }

  const autoEl = document.getElementById("console-autoscroll");
  if (autoEl && autoEl.checked) {
    box.scrollTop = box.scrollHeight;
  }
}

let lastLogKey = "";

async function reloadLog(forceRender = false) {
  if (!invoke) return;
  sessionHasLogs = true;
  const tel = await invoke("read_console_telemetry", {
    runtimeRoot: cfg.runtime_root,
    loadAll: consoleLoadAll,
  });
  const key = `${tel.has_file}:${tel.health.total_lines}:${tel.health.warn_count}:${tel.health.error_count}:${tel.health.truncated_all}:${tel.all_lines.length ? tel.all_lines[tel.all_lines.length - 1].text : ""}`;
  if (!forceRender && key === lastLogKey) return;
  lastLogKey = key;
  consoleTelemetry = tel;
  renderConsole();
}

// ---------------- Separate Popup Windows (Prepare Shaders & Update) ----------------
async function openPrepareShaders() {
  if (!invoke) return;
  await persistConfig();
  consoleTelemetry = null;
  lastLogKey = "";
  consoleLoadAll = false;
  sessionHasLogs = true;
  logEvent("info", `Starting Prepare Shaders (runtime=${cfg.runtime_root}, console=${cfg.console})`);
  renderConsole();
  await invoke("open_popup_window", { kind: "prepare" });
}

let lastSilentUpdateCheckAt = 0;
let lastPromptedUpdateVer = "";
let wasGameRunning = false;

async function openUpdateCheck(silentIfNone = false, forceLive = false) {
  if (!invoke) return;
  if (silentIfNone) {
    if (wasGameRunning) return;
    const now = Date.now();
    if (!forceLive && now - lastSilentUpdateCheckAt < 300000) return;
    lastSilentUpdateCheckAt = now;
    try {
      const res = await invoke("check_app_update");
      if (res.ok && res.has_update && res.latest_version && res.latest_version !== lastPromptedUpdateVer) {
        logEvent("info", `Update available: v${res.latest_version} (current v${res.current_version})`);
        lastPromptedUpdateVer = res.latest_version;
        await invoke("open_popup_window", { kind: "update" });
      }
    } catch (e) {
      logEvent("warn", `Update check skipped: ${e}`);
    }
    return;
  }
  await invoke("open_popup_window", { kind: "update" });
}

async function closeCurrentWindow() {
  try {
    const win = window.__TAURI__?.window?.getCurrentWindow?.();
    if (win) await win.close();
    else window.close();
  } catch {
    window.close();
  }
}

async function minimizeCurrentWindow() {
  try {
    const win = window.__TAURI__?.window?.getCurrentWindow?.();
    if (win) await win.minimize();
  } catch {}
}

function wirePopupTitlebar(containerId) {
  const root = document.getElementById(containerId);
  if (!root) return;
  root.querySelectorAll(".popup-min-btn").forEach((b) => b.addEventListener("click", minimizeCurrentWindow));
  root.querySelectorAll(".popup-close-btn").forEach((b) => b.addEventListener("click", closeCurrentWindow));
}

async function initPrepareWindow() {
  document.body.classList.add("popup-mode");
  document.getElementById("standalone-prepare").hidden = false;
  wirePopupTitlebar("standalone-prepare");
  applyAppearance();
  applyUiLanguage();

  const st0 = await invoke("get_prepare_status");
  if (!st0.running) {
    const res = await invoke("start_prepare_shaders", { cfg });
    if (!res.ok) {
      document.getElementById("prep-last-line").textContent = res.message;
      document.getElementById("btn-prep-cancel").hidden = true;
      document.getElementById("btn-prep-close").hidden = false;
      return;
    }
  }

  document.getElementById("btn-prep-cancel").textContent = t("cancel");
  document.getElementById("btn-prep-close").textContent = t("done");

  clearInterval(prepPollTimer);
  prepPollTimer = setInterval(async () => {
    const st = await invoke("get_prepare_status");
    document.getElementById("prep-bar").style.width = `${Math.round(st.percent)}%`;
    document.getElementById("prep-pct").textContent = `${Math.round(st.percent)}%`;
    document.getElementById("prep-elapsed").textContent = `${st.elapsed_sec}s`;
    document.getElementById("prep-count").textContent = st.total > 0
      ? `${st.compiled} / ${st.total} shaders`
      : `${st.compiled} steps processed`;
    document.getElementById("prep-last-line").textContent = st.summary || st.last_line || "Working…";

    if (st.done) {
      clearInterval(prepPollTimer);
      document.getElementById("btn-prep-cancel").hidden = true;
      document.getElementById("btn-prep-close").hidden = false;
    }
  }, 450);

  document.getElementById("btn-prep-cancel").addEventListener("click", async () => {
    clearInterval(prepPollTimer);
    await invoke("cancel_prepare_shaders");
    await closeCurrentWindow();
  });
  document.getElementById("btn-prep-close").addEventListener("click", closeCurrentWindow);
}

function summarizeReleaseNotes(raw) {
  if (!raw) return [];
  const bullets = [];
  for (const line of raw.split(/\r?\n/)) {
    const trimmed = line.replace(/^[\uFEFF?]+/, "").trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const cleaned = trimmed
      .replace(/^[-*•]\s*/, "")
      .replace(/\*\*(.*?)\*\*/g, "$1")
      .replace(/`([^`]+)`/g, "$1")
      .trim();
    if (cleaned.length > 6) {
      const short = cleaned.length > 96 ? cleaned.slice(0, 93).trimEnd() + "…" : cleaned;
      bullets.push(short);
      if (bullets.length >= 4) break;
    }
  }
  return bullets;
}

async function initUpdateWindow() {
  document.body.classList.add("popup-mode");
  document.getElementById("standalone-update").hidden = false;
  wirePopupTitlebar("standalone-update");
  applyAppearance();
  applyUiLanguage();

  const title = document.getElementById("upd-title");
  const badge = document.getElementById("upd-badge");
  const loadingBox = document.getElementById("upd-loading");
  const loadingTxt = document.getElementById("upd-loading-text");
  const body = document.getElementById("upd-body");
  const notesWrap = document.getElementById("upd-notes-wrap");
  const notesList = document.getElementById("upd-notes");
  const summaryLbl = document.getElementById("upd-summary-label");
  const releaseBtn = document.getElementById("btn-upd-release");
  const releaseBtnTxt = document.getElementById("btn-upd-release-txt");
  const dlBox = document.getElementById("upd-downloading");
  const btnNow = document.getElementById("btn-upd-now");
  const btnLater = document.getElementById("btn-upd-later");

  let latestReleaseUrl = "https://github.com/thelucyyferr/whiskey/releases";
  let currentVerTag = "";
  let vaultLoaded = false;

  const tabLatest = document.getElementById("upd-tab-latest");
  const tabVault = document.getElementById("upd-tab-vault");
  const paneLatest = document.getElementById("upd-latest-pane");
  const paneVault = document.getElementById("upd-vault-pane");
  const vaultList = document.getElementById("upd-vault-list");

  const loadVault = async () => {
    if (vaultLoaded || !vaultList) return;
    vaultLoaded = true;
    vaultList.innerHTML = `<div class="loading-box centered-load"><span class="spinner"></span><span>Loading release history…</span></div>`;
    try {
      const rels = await invoke("list_app_releases");
      if (!rels || !rels.length) {
        vaultList.innerHTML = `<div class="upd-vault-note" style="text-align:center;padding:18px 0;">No releases found on GitHub.</div>`;
        return;
      }
      vaultList.innerHTML = "";
      for (const r of rels) {
        const isCurrent = currentVerTag && (r.tag === currentVerTag || r.tag === `v${currentVerTag}`);
        const hasDirect = !!(r.download_url && r.download_url.trim());
        const row = document.createElement("div");
        row.className = `upd-vault-row${isCurrent ? " current" : ""}`;
        const btnLabel = isCurrent ? "Notes" : (hasDirect ? "Rollback" : "GitHub");
        row.innerHTML = `
          <div class="upd-vault-meta">
            <div class="upd-vault-tag">
              <span>${r.tag}</span>
              ${isCurrent ? `<span class="upd-vault-pill">INSTALLED</span>` : ""}
            </div>
            <span class="upd-vault-date">${r.published_at || "GitHub Release"}</span>
          </div>
          <button type="button" class="btn ${isCurrent ? "btn-soft" : "btn-primary"} btn-sm">
            ${btnLabel}
          </button>`;
        const actionBtn = row.querySelector("button");
        actionBtn?.addEventListener("click", async () => {
          if (isCurrent || !hasDirect) {
            await invoke("open_url", { url: r.html_url });
            return;
          }
          const vDl = document.getElementById("upd-vault-dl");
          const vDlTxt = document.getElementById("upd-vault-dl-text");
          const vNote = document.getElementById("upd-vault-note");
          vaultList.querySelectorAll("button").forEach((b) => { b.disabled = true; });
          if (vDlTxt) vDlTxt.textContent = `Downloading ${r.tag} & preparing restart…`;
          if (vDl) vDl.hidden = false;
          btnLater.hidden = true;
          const applyRes = await invoke("apply_app_update", { downloadUrl: r.download_url });
          if (!applyRes.ok) {
            if (vDl) vDl.hidden = true;
            btnLater.hidden = false;
            vaultList.querySelectorAll("button").forEach((b) => { b.disabled = false; });
            if (vNote) vNote.textContent = applyRes.message || `Failed to rollback to ${r.tag}.`;
          }
        });
        vaultList.appendChild(row);
      }
    } catch {
      vaultList.innerHTML = `<div class="upd-vault-note" style="text-align:center;padding:18px 0;">Could not load GitHub releases.</div>`;
      vaultLoaded = false;
    }
  };

  if (tabLatest && tabVault && paneLatest && paneVault) {
    tabLatest.addEventListener("click", () => {
      tabLatest.classList.add("active");
      tabVault.classList.remove("active");
      paneLatest.hidden = false;
      paneVault.hidden = true;
    });
    tabVault.addEventListener("click", () => {
      tabVault.classList.add("active");
      tabLatest.classList.remove("active");
      paneLatest.hidden = true;
      paneVault.hidden = false;
      loadVault();
    });
  }

  title.textContent = t("checking_upd");
  loadingTxt.textContent = t("contacting_gh");
  summaryLbl.textContent = cfg.ui_lang === "id" ? "Ringkasan Update" : "What's New";
  releaseBtnTxt.textContent = cfg.ui_lang === "id" ? "Buka Releases" : "View Release";
  btnLater.textContent = t("close");
  btnNow.textContent = t("upd_now");

  releaseBtn.addEventListener("click", async () => {
    await invoke("open_url", { url: latestReleaseUrl });
  });

  btnLater.addEventListener("click", closeCurrentWindow);
  btnNow.addEventListener("click", async () => {
    if (!pendingUpdateUrl) {
      await invoke("open_url", { url: latestReleaseUrl });
      await closeCurrentWindow();
      return;
    }
    btnNow.classList.add("loading");
    btnNow.innerHTML = `<span class="spinner"></span><span>${t("updating")}</span>`;
    btnLater.hidden = true;
    dlBox.hidden = false;
    const res = await invoke("apply_app_update", { downloadUrl: pendingUpdateUrl });
    if (!res.ok) {
      dlBox.hidden = true;
      btnNow.classList.remove("loading");
      btnNow.textContent = t("upd_now");
      btnLater.hidden = false;
      body.textContent = res.message;
      body.hidden = false;
    }
  });

  const res = await invoke("check_app_update");
  if (res.current_version) currentVerTag = res.current_version;
  loadingBox.hidden = true;
  body.hidden = false;

  if (!res.ok) {
    title.textContent = "Update Check Failed";
    if (res.current_version) badge.textContent = `v${res.current_version}`;
    body.textContent = res.error || "Could not reach GitHub Releases.";
    return;
  }

  latestReleaseUrl = res.release_url || latestReleaseUrl;

  if (!res.has_update) {
    title.textContent = t("up_to_date");
    badge.textContent = `v${res.current_version}`;
    body.textContent = cfg.ui_lang === "id"
      ? `Kamu sudah memakai versi Whiskey terbaru (v${res.current_version}).`
      : `You're already running the latest Whiskey release (v${res.current_version}).`;
    const bullets = summarizeReleaseNotes(res.release_notes);
    if (bullets.length) {
      notesList.innerHTML = bullets.map((b) => `<li><span>${b.replace(/</g, "&lt;")}</span></li>`).join("");
      notesWrap.hidden = false;
    }
    btnLater.textContent = t("done");
  } else {
    pendingUpdateUrl = res.download_url || "";
    title.textContent = `Whiskey v${res.latest_version} Available`;
    badge.textContent = `v${res.current_version} → v${res.latest_version}`;
    body.textContent = cfg.ui_lang === "id"
      ? "Versi Whiskey terbaru sudah tersedia. Mau update sekarang?"
      : "A newer version of Whiskey is ready. Would you like to update now?";
    const bullets = summarizeReleaseNotes(res.release_notes);
    if (bullets.length) {
      notesList.innerHTML = bullets.map((b) => `<li><span>${b.replace(/</g, "&lt;")}</span></li>`).join("");
      notesWrap.hidden = false;
    }
    btnNow.hidden = false;
    btnLater.textContent = t("upd_later");
  }
}

// ---------------- Floating (i) Info Popover ----------------
function showInfoPopover(btn) {
  const key = btn.dataset.info;
  const isId = cfg.ui_lang === "id";
  let doc = isId && INFO_DOCS_ID[key] ? INFO_DOCS_ID[key] : INFO_DOCS[key];
  if (!doc) return;
  if (isId && key.startsWith("ut_")) {
    const rawKey = key.slice(3);
    doc = {
      title: doc.title,
      body: `Pengaturan engine eksperimental untuk ${doc.title} (${doc.body})`,
      rec: `Kunci INI: [untested] ${rawKey} (biarkan default untuk ikut bawaan game)`,
    };
  }
  const pop = document.getElementById("info-popover");
  document.getElementById("info-pop-title").textContent = doc.title;
  document.getElementById("info-pop-body").textContent = doc.body;
  document.getElementById("info-pop-rec").textContent = doc.rec;
  pop.hidden = false;

  const rect = btn.getBoundingClientRect();
  const pw = 290;
  let left = rect.right + 10;
  if (left + pw > window.innerWidth - 14) {
    left = Math.max(14, rect.left - pw - 10);
  }
  let top = rect.top - 12;
  const ph = pop.offsetHeight || 120;
  if (top + ph > window.innerHeight - 14) {
    top = Math.max(14, window.innerHeight - ph - 14);
  }
  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;
}

function hideInfoPopover() {
  if (pinnedInfoBtn) return;
  document.getElementById("info-popover").hidden = true;
}

// ---------------- Event Wiring ----------------
async function init() {
  if (invoke) {
    cfg = await invoke("load_config");
  }

  const mode = window.__WHISKEY_POPUP_MODE || new URLSearchParams(window.location.search).get("mode");
  if (mode === "prepare") {
    const sp = document.getElementById("boot-splash");
    if (sp) sp.hidden = true;
    await initPrepareWindow();
    return;
  }
  if (mode === "update") {
    const sp = document.getElementById("boot-splash");
    if (sp) sp.hidden = true;
    await initUpdateWindow();
    return;
  }

  // Launch Boot Splash immediately while hardware telemetry loads in parallel
  const splashPromise = runBootSplash();

  upgradeAllSelects();
  populateForm();

  if (!invoke && new URLSearchParams(window.location.search).get("demo") === "1") {
    lastSysInfo = {
      version: "0.4.1",
      gpu_name: "NVIDIA GeForce RTX 4050 Laptop GPU",
      gpu_vram_gb: 6.0,
      gpu_driver: "32.0.16.2147",
      ram_total_gb: 11.7,
      ram_free_gb: 5.8,
      pagefile_gb: 24.0,
      cpu_threads: 16,
      c_free_gb: 27.8,
      d_free_gb: 13.8,
      cache_size_mb: 4374,
      game_found: true,
      larp_found: true,
      game_running: false,
      issues_count: 0,
      checks: [],
    };
    document.getElementById("stat-gpu").textContent = "NVIDIA GeForce RTX 4050 Laptop GPU (6 GB)";
    document.getElementById("stat-driver").textContent = "Driver 32.0.16.2147";
    document.getElementById("stat-ram").textContent = "5.8 / 11.7 GB free";
    document.getElementById("ram-fill").style.width = "50%";
    document.getElementById("stat-pf").textContent = "24 GB";
    document.getElementById("stat-commit").textContent = "35.7 GB commit";
    document.getElementById("stat-cache").textContent = "4374 MB";
    document.getElementById("stat-disk").textContent = "C: 27.8 GB · D: 13.8 GB";
    document.getElementById("hero-subtitle").textContent = "Tuned for 6 GB VRAM & 11.7 GB RAM · 16 Threads";
    document.getElementById("bottom-hint").textContent = "NVIDIA GeForce RTX 4050 Laptop GPU (6 GB) · 11.7 GB RAM + 24 GB Pagefile";
    renderPlayRecommendation(lastSysInfo);
    rawLogLines = [
      "2026-12-14T04:53:57.754812Z  INFO larp::mods: MFG Unlocker loaded path=D:\\WHISKEY LAUNCHER\\bin\\mfg\\winmm.dll",
      "2026-12-14T04:53:59.422682Z  WARN larp_hle::modules::gameinput::haptics: no 4-channel DualSense audio endpoint; retrying",
      "2026-12-14T04:54:03.222896Z  WARN streamline: [streamline][warn] Ignoring duplicate plugin sl.dlss_g v2.14.16",
      "2026-12-14T04:54:03.540842Z  INFO larp_gpu::slfg: Streamline loaded adapter=\"NVIDIA GeForce RTX 4050 Laptop GPU\" framegen=true",
      "2026-12-14T04:54:07.321405Z  INFO larp_gpu::slfg: Streamline: DLSS Frame Generation loaded streamline=2.14.16",
      "2026-12-14T04:54:18.902114Z  ERROR larp_gpu::alloc: transient VRAM pool pressure exceeded 5120 MiB; trimming cold mips",
      "2026-12-14T04:54:19.104552Z  INFO larp_gpu::pipeline: 84161 cached pipelines ready; session stable",
    ];
    renderConsole();
  } else {
    // Run fast add-ons check first so MFG unlock status resolves in <10ms
    await refreshAddons();
    await refreshSystemInfo();
    if (lastSysInfo && !lastSysInfo.game_found) {
      // Tier 1: Fast background auto-detect of game_scarlett_master.exe without blocking startup
      runAutoScanGame(false);
    }
  }
  await splashPromise;

  if (cfg.check_updates_at_start) {
    openUpdateCheck(true);
  }

  // EN / ID language pill switcher
  document.querySelectorAll("#lang-pill .lang-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      cfg.ui_lang = btn.dataset.lang;
      applyUiLanguage();
      applyEditionAndLocks();
      if (lastSysInfo) renderPlayRecommendation(lastSysInfo);
      renderConsole();
      await persistConfig();
      await refreshAddons();
    });
  });

  // Play tab 1-click Hardware Recommendation button
  const btnPlayRec = document.getElementById("btn-play-apply-rec");
  if (btnPlayRec) {
    btnPlayRec.addEventListener("click", applyPlayRecommended);
  }
  const btnTuningRec = document.getElementById("btn-tuning-auto-rec");
  if (btnTuningRec) {
    btnTuningRec.addEventListener("click", async () => {
      if (!lastSysInfo) await refreshSystemInfo();
      if (!lastSysInfo) return;
      const rec = computeRecommendedProfile(lastSysInfo);
      Object.assign(cfg, rec.patch, { has_configured: true });
      populateForm();
      await persistConfig();
      logEvent("info", `Auto-Applied Recommended Profile (${rec.tier}): ${rec.summaryEn}`);
      showToast(
        cfg.ui_lang === "id"
          ? `Rekomendasi otomatis diterapkan untuk ${rec.tier}!`
          : `Recommended settings applied for ${rec.tier}!`,
        4500
      );
    });
  }

  document.addEventListener("click", closeActiveDropdown);
  window.addEventListener("resize", closeActiveDropdown);
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeActiveDropdown();
  });

  // Sidebar navigation
  document.querySelectorAll(".nav-item").forEach((b) => {
    b.addEventListener("click", () => switchTab(b.dataset.tab));
  });

  // Top sub-tabs inside Settings
  document.querySelectorAll(".subtab").forEach((b) => {
    b.addEventListener("click", () => switchSubtab(b.dataset.subtab));
  });

  // Segmented controls
  document.querySelectorAll(".seg-group[data-bind]").forEach((group) => {
    const key = group.dataset.bind;
    group.querySelectorAll(".seg-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        if (btn.disabled || btn.classList.contains("locked")) {
          btn.classList.remove("lock-bump");
          void btn.offsetWidth;
          btn.classList.add("lock-bump");
          showToast(
            btn.dataset.lockTip || btn.title || (cfg.ui_lang === "id"
              ? "Download MFG Unlocker di tab Add-ons dulu untuk membuka 3x / 4x / 5x / 6x."
              : "Install MFG Unlocker in the Add-ons tab first to unlock 3x / 4x / 5x / 6x."),
            3500
          );
          return;
        }
        const currentEdition = (lastSysInfo?.edition || document.body.dataset.edition || "nvidia").toLowerCase();
        cfg[key] = btn.dataset.val;
        if (key === "frame_gen" && ["3x", "4x", "5x", "6x"].includes(btn.dataset.val)) {
          let changedMsg = false;
          if (!cfg.mfg_unlocker) {
            cfg.mfg_unlocker = true;
            setChk("cfg-mfg", true);
            setChk("addon-mfg-toggle", true);
            changedMsg = true;
          }
          applyEditionAndLocks();
          if (changedMsg) {
            showToast(
              cfg.ui_lang === "id"
                ? `MFG Unlocker diaktifkan otomatis untuk ${btn.dataset.val} Frame Generation`
                : `MFG Unlocker enabled automatically for ${btn.dataset.val} Frame Generation`,
              3500
            );
          }
        }
        if (key === "controls_mode" && btn.dataset.val === "auto") {
          cfg.prompts = "auto";
          setVal("cfg-prompts", "auto");
          syncCustomDropdowns();
          showToast(
            cfg.ui_lang === "id"
              ? "Input & Tombol Prompt diatur ke Auto (Keyboard ↔ Xbox ↔ PS otomatis)"
              : "Input & Button Prompts set to Auto (switches live between KB, Xbox & PS)"
          );
        }
        if (key === "texture_detail" && btn.dataset.val === "full") {
          const vramGb = Number(lastSysInfo?.gpu_vram_gb || 0);
          if (vramGb > 0 && vramGb <= 6.5) {
            showToast(
              cfg.ui_lang === "id"
                ? "GPU 6 GB terdeteksi: '1 level down' disarankan agar VRAM tidak bocor & tekstur tidak flicker"
                : "6 GB GPU detected: '1 level down' is recommended to avoid VRAM spill & texture flicker",
              4200
            );
          }
        }
        syncSegGroups();
        applyAppearance();
        await persistConfig();
      });
    });
  });

  // Accent swatches
  document.querySelectorAll("#accent-swatches .swatch").forEach((sw) => {
    sw.addEventListener("click", async () => {
      cfg.accent = sw.dataset.accent;
      applyAppearance();
      await persistConfig();
    });
  });

  // Bind selects & checkboxes
  const bindVal = (id, key, mirrorId) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.addEventListener("change", async () => {
      cfg[key] = el.value;
      if (mirrorId) {
        const m = document.getElementById(mirrorId);
        if (m) m.value = el.value;
      }
      await persistConfig();
    });
  };
  const bindChk = (id, key, mirrorId) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.addEventListener("change", async () => {
      cfg[key] = el.checked;
      if (mirrorId) {
        const m = document.getElementById(mirrorId);
        if (m) m.checked = el.checked;
      }
      if (key === "glass_ui") applyAppearance();
      await persistConfig();
    });
  };

  bindVal("play-res", "resolution", "cfg-resolution");
  bindVal("cfg-resolution", "resolution", "play-res");
  bindChk("play-6gb", "optimize_6gb_vram", "cfg-6gb");
  bindChk("cfg-6gb", "optimize_6gb_vram", "play-6gb");
  for (const id6gb of ["play-6gb", "cfg-6gb"]) {
    document.getElementById(id6gb)?.addEventListener("change", async (e) => {
      if (e.target.checked && !cfg.streamline_vram_guard) {
        cfg.streamline_vram_guard = true;
        setChk("cfg-sl-vram-guard", true);
        await persistConfig();
      }
    });
  }
  bindChk("play-12gb", "whiskey_low_ram_12gb", "cfg-12gb");
  bindChk("cfg-12gb", "whiskey_low_ram_12gb", "play-12gb");
  bindChk("play-skip-intro", "skip_intro", "cfg-skip-intro");
  bindChk("cfg-skip-intro", "skip_intro", "play-skip-intro");

  bindChk("cfg-stretch", "stretch");
  bindChk("cfg-hdr", "hdr");
  bindVal("cfg-hdr-pw", "hdr_paper_white");
  bindVal("cfg-object-lod", "object_lod");
  bindVal("cfg-crowd-density", "crowd_density");
  bindVal("cfg-traffic-density", "traffic_density");
  bindVal("cfg-mb-limit", "motion_blur_limit");
  bindVal("cfg-mb-scale", "motion_blur_scale");
  bindVal("cfg-exposure", "exposure");
  bindVal("cfg-gamma", "gamma");
  bindVal("cfg-sync-interval", "sync_interval");
  bindVal("cfg-color-filter", "color_filter");
  bindVal("cfg-hud-place", "hud_placement");
  bindVal("cfg-hud-scale", "hud_scale");
  bindVal("cfg-panel-corner", "panel_corner");
  bindVal("cfg-panel-scale", "panel_scale");
  bindVal("cfg-panel-opacity", "panel_opacity");
  bindVal("cfg-panel-color", "panel_color");
  bindVal("cfg-f10-style", "f10_style");
  bindChk("cfg-panel-small-detail", "panel_small_detail");
  bindChk("cfg-advisor", "advisor");

  bindVal("cfg-upscaler-scale", "upscaler_scale");
  bindVal("cfg-scaling-mode", "scaling_mode");
  bindVal("cfg-dlss-preset", "dlss_preset");
  bindVal("cfg-sharpening", "sharpening");
  document.querySelectorAll('.seg-group[data-bind="console"] .seg-btn[data-val="ps5-pro"]').forEach((btn) => {
    btn.addEventListener("click", () => {
      const vramGb = (sysInfo?.gpu_vram_mb || 0) / 1024;
      if (vramGb > 0 && vramGb < 11.5) {
        showToast(
          cfg.ui_lang === "id"
            ? `Peringatan: Profil PS5 Pro butuh GPU ≥12 GB VRAM (GPU kamu ${vramGb.toFixed(1)} GB). Pilih Series S agar stabil.`
            : `Warning: PS5 Pro profile needs ≥12 GB VRAM (detected ${vramGb.toFixed(1)} GB). Series S is recommended.`,
          5500
        );
      }
    });
  });
  bindVal("cfg-fg-gen", "frame_generator");
  bindVal("cfg-fg-backend", "fg_backend");
  bindVal("cfg-fg-camera", "fg_camera");
  bindChk("cfg-mfg", "mfg_unlocker", "addon-mfg-toggle");
  bindChk("addon-mfg-toggle", "mfg_unlocker", "cfg-mfg");
  document.getElementById("cfg-mfg")?.addEventListener("change", applyEditionAndLocks);
  document.getElementById("addon-mfg-toggle")?.addEventListener("change", applyEditionAndLocks);
  for (const chkId of ["cfg-mfg", "addon-mfg-toggle"]) {
    const sw = document.getElementById(chkId)?.closest(".switch");
    if (!sw) continue;
    sw.addEventListener("click", (e) => {
      if (!sw.classList.contains("switch-locked")) return;
      e.preventDefault();
      sw.classList.remove("lock-bump");
      void sw.offsetWidth;
      sw.classList.add("lock-bump");
      showToast(
        sw.dataset.lockTip || (cfg.ui_lang === "id"
          ? "Download MFG Unlocker dulu di tab Add-ons."
          : "Download MFG Unlocker first in the Add-ons tab."),
        3500
      );
    });
  }
  bindChk("cfg-frame-warp", "frame_warp");
  bindVal("cfg-frame-warp-reach", "frame_warp_reach");
  bindVal("cfg-frame-warp-edge-pad", "frame_warp_edge_pad");
  bindChk("cfg-neural-rendering", "neural_rendering");
  bindVal("cfg-neural-rendering-scale", "neural_rendering_scale");
  document.getElementById("btn-install-latewarp")?.addEventListener("click", async () => {
    const btn = document.getElementById("btn-install-latewarp");
    if (btn.disabled || btn.classList.contains("loading")) return;
    btn.disabled = true;
    btn.classList.add("loading");
    logEvent("info", "Installing NVIDIA Reflex 2 runtime (nvngx_latewarp.dll)...");
    try {
      const res = await invoke("install_latewarp_runtime", { runtimeRoot: cfg.runtime_root });
      logEvent(res.ok ? "info" : "error", res.message);
      showToast(res.message, 5000);
    } catch (err) {
      const msg = err?.message || String(err || "Install failed");
      logEvent("error", `Reflex 2 install failed: ${msg}`);
      showToast(msg, 5000);
    } finally {
      btn.classList.remove("loading");
      btn.disabled = false;
    }
    refreshSystemInfo().catch(() => {});
  });
  bindChk("addon-vise-toggle", "vise_enabled");
  document.getElementById("addon-ultimate-toggle")?.addEventListener("change", async (e) => {
    cfg.unlock_ultimate_edition = e.target.checked;
    cfg.unlock_dlc = false;
    logEvent("info", `Owned Editions: Ultimate Edition Upgrade (9PN4LLBR8RCH) = ${cfg.unlock_ultimate_edition ? "ON" : "OFF"}`);
    await persistConfig();
  });
  document.getElementById("addon-vice-toggle")?.addEventListener("change", async (e) => {
    cfg.unlock_vice_pack = e.target.checked;
    cfg.unlock_dlc = false;
    logEvent("info", `Owned Editions: Vintage Vice City Pack (9PLVSSH8849X) = ${cfg.unlock_vice_pack ? "ON" : "OFF"}`);
    await persistConfig();
  });

  bindVal("cfg-prompts", "prompts");
  bindVal("cfg-mouse-sens", "mouse_sens");
  bindChk("cfg-invert-y", "invert_y");
  bindChk("cfg-wheel-invert", "wheel_invert");
  bindChk("cfg-hide-cursor", "hide_pad_cursor");
  bindChk("cfg-dualsense", "dualsense");
  bindVal("cfg-ds-strength", "ds_trigger_strength");
  bindVal("cfg-ds-lightbar", "ds_lightbar");
  bindVal("cfg-haptics-gain", "haptics_gain");

  bindVal("cfg-gamedir", "game_dir");
  bindChk("cfg-first-person", "first_person");
  bindVal("cfg-fp-fov", "first_person_fov");
  bindChk("cfg-trainer", "trainer");
  bindChk("cfg-weather-fix", "weather_fix");
  bindChk("cfg-rain-fix", "rain_fix");
  bindVal("cfg-language", "language");
  bindChk("cfg-check-updates-start", "check_updates_at_start");
  bindVal("cfg-runtimeroot", "runtime_root");
  bindVal("cfg-cachedir", "cache_dir");
  bindVal("cfg-datadir", "data_dir");
  bindVal("cfg-streamlinedir", "streamline_dir");
  bindVal("cfg-controlsini", "controls_ini");

  bindChk("cfg-ui-half", "ui_half_res");
  bindChk("cfg-vol-low", "vol_raymarch_low");
  bindChk("cfg-alpha-low", "alpha_trans_low");
  bindChk("cfg-rt-fast", "rt_fast_trace");
  bindChk("cfg-keep-drawn", "keep_drawn_pipelines");
  bindChk("cfg-anti-freeze", "anti_freeze_wait");
  bindChk("cfg-sl-vram-guard", "streamline_vram_guard");
  bindChk("cfg-amd-rt-min", "amd_rt_min_preset");
  bindChk("cfg-async-heap-reap", "async_heap_reap");
  bindChk("cfg-dstorage-burst", "dstorage_burst");
  bindChk("cfg-vrs-enabled", "vrs_enabled");
  bindVal("cfg-inflate-mb", "inflate_cache_mb");
  bindVal("cfg-kept-mips", "kept_mips_mb");
  bindVal("cfg-stream-budget", "stream_budget");
  bindVal("cfg-card-budget", "card_budget");
  bindChk("cfg-nvapi-cvv", "nvapi_cvv");
  bindVal("cfg-dstorage-cache", "dstorage_cache_gb");
  bindVal("cfg-pipeline-workers", "pipeline_workers");
  bindVal("cfg-xma-buffer", "xma_audio_buffer_ms");

  const gameLocaleEl = document.getElementById("cfg-game-locale");
  if (gameLocaleEl) {
    gameLocaleEl.addEventListener("change", async () => {
      const newLocale = gameLocaleEl.value;
      const oldLocale = prevGameLocale || "auto";
      const statusEl = document.getElementById("id-auto-status");
      if (!invoke) {
        cfg.game_locale = newLocale;
        prevGameLocale = newLocale;
        return;
      }
      const needsSync =
        newLocale.toLowerCase() === "id-id" || oldLocale.toLowerCase() === "id-id";
      if (!needsSync) {
        cfg.game_locale = newLocale;
        prevGameLocale = newLocale;
        await persistConfig();
        await refreshIndonesianPackStatus();
        return;
      }
      gameLocaleEl.disabled = true;
      if (statusEl) {
        statusEl.hidden = false;
        statusEl.textContent =
          newLocale.toLowerCase() === "id-id"
            ? (cfg.ui_lang === "id"
                ? "Mengunduh & memasang Subtitle Indonesia R709 otomatis (Sub by Arie Azhari)…"
                : "Downloading & applying Bahasa Indonesia R709 automatically (Sub by Arie Azhari)…")
            : (cfg.ui_lang === "id"
                ? "Memulihkan file subtitle asli otomatis…"
                : "Restoring original subtitles automatically…");
      }
      try {
        const res = await invoke("sync_game_locale_pack", {
          runtimeRoot: cfg.runtime_root,
          gameDir: cfg.game_dir,
          locale: newLocale,
        });
        if (res.ok) {
          cfg.game_locale = newLocale;
          prevGameLocale = newLocale;
          await persistConfig();
          showToast(res.message, 4500);
        } else {
          cfg.game_locale = oldLocale;
          setVal("cfg-game-locale", oldLocale);
          syncCustomDropdowns();
          showToast(res.message, 5500);
        }
      } catch (e) {
        cfg.game_locale = oldLocale;
        setVal("cfg-game-locale", oldLocale);
        syncCustomDropdowns();
        showToast(`Language switch failed: ${e}`, 5000);
      } finally {
        gameLocaleEl.disabled = false;
        await refreshIndonesianPackStatus();
      }
    });
  }
  bindChk("cfg-no-tearing", "no_tearing");
  bindVal("cfg-extra", "extra_switches");
  bindChk("cfg-glass", "glass_ui");

  // Info (i) buttons: hover + click-to-pin
  document.querySelectorAll(".info-btn").forEach((btn) => {
    btn.addEventListener("mouseenter", () => {
      if (!pinnedInfoBtn) showInfoPopover(btn);
    });
    btn.addEventListener("mouseleave", hideInfoPopover);
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      if (pinnedInfoBtn === btn) {
        btn.classList.remove("active");
        pinnedInfoBtn = null;
        hideInfoPopover();
      } else {
        if (pinnedInfoBtn) pinnedInfoBtn.classList.remove("active");
        pinnedInfoBtn = btn;
        btn.classList.add("active");
        showInfoPopover(btn);
      }
    });
  });
  document.addEventListener("click", () => {
    if (pinnedInfoBtn) {
      pinnedInfoBtn.classList.remove("active");
      pinnedInfoBtn = null;
      hideInfoPopover();
    }
  });

  // Clear stale runtime state on startup, keep live launcher diagnostics visible
  consoleTelemetry = null;
  lastLogKey = "";
  consoleLoadAll = false;
  sessionHasLogs = true;
  logEvent("info", `Whiskey Launcher initialized (runtime=${cfg.runtime_root || "auto"}, game=${cfg.game_dir || "unset"})`);
  renderConsole();

  // Poll game process every 2s so force-closing via End task / Close window flips Stop -> Play automatically,
  // and trigger a live silent update check as soon as the user exits the game and returns to Whiskey.
  if (invoke) {
    setInterval(async () => {
      try {
        const running = await invoke("is_game_running");
        const justExited = wasGameRunning && !running;
        wasGameRunning = running;
        const stopBtn = document.getElementById("btn-stop");
        const playBtn = document.getElementById("btn-play");
        if (stopBtn && playBtn) {
          stopBtn.hidden = !running;
          playBtn.hidden = running;
        }
        if (justExited) {
          try {
            cfg = await invoke("load_config");
            populateForm();
          } catch {}
          if (cfg.check_updates_at_start !== false) {
            openUpdateCheck(true, true);
          }
        }
      } catch {}
    }, 2000);

    // Zero-lag live Console auto-refresh (1.5s, only while Console tab is visible & active)
    setInterval(() => {
      if (document.hidden || !sessionHasLogs) return;
      const view = document.getElementById("tab-console");
      if (view && view.classList.contains("active")) {
        reloadLog(false);
      }
    }, 1500);

    // Live update check when returning focus to Whiskey (5-minute cooldown) or every 15 minutes while idle
    window.addEventListener("focus", () => {
      if (!wasGameRunning && cfg.check_updates_at_start !== false) {
        openUpdateCheck(true, false);
      }
    });
    setInterval(() => {
      if (!wasGameRunning && cfg.check_updates_at_start !== false) {
        openUpdateCheck(true, false);
      }
    }, 900000);
  }

  // Play / Stop / Prepare Shaders
  document.getElementById("btn-play").addEventListener("click", async () => {
    await persistConfig();
    consoleTelemetry = null;
    lastLogKey = "";
    consoleLoadAll = false;
    sessionHasLogs = true;
    logEvent("info", `Launching game (${cfg.console}, ${cfg.resolution}, ${cfg.upscaler}, FG=${cfg.frame_gen}/${cfg.fg_backend || "ngx"}, crowd=${cfg.crowd_density || "100%"}, traffic=${cfg.traffic_density || "100%"})`);
    renderConsole();
    const res = await invoke("launch_game", { cfg });
    logEvent(res.ok ? "info" : "error", `Launch result: ${res.message}`);
    showToast(res.message);
    await refreshSystemInfo();
  });

  document.getElementById("btn-stop").addEventListener("click", async () => {
    logEvent("info", "Stopping runtime process...");
    const res = await invoke("stop_game");
    logEvent(res.ok ? "info" : "error", `Stop result: ${res.message}`);
    showToast(res.message);
    await refreshSystemInfo();
  });

  document.getElementById("btn-prepare-shaders").addEventListener("click", openPrepareShaders);

  // Quick & System buttons
  document.getElementById("btn-trim-ram").addEventListener("click", () => runSystemFix("trim_ram"));
  document.getElementById("btn-refresh-sys").addEventListener("click", refreshSystemInfo);
  document.getElementById("btn-open-pf-quick").addEventListener("click", () => runSystemFix("open_pagefile"));
  document.getElementById("btn-open-pf-sys").addEventListener("click", () => runSystemFix("open_pagefile"));
  document.getElementById("btn-apply-pf").addEventListener("click", async () => {
    const driveLetter = document.getElementById("pf-drive-select").value;
    const sizeGb = parseInt(document.getElementById("pf-size-select").value, 10) || 0;
    const btn = document.getElementById("btn-apply-pf");
    btn.classList.add("loading");
    logEvent("info", `Applying pagefile: ${driveLetter}: ${sizeGb === 0 ? "System Managed" : sizeGb + " GB"}`);
    const res = await invoke("apply_pagefile_setting", { driveLetter, sizeGb });
    logEvent(res.ok ? "info" : "error", `apply_pagefile_setting: ${res.message}`);
    btn.classList.remove("loading");
    showToast(res.message);
    await refreshSystemInfo();
  });
  document.getElementById("btn-sys-recheck").addEventListener("click", refreshSystemInfo);
  document.getElementById("btn-sys-apply-all").addEventListener("click", async () => {
    await runSystemFix("apply_whiskey_6_12");
    await runSystemFix("set_high_perf_gpu");
    await runSystemFix("trim_ram");
  });

  document.getElementById("btn-heap-1024").addEventListener("click", () => runSystemFix("set_heap_2048"));
  document.getElementById("btn-gpu-pref").addEventListener("click", () => runSystemFix("set_high_perf_gpu"));

  // Native Explorer Folder / File Pickers
  const wireFolderPicker = (btnId, key, title) => {
    document.getElementById(btnId).addEventListener("click", async () => {
      const dir = await invoke("pick_folder", { title, initialDir: cfg[key] || cfg.runtime_root });
      if (dir) {
        cfg[key] = dir;
        populateForm();
        await persistConfig();
        await refreshSystemInfo();
      }
    });
  };
  document.getElementById("btn-pick-game").addEventListener("click", pickAndResolveGameFolder);
  document.getElementById("btn-scan-game")?.addEventListener("click", (e) => {
    runAutoScanGame(true, e.currentTarget);
  });
  wireFolderPicker("btn-pick-runtime", "runtime_root", "Select Whiskey runtime folder");
  wireFolderPicker("btn-pick-cache", "cache_dir", "Select Shader Cache folder (reuse any existing cache)");
  wireFolderPicker("btn-pick-data", "data_dir", "Select Data & Saves folder");
  wireFolderPicker("btn-pick-streamline", "streamline_dir", "Select Streamline folder");

  document.getElementById("btn-clear-cache-path").addEventListener("click", async () => {
    cfg.cache_dir = "";
    populateForm();
    await persistConfig();
    await refreshSystemInfo();
    showToast("Shader cache reset to default folder");
  });
  document.getElementById("btn-clear-data-path").addEventListener("click", async () => {
    cfg.data_dir = "";
    populateForm();
    await persistConfig();
    showToast("Data folder reset to default");
  });

  document.getElementById("btn-pick-controlsini")?.addEventListener("click", async () => {
    const f = await invoke("pick_file", {
      title: "Select controls.ini",
      filterName: "INI Config",
      extensions: ["ini"],
      initialDir: cfg.runtime_root,
    });
    if (f) {
      cfg.controls_ini = f;
      populateForm();
      await persistConfig();
    }
  });

  document.getElementById("btn-open-cache-exp").addEventListener("click", async () => {
    const target = cfg.cache_dir?.trim() || `${cfg.runtime_root}\\cache`;
    await invoke("open_in_explorer", { path: target });
  });
  document.getElementById("btn-clean-cache").addEventListener("click", async () => {
    const res = await invoke("clean_old_cache", { runtimeRoot: cfg.runtime_root, cacheDir: cfg.cache_dir || "" });
    logEvent(res.ok ? "info" : "error", `Clean Temp Cache: ${res.message}`);
    showToast(res.message);
    await refreshSystemInfo();
  });
  document.getElementById("btn-clear-shader-cache")?.addEventListener("click", async () => {
    const ok = window.confirm(
      cfg.ui_lang === "id"
        ? "Hapus semua cache shader & pipeline? Save game TIDAK akan terhapus, tapi kamu perlu klik Prepare Shaders lagi."
        : "Delete all compiled shader & pipeline caches? Your save games are safe, and you can re-run Prepare Shaders anytime."
    );
    if (!ok) return;
    logEvent("warn", "Clearing shader & pipeline cache...");
    const res = await invoke("clear_shader_cache", { runtimeRoot: cfg.runtime_root, cacheDir: cfg.cache_dir || "" });
    logEvent(res.ok ? "info" : "error", `Clear Shader Cache: ${res.message}`);
    showToast(res.message, 5500);
    await refreshSystemInfo();
  });

  // Add-ons actions: Install/Update directly from GitHub Releases + Custom Add-ons via Windows Explorer
  const wireAddon = (id) => {
    const installBtn = document.getElementById(`btn-${id}-install`);
    installBtn.addEventListener("click", async () => {
      if (installBtn.disabled || installBtn.classList.contains("loading")) return;
      const prevLabel = installBtn.textContent.trim();
      const wasUpdate = prevLabel.toLowerCase() === "update" || prevLabel.toLowerCase() === t("update").toLowerCase();
      installBtn.disabled = true;
      installBtn.classList.add("loading");
      installBtn.innerHTML = `<span class="spinner"></span><span>${wasUpdate ? t("updating") : t("installing")}</span>`;
      let res = null;
      try {
        res = await invoke("update_addon_online", { runtimeRoot: cfg.runtime_root, addonId: id });
        logEvent(res.ok ? "info" : "error", `Add-on ${id}: ${res.message}`);
        showToast(res.message, 4500);
        if (id === "mfg" && res.ok) {
          mfgInstalledKnown = true;
          if (lastSysInfo) lastSysInfo.mfg_installed = true;
          cfg.mfg_unlocker = true;
          setChk("cfg-mfg", true);
          setChk("addon-mfg-toggle", true);
          syncSegGroups();
          applyEditionAndLocks();
          await persistConfig();
        }
      } catch (err) {
        const msg = err?.message || String(err || "Install failed");
        logEvent("error", `Add-on ${id} exception: ${msg}`);
        showToast(msg, 5000);
      } finally {
        installBtn.classList.remove("loading");
        installBtn.disabled = false;
        installBtn.textContent = (res?.ok || wasUpdate) ? t("update") : t("install");
      }
      try {
        await refreshAddons();
      } catch {}
      // Refresh slower WMI system info without blocking button completion
      refreshSystemInfo().catch(() => {});
    });

    document.getElementById(`btn-${id}-verify`).addEventListener("click", async () => {
      const res = await invoke("verify_addon", { runtimeRoot: cfg.runtime_root, addonId: id });
      showToast(res.message);
    });

    const removeBtn = document.getElementById(`btn-${id}-remove`);
    removeBtn.addEventListener("click", async () => {
      if (removeBtn.disabled) return;
      removeBtn.disabled = true;
      try {
        const res = await invoke("remove_addon", { runtimeRoot: cfg.runtime_root, addonId: id });
        logEvent(res.ok ? "info" : "warn", `Remove add-on ${id}: ${res.message}`);
        showToast(res.message);
        if (id === "mfg" && res.ok) {
          mfgInstalledKnown = false;
          if (lastSysInfo) lastSysInfo.mfg_installed = false;
          cfg.mfg_unlocker = false;
          if (["3x", "4x", "5x"].includes(cfg.frame_gen)) {
            cfg.frame_gen = "2x";
          }
          setChk("cfg-mfg", false);
          setChk("addon-mfg-toggle", false);
          syncSegGroups();
          applyEditionAndLocks();
          await persistConfig();
        }
      } catch (err) {
        const msg = err?.message || String(err || "Remove failed");
        logEvent("error", `Remove add-on ${id} exception: ${msg}`);
        showToast(msg, 4500);
      } finally {
        removeBtn.disabled = false;
      }
      try {
        await refreshAddons();
      } catch {}
      refreshSystemInfo().catch(() => {});
    });
  };
  wireAddon("mfg");
  wireAddon("vise");

  document.getElementById("btn-add-custom-addon").addEventListener("click", async () => {
    const f = await invoke("pick_file", {
      title: "Select custom add-on package (.zip, .dll, or .asi)",
      filterName: "Add-on Package",
      extensions: ["zip", "dll", "asi"],
      initialDir: "D:\\",
    });
    if (!f) return;
    const res = await invoke("add_custom_addon", { runtimeRoot: cfg.runtime_root, filePath: f });
    showToast(res.message);
    await refreshAddons();
  });
  document.getElementById("btn-refresh-addons").addEventListener("click", refreshAddons);

  // Saves actions
  document.getElementById("btn-open-saves-exp").addEventListener("click", async () => {
    const base = cfg.data_dir?.trim() || `${cfg.runtime_root}\\data`;
    await invoke("open_in_explorer", { path: `${base}\\7952987A\\saves` });
  });
  document.getElementById("btn-backup-saves").addEventListener("click", async () => {
    const res = await invoke("backup_saves", { runtimeRoot: cfg.runtime_root, dataDir: cfg.data_dir || "" });
    showToast(res.message);
    await refreshSaves();
  });
  document.getElementById("btn-import-saves").addEventListener("click", async () => {
    const dir = await invoke("pick_folder", {
      title: "Select launcher folder, data folder, or 7952987A profile folder",
      initialDir: "D:\\",
    });
    if (!dir) return;
    const res = await invoke("import_saves", {
      runtimeRoot: cfg.runtime_root,
      dataDir: cfg.data_dir || "",
      sourceProfileDir: dir,
    });
    showToast(res.message);
    await refreshSaves();
  });

  // Console actions
  document.querySelectorAll("#console-filter-group .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      logFilter = btn.dataset.filter;
      document.querySelectorAll("#console-filter-group .seg-btn").forEach((b) => b.classList.toggle("active", b === btn));
      renderConsole();
    });
  });
  document.getElementById("btn-reload-log").addEventListener("click", () => reloadLog(true));
  document.getElementById("console-search")?.addEventListener("input", (e) => {
    consoleSearchQuery = e.target.value || "";
    renderConsole();
  });
  document.getElementById("btn-load-full-log")?.addEventListener("click", async () => {
    consoleLoadAll = true;
    await reloadLog(true);
    showToast(cfg.ui_lang === "id" ? "Menampilkan seluruh baris play.log" : "Loaded full play.log");
  });
  document.getElementById("btn-copy-summary")?.addEventListener("click", async () => {
    if (!consoleTelemetry) await reloadLog(true);
    const txt = consoleTelemetry?.diagnostic_summary || "No play.log telemetry yet.";
    try {
      await navigator.clipboard.writeText(txt);
      showToast(cfg.ui_lang === "id" ? "Ringkasan diagnostik disalin ke clipboard" : "Diagnostic summary copied to clipboard");
    } catch {
      showToast(cfg.ui_lang === "id" ? "Gagal menyalin ringkasan" : "Failed to copy summary");
    }
  });
  document.getElementById("btn-open-logs-exp").addEventListener("click", async () => {
    await invoke("open_in_explorer", { path: `${cfg.runtime_root}\\logs` });
  });
  document.getElementById("btn-save-logs").addEventListener("click", async () => {
    const launcherLog = launcherLogLines.join("\r\n");
    const res = await invoke("save_logs_as", { runtimeRoot: cfg.runtime_root, launcherLog });
    logEvent(res.ok ? "info" : "warn", `Save Logs: ${res.message}`);
    if (res.message !== "Save cancelled") showToast(res.message);
  });

  // Reset buttons
  document.getElementById("btn-reset-graphics").addEventListener("click", async () => {
    Object.assign(cfg, {
      resolution: "1920x1080", display_mode: "borderless", stretch: false, hdr: false,
      hdr_paper_white: "150", hud_placement: "default", hud_scale: "default",
      perf_overlay: "0", panel_corner: "top-left", panel_scale: "100",
      panel_opacity: "75", panel_color: "whiskey", advisor: true,
      texture_detail: "full", crowd_density: "100%", traffic_density: "100%", motion_blur: "default", exposure: "default", color_filter: "default",
    });
    populateForm();
    await persistConfig();
    showToast("Graphics settings reset to defaults");
  });

  document.getElementById("btn-reset-appearance").addEventListener("click", async () => {
    Object.assign(cfg, {
      theme: "dark", accent: "amber", radius: "rounded",
      density: "comfortable", font_scale: "100", glass_ui: true,
    });
    populateForm();
    await persistConfig();
    showToast("Appearance reset to Whiskey defaults");
  });

  // Sidebar footer: Update Popover & GitHub
  wirePaketBUx();
  document.getElementById("btn-check-update-folders").addEventListener("click", () => openUpdateCheck(false));
  const btnRunWiz = document.getElementById("btn-run-setup-wizard");
  if (btnRunWiz) btnRunWiz.addEventListener("click", () => openSetupWizard(true));
  document.getElementById("btn-kofi")?.addEventListener("click", async () => {
    await invoke("open_url", { url: "https://ko-fi.com/imlucyfer" });
  });
  document.getElementById("btn-github").addEventListener("click", async () => {
    await invoke("open_url", { url: "https://github.com/thelucyyferr/whiskey" });
  });

  // Auto-open First-Time Setup Wizard when brand-new user hasn't configured game_dir yet
  if (invoke && !cfg.has_configured && lastSysInfo && !lastSysInfo.game_found) {
    openSetupWizard(false);
  }
}

// ==================== SHOW CHANGED SLIDE-OVER SHEET, SPLIT PLAY, UPDATER, SETUP WIZARD ====================
const WHISKEY_TRACKED_DEFAULTS = [
  ["resolution", "Resolution", "1920x1080", "Graphics", "graphics"],
  ["display_mode", "Display Mode", "borderless", "Graphics", "graphics"],
  ["console", "Console Profile", "series-s", "Graphics", "graphics"],
  ["fps_cap", "FPS Cap", "30", "Graphics", "graphics"],
  ["texture_detail", "Texture Detail", "full", "Graphics", "graphics"],
  ["crowd_density", "Crowd Density", "100%", "Graphics", "graphics"],
  ["traffic_density", "Traffic Density", "100%", "Graphics", "graphics"],
  ["upscaler", "Upscaler", "dlss", "Upscaling & FG", "upscaling"],
  ["upscaler_scale", "Upscaler Scale", "default", "Upscaling & FG", "upscaling"],
  ["dlss_preset", "DLSS Model Preset", "K", "Upscaling & FG", "upscaling"],
  ["sharpening", "Sharpening", "0.3", "Upscaling & FG", "upscaling"],
  ["frame_gen", "Frame Generation", "off", "Upscaling & FG", "upscaling"],
  ["fg_backend", "Frame Gen Backend", "ngx", "Upscaling & FG", "upscaling"],
  ["reflex", "NVIDIA Reflex", "on", "Upscaling & FG", "upscaling"],
  ["mfg_unlocker", "MFG Unlocker", false, "Upscaling & FG", "upscaling"],
  ["frame_warp", "Reflex 2 Frame Warp", false, "Upscaling & FG", "upscaling"],
  ["optimize_6gb_vram", "6 GB VRAM Optimization", false, "Whiskey Tuning", "tuning"],
  ["ui_half_res", "UI Half-Res Targets", false, "Whiskey Tuning", "tuning"],
  ["shader_rt_profile", "Shader & RT Profile", "stock", "Whiskey Tuning", "tuning"],
  ["vol_raymarch_low", "Lower Volumetric Raymarch", false, "Whiskey Tuning", "tuning"],
  ["alpha_trans_low", "Lower Alpha Transmission", false, "Whiskey Tuning", "tuning"],
  ["rt_fast_trace", "RT Fast-Trace TLAS", false, "Whiskey Tuning", "tuning"],
  ["vrs_enabled", "Variable-Rate Shading (VRS)", false, "Whiskey Tuning", "tuning"],
  ["keep_drawn_pipelines", "Keep Drawn Pipelines", false, "Whiskey Tuning", "tuning"],
  ["anti_freeze_wait", "Anti-Freeze Shader Wait", false, "Whiskey Tuning", "tuning"],
  ["streamline_vram_guard", "6 GB VRAM Anti-Spill Guard", false, "Whiskey Tuning", "tuning"],
  ["async_heap_reap", "Background GPU Heap Teardown", false, "Whiskey Tuning", "tuning"],
  ["dstorage_burst", "DirectStorage Burst Unpack", false, "Whiskey Tuning", "tuning"],
  ["whiskey_low_ram_12gb", "Whiskey <=12 GB RAM Mode", false, "Whiskey Tuning", "tuning"],
  ["kept_mips_mb", "Kept Mips VRAM Cap", "Auto", "Whiskey Tuning", "tuning"],
  ["dstorage_cache_gb", "DirectStorage NVMe Cache", "Auto", "Whiskey Tuning", "tuning"],
  ["force_af", "Force Anisotropic Filtering", "16", "Advanced", "advanced"],
  ["no_tearing", "Disable DXGI Tearing", false, "Advanced", "advanced"],
  ["after_launch", "After Launch Behavior", "minimize", "Advanced", "advanced"],
  ["extra_switches", "Extra Environment Switches", "", "Advanced", "advanced"],
];

let changedFilterCat = "All";

function escChanged(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

function getChangedSettings() {
  const out = [];
  for (const [key, label, defVal, cat, subtab] of WHISKEY_TRACKED_DEFAULTS) {
    const cur = cfg[key];
    const isBool = typeof defVal === "boolean";
    const changed = isBool ? Boolean(cur) !== defVal : String(cur ?? defVal) !== String(defVal);
    if (changed) {
      out.push({ key, label, defVal, cat, subtab, cur: isBool ? Boolean(cur) : String(cur ?? "") });
    }
  }
  return out;
}

function closeChangedSheet() {
  const drawer = document.getElementById("changed-drawer");
  const backdrop = document.getElementById("changed-backdrop");
  const btn = document.getElementById("btn-show-changed");
  if (drawer) drawer.hidden = true;
  if (backdrop) backdrop.hidden = true;
  if (btn) btn.classList.remove("active");
}

function updateChangedBadge() {
  const list = getChangedSettings();
  const badge = document.getElementById("changed-count");
  if (badge) badge.textContent = String(list.length);
  const pill = document.getElementById("changed-sheet-count");
  if (pill) pill.textContent = String(list.length);
  const drawer = document.getElementById("changed-drawer");
  if (drawer && !drawer.hidden) renderChangedDrawer();
}

function renderChangedDrawer() {
  const listEl = document.getElementById("changed-list");
  const filterEl = document.getElementById("changed-filter-bar");
  const pill = document.getElementById("changed-sheet-count");
  if (!listEl) return;
  const items = getChangedSettings();
  if (pill) pill.textContent = String(items.length);

  // Build category filter chips
  const counts = { All: items.length };
  for (const it of items) counts[it.cat] = (counts[it.cat] || 0) + 1;
  if (!counts[changedFilterCat]) changedFilterCat = "All";
  if (filterEl) {
    filterEl.innerHTML = "";
    const cats = ["All", ...Object.keys(counts).filter((c) => c !== "All")];
    for (const c of cats) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "changed-chip" + (c === changedFilterCat ? " active" : "");
      chip.textContent = `${c} (${counts[c]})`;
      chip.addEventListener("click", () => {
        changedFilterCat = c;
        renderChangedDrawer();
      });
      filterEl.appendChild(chip);
    }
    filterEl.hidden = items.length === 0;
  }

  const visible = changedFilterCat === "All" ? items : items.filter((i) => i.cat === changedFilterCat);
  if (!visible.length) {
    listEl.innerHTML = `<div class="changed-empty">All settings are currently at Whiskey defaults.</div>`;
    return;
  }
  listEl.innerHTML = "";
  const fmt = (v) => (typeof v === "boolean" ? (v ? "ON" : "OFF") : (v === "" ? "(empty)" : String(v)));
  for (const it of visible) {
    const row = document.createElement("div");
    row.className = "changed-item";
    row.innerHTML = `
      <div class="changed-item-main" title="Jump to ${escChanged(it.cat)}">
        <div class="changed-item-top">
          <span class="changed-item-name">${escChanged(it.label)}</span>
          <span class="changed-item-cat">${escChanged(it.cat)}</span>
        </div>
        <div class="changed-item-diff">
          <span class="changed-def">${escChanged(fmt(it.defVal))}</span>
          <span class="changed-arrow">→</span>
          <span class="changed-now">${escChanged(fmt(it.cur))}</span>
        </div>
      </div>
      <button type="button" class="btn-undo-item">Undo</button>
    `;
    row.querySelector(".changed-item-main").addEventListener("click", () => {
      switchTab("settings");
      switchSubtab(it.subtab);
      closeChangedSheet();
    });
    row.querySelector(".btn-undo-item").addEventListener("click", async (e) => {
      e.stopPropagation();
      cfg[it.key] = it.defVal;
      populateForm();
      await persistConfig();
      updateChangedBadge();
      showToast(`Reset ${it.label} to default`);
    });
    listEl.appendChild(row);
  }
}

let autoLaunchAfterPrepareTimer = null;

async function startPrepareAndPlay() {
  await openPrepareShaders();
  showToast("Preparing shaders — game will launch automatically when done!", 4500);
  if (autoLaunchAfterPrepareTimer) clearInterval(autoLaunchAfterPrepareTimer);
  autoLaunchAfterPrepareTimer = setInterval(async () => {
    try {
      const st = await invoke("get_prepare_status");
      if (!st || !st.running) {
        clearInterval(autoLaunchAfterPrepareTimer);
        autoLaunchAfterPrepareTimer = null;
        if (st && st.done && !st.failed) {
          document.getElementById("btn-play")?.click();
        }
      }
    } catch {
      clearInterval(autoLaunchAfterPrepareTimer);
      autoLaunchAfterPrepareTimer = null;
    }
  }, 2000);
}

let swStep = 1;
function renderWizardStep() {
  for (let i = 1; i <= 3; i++) {
    const p = document.getElementById(`sw-pane-${i}`);
    const ind = document.getElementById(`sw-ind-${i}`);
    if (p) p.hidden = i !== swStep;
    if (ind) ind.classList.toggle("active", i === swStep);
  }
  const back = document.getElementById("sw-back");
  const next = document.getElementById("sw-next");
  if (back) back.hidden = swStep === 1;
  if (next) next.textContent = swStep === 3 ? "Finish & Open Whiskey" : "Next →";
  if (swStep === 1) {
    const inp = document.getElementById("sw-game-dir");
    if (inp) inp.value = cfg.game_dir || "";
    const st = document.getElementById("sw-game-status");
    if (st && lastSysInfo) {
      st.className = "sw-status" + (lastSysInfo.game_found ? " ok" : "");
      st.textContent = lastSysInfo.game_found
        ? "✓ game_scarlett_master.exe detected and ready!"
        : "game_scarlett_master.exe not found yet — click Browse or Auto-Scan.";
    }
  } else if (swStep === 2 && lastSysInfo) {
    const box = document.getElementById("sw-hw-box");
    const rec = computeRecommendedProfile(lastSysInfo);
    if (box) {
      box.innerHTML = `<strong>${lastSysInfo.gpu_name}</strong> (${lastSysInfo.gpu_vram_gb.toFixed(1)} GB VRAM)<br/>` +
        `${lastSysInfo.ram_total_gb.toFixed(1)} GB RAM · ${lastSysInfo.cpu_threads} Threads<br/>` +
        `<span style="color:var(--accent,#ebb134)">Recommended Profile: ${rec.tier}</span>`;
    }
  } else if (swStep === 3) {
    const sum = document.getElementById("sw-summary-box");
    if (sum) {
      sum.innerHTML = `Game Folder: <code>${cfg.game_dir || "Not set"}</code><br/>` +
        `Runtime Root: <code>${cfg.runtime_root || "Auto"}</code><br/>` +
        `Edition: <strong>${(lastSysInfo?.edition || "nvidia").toUpperCase()}</strong>`;
    }
  }
}

function openSetupWizard(force = false) {
  const modal = document.getElementById("setup-wizard");
  if (!modal) return;
  if (!force && cfg.has_configured) return;
  swStep = 1;
  modal.hidden = false;
  renderWizardStep();
}

function wirePaketBUx() {
  // 1. Show Changed Slide-Over Sheet
  const btnChanged = document.getElementById("btn-show-changed");
  const drawer = document.getElementById("changed-drawer");
  const backdrop = document.getElementById("changed-backdrop");
  if (btnChanged && drawer) {
    btnChanged.addEventListener("click", () => {
      const opening = drawer.hidden;
      drawer.hidden = !opening;
      if (backdrop) backdrop.hidden = !opening;
      btnChanged.classList.toggle("active", opening);
      if (opening) renderChangedDrawer();
    });
    document.getElementById("btn-close-changed")?.addEventListener("click", closeChangedSheet);
    backdrop?.addEventListener("click", closeChangedSheet);
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !drawer.hidden) closeChangedSheet();
    });
    document.getElementById("btn-reset-all-changed")?.addEventListener("click", async () => {
      for (const [key, , defVal] of WHISKEY_TRACKED_DEFAULTS) cfg[key] = defVal;
      populateForm();
      await persistConfig();
      updateChangedBadge();
      showToast("All tracked settings reset to defaults");
    });
    document.addEventListener("change", () => setTimeout(updateChangedBadge, 30));
    document.addEventListener("click", (e) => {
      if (e.target.closest?.(".seg-btn")) setTimeout(updateChangedBadge, 30);
    });
    updateChangedBadge();
  }

  // 2. Split-Button PLAY menu
  const btnCaret = document.getElementById("btn-play-menu");
  const playMenu = document.getElementById("play-menu");
  const closePlayMenu = () => {
    if (playMenu) playMenu.hidden = true;
    if (btnCaret) btnCaret.classList.remove("open");
  };
  if (btnCaret && playMenu) {
    btnCaret.addEventListener("click", (e) => {
      e.stopPropagation();
      const open = playMenu.hidden;
      playMenu.hidden = !open;
      btnCaret.classList.toggle("open", open);
    });
    document.getElementById("pm-play-now")?.addEventListener("click", () => {
      closePlayMenu();
      document.getElementById("btn-play")?.click();
    });
    document.getElementById("pm-prepare-play")?.addEventListener("click", () => {
      closePlayMenu();
      startPrepareAndPlay();
    });
    document.getElementById("pm-prepare-only")?.addEventListener("click", () => {
      closePlayMenu();
      openPrepareShaders();
    });
    document.getElementById("pm-launch-opts")?.addEventListener("click", () => {
      closePlayMenu();
      document.querySelector('.nav-item[data-tab="settings"]')?.click();
      setTimeout(() => document.querySelector('.subtab[data-subtab="advanced"]')?.click(), 40);
    });
    document.getElementById("pm-mods")?.addEventListener("click", () => {
      closePlayMenu();
      document.querySelector('.nav-item[data-tab="addons"]')?.click();
    });
  }

  // 3. Check Update opens unified Whiskey Updater + Version Vault (Rollback) popup
  document.getElementById("btn-check-update")?.addEventListener("click", () => {
    openUpdateCheck(false);
  });

  // Close Launch Deck on outside click
  document.addEventListener("click", (e) => {
    if (playMenu && !playMenu.hidden && !e.target.closest?.("#play-split-wrap")) closePlayMenu();
  });

  // 4. First-Time Setup Wizard wiring
  const wiz = document.getElementById("setup-wizard");
  if (wiz) {
    document.getElementById("sw-skip")?.addEventListener("click", async () => {
      cfg.has_configured = true;
      await persistConfig();
      wiz.hidden = true;
    });
    document.getElementById("sw-back")?.addEventListener("click", () => {
      if (swStep > 1) { swStep--; renderWizardStep(); }
    });
    document.getElementById("sw-next")?.addEventListener("click", async () => {
      if (swStep === 2 && document.getElementById("sw-apply-rec")?.checked && lastSysInfo) {
        const rec = computeRecommendedProfile(lastSysInfo);
        Object.assign(cfg, rec.patch);
        populateForm();
      }
      if (swStep < 3) {
        swStep++;
        renderWizardStep();
      } else {
        cfg.has_configured = true;
        await persistConfig();
        updateChangedBadge();
        wiz.hidden = true;
        showToast("Whiskey setup complete!");
      }
    });
    document.getElementById("sw-browse-game")?.addEventListener("click", async () => {
      const dir = await invoke("pick_folder", { title: "Select Game Folder (game_scarlett_master.exe)", initialDir: cfg.game_dir || "" });
      if (dir) {
        const resolved = await invoke("resolve_game_folder", { path: dir });
        cfg.game_dir = resolved || dir;
        await persistConfig();
        await refreshSystemInfo();
        renderWizardStep();
      }
    });
    document.getElementById("sw-autoscan-game")?.addEventListener("click", async () => {
      await runAutoScanGame(true);
      await refreshSystemInfo();
      renderWizardStep();
    });
  }
}

let prevGameLocale = "auto";

async function refreshIndonesianPackStatus() {
  const el = document.getElementById("id-auto-status");
  if (!el || !invoke) return;
  const isId = (cfg.game_locale || "auto").toLowerCase() === "id-id";
  if (!isId) {
    el.hidden = true;
    el.textContent = "";
    return;
  }
  try {
    const installed = await invoke("get_indonesian_pack_status", {
      gameDir: cfg.game_dir,
    });
    el.hidden = false;
    el.textContent = installed
      ? (cfg.ui_lang === "id"
          ? "✓ Subtitle Bahasa Indonesia R709 aktif (Sub by Arie Azhari)"
          : "✓ Bahasa Indonesia R709 active (Sub by Arie Azhari)")
      : (cfg.ui_lang === "id"
          ? "Akan otomatis diunduh & dipasang saat Play atau saat dipilih ulang"
          : "Will download & apply automatically on Play or re-select");
  } catch {
    el.hidden = true;
  }
}

window.addEventListener("DOMContentLoaded", init);
