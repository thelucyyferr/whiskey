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
  motion_blur: {
    title: "Motion Blur",
    body: "Toggles the game's built-in camera motion blur pass.",
    rec: "Recommended: Off for sharper movement.",
  },
  exposure: {
    title: "Exposure (EV)",
    body: "Adjusts overall brightness offset in EV stops for the final image.",
    rec: "Recommended: Default (0.0 EV).",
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
    body: "Background opacity of the F9 performance overlay.",
    rec: "Recommended: 50%.",
  },
  panel_color: {
    title: "Panel Theme",
    body: "Background tint for the F9 performance overlay.",
    rec: "Recommended: Black or Whiskey Brown.",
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
    body: "Renders internally at a lower resolution and reconstructs sharp output via NVIDIA DLSS or AMD FSR 3.1.",
    rec: "Recommended: DLSS on RTX GPUs.",
  },
  upscaler_scale: {
    title: "Upscaler Scale",
    body: "Internal render percentage before upscaling. Lower scale gives higher FPS and lower VRAM usage.",
    rec: "Recommended: 53.3% (Balanced-Low) or 58% on RTX 4050.",
  },
  dlss_preset: {
    title: "DLSS Model Preset",
    body: "Selects the NVIDIA DLSS neural model. Preset K/M uses the latest transformer model for crisper motion.",
    rec: "Recommended: Preset M or K.",
  },
  sharpening: {
    title: "Sharpening",
    body: "Post-upscale sharpening strength (NVIDIA Image Scaling under DLSS, RCAS under FSR).",
    rec: "Recommended: 0.3–0.5.",
  },
  frame_gen: {
    title: "Frame Generation",
    body: "Generates intermediate frames (2×, 3×, 4×) for smoother motion. 3×/4× on RTX 40 requires MFG Unlocker.",
    rec: "Recommended: 2× (or Off if you prefer lowest input lag).",
  },
  frame_generator: {
    title: "Frame Generator",
    body: "Selects which frame generation engine runs: NVIDIA DLSS FG, AMD FSR FG, or built-in MVFG.",
    rec: "Recommended: NVIDIA DLSS FG on RTX 40.",
  },
  fg_backend: {
    title: "Frame Gen Backend",
    body: "Native NGX hooks directly into NVIDIA NGX; Streamline uses sl.interposer.dll for compatibility with MFG Unlocker.",
    rec: "Recommended: Native NGX (switch to Streamline when using MFG Unlocker).",
  },
  reflex: {
    title: "NVIDIA Reflex",
    body: "Reduces input latency by pacing the CPU render queue. Boost keeps GPU clocks elevated.",
    rec: "Recommended: On.",
  },
  mfg_unlocker: {
    title: "MFG Unlocker",
    body: "Enables the MFG Unlocker add-on to unlock 3×/4× Multi-Frame Generation on RTX 40 cards.",
    rec: "Recommended: Off unless you installed MFG Unlocker in Add-ons.",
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
    title: "First-Person Camera (F7)",
    body: "Enables experimental first-person view on foot and while driving (toggle in-game with F7).",
    rec: "Recommended: Off by default.",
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
    body: "Stock uses vanilla RT; Balanced enables safe Tier-A trims; Extreme aggressively halves RT cost for maximum FPS.",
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
    body: "Caps pipeline compile workers to 2, quietly trims NVIDIA DXCache, and bounds dstorage staging to protect 12 GB RAM systems.",
    rec: "Recommended: On for ≤12 GB RAM.",
  },
  inflate_cache_mb: {
    title: "UI Asset Cache (Phone / Pause Fix)",
    body: "Keeps decoded zlib UI assets in RAM so opening the Phone and Pause Menu doesn't stall reading from SSD.",
    rec: "Recommended: 128 MB on 12 GB RAM.",
  },
  kept_mips_mb: {
    title: "Kept Mips VRAM Cap",
    body: "Limits how much VRAM is used by kept texture mips so the GPU stays under budget.",
    rec: "Recommended: 128 MB on 6 GB VRAM.",
  },
  stream_budget: {
    title: "Stream Pool Budget",
    body: "Overrides the title's streamed geometry & texture pool budget in MB.",
    rec: "Recommended: Auto.",
  },
  force_af: {
    title: "Force Anisotropic Filtering",
    body: "Forces sharp angled road and ground textures across all samplers.",
    rec: "Recommended: 16× (virtually zero FPS cost).",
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

function populateForm() {
  const setVal = (id, v) => { const el = document.getElementById(id); if (el) el.value = v ?? ""; };
  const setChk = (id, v) => { const el = document.getElementById(id); if (el) el.checked = !!v; };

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
  setVal("cfg-exposure", cfg.exposure);
  setVal("cfg-hud-place", cfg.hud_placement);
  setVal("cfg-hud-scale", cfg.hud_scale);
  setVal("cfg-panel-corner", cfg.panel_corner);
  setVal("cfg-panel-scale", cfg.panel_scale);
  setVal("cfg-panel-opacity", cfg.panel_opacity);
  setVal("cfg-panel-color", cfg.panel_color);
  setChk("cfg-advisor", cfg.advisor);

  // Upscaling & FG
  setVal("cfg-upscaler-scale", cfg.upscaler_scale);
  setVal("cfg-dlss-preset", cfg.dlss_preset);
  setVal("cfg-sharpening", cfg.sharpening);
  setVal("cfg-fg-gen", cfg.frame_generator);
  setChk("cfg-mfg", cfg.mfg_unlocker);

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
  setChk("cfg-skip-intro", cfg.skip_intro);
  setChk("cfg-trainer", cfg.trainer);
  setVal("cfg-language", cfg.language);
  setChk("cfg-check-updates-start", cfg.check_updates_at_start);
  setVal("cfg-runtimeroot", cfg.runtime_root);
  setVal("cfg-cachedir", cfg.cache_dir);
  setVal("cfg-datadir", cfg.data_dir);
  setVal("cfg-streamlinedir", cfg.streamline_dir);
  setVal("cfg-controlsini", cfg.controls_ini);

  // Whiskey Tuning
  setChk("cfg-6gb", cfg.optimize_6gb_vram);
  setChk("cfg-ui-half", cfg.ui_half_res);
  setChk("cfg-vol-low", cfg.vol_raymarch_low);
  setChk("cfg-alpha-low", cfg.alpha_trans_low);
  setChk("cfg-rt-fast", cfg.rt_fast_trace);
  setChk("cfg-12gb", cfg.whiskey_low_ram_12gb);
  setVal("cfg-inflate-mb", cfg.inflate_cache_mb);
  setVal("cfg-kept-mips", cfg.kept_mips_mb);
  setVal("cfg-stream-budget", cfg.stream_budget);

  // Advanced
  setChk("cfg-no-tearing", cfg.no_tearing);
  setVal("cfg-extra", cfg.extra_switches);

  // Add-ons
  setChk("addon-mfg-toggle", cfg.mfg_unlocker);
  setChk("addon-vise-toggle", cfg.vise_enabled);

  // Appearance
  setChk("cfg-glass", cfg.glass_ui !== false);

  syncSegGroups();
  applyAppearance();
  updateHeroPills();
}

function updateHeroPills() {
  document.getElementById("pill-console").textContent = cfg.console === "series-s" ? "Series S" : "Series X";
  document.getElementById("pill-res").textContent = cfg.resolution || "1920x1080";
  const up = (cfg.upscaler || "dlss").toUpperCase();
  const fg = cfg.frame_gen && cfg.frame_gen !== "off" ? ` · ${cfg.frame_gen} FG` : "";
  document.getElementById("pill-upscaler").textContent = `${up}${fg}`;
}

async function persistConfig() {
  if (!invoke) return;
  await invoke("save_config", { cfg });
  updateHeroPills();
}

// ---------------- Tabs & Sub-tabs ----------------
function switchTab(tabId) {
  document.querySelectorAll(".nav-item").forEach((b) => b.classList.toggle("active", b.dataset.tab === tabId));
  document.querySelectorAll(".tab-panel").forEach((p) => p.classList.toggle("active", p.id === `tab-${tabId}`));
  document.getElementById("settings-subtabs").hidden = tabId !== "settings";

  if (tabId === "console") reloadLog();
  if (tabId === "addons") refreshAddons();
  if (tabId === "saves") refreshSaves();
  if (tabId === "system") refreshSystemInfo();
}

function switchSubtab(subId) {
  document.querySelectorAll(".subtab").forEach((b) => b.classList.toggle("active", b.dataset.subtab === subId));
  document.querySelectorAll(".subtab-panel").forEach((p) => p.classList.toggle("active", p.id === `subtab-${subId}`));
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

  document.getElementById("brand-ver").textContent = `v${info.version}`;
  document.getElementById("stat-gpu").textContent = `${info.gpu_name} (${info.gpu_vram_gb} GB)`;
  document.getElementById("stat-driver").textContent = `Driver ${info.gpu_driver}`;
  document.getElementById("stat-ram").textContent = `${info.ram_free_gb} / ${info.ram_total_gb} GB free`;
  const usedPct = info.ram_total_gb > 0 ? Math.min(100, Math.round(((info.ram_total_gb - info.ram_free_gb) / info.ram_total_gb) * 100)) : 0;
  document.getElementById("ram-fill").style.width = `${usedPct}%`;
  document.getElementById("stat-pf").textContent = `${info.pagefile_gb} GB`;
  document.getElementById("stat-commit").textContent = `${(info.ram_total_gb + info.pagefile_gb).toFixed(1)} GB commit`;
  document.getElementById("stat-cache").textContent = `${info.cache_size_mb} MB`;
  document.getElementById("stat-disk").textContent = `C: ${info.c_free_gb} GB · D: ${info.d_free_gb} GB`;

  document.getElementById("alert-pf").hidden = info.pagefile_gb >= 12.0;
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
}

async function runSystemFix(action) {
  if (!invoke) return;
  if (action === "set_heap_1024") {
    const res = await invoke("set_shader_heap", { runtimeRoot: cfg.runtime_root, mb: 1024 });
    showToast(res.message);
  } else if (action === "set_high_perf_gpu") {
    const res = await invoke("set_high_perf_gpu", { runtimeRoot: cfg.runtime_root });
    showToast(res.message);
  } else if (action === "open_pagefile") {
    const res = await invoke("open_pagefile_settings");
    showToast(res.message);
  } else if (action === "trim_ram") {
    const res = await invoke("trim_background_ram");
    showToast(res.message);
  } else if (action === "pick_game") {
    const dir = await invoke("pick_folder", { title: "Select folder containing game_scarlett_master.exe", initialDir: cfg.game_dir });
    if (dir) {
      cfg.game_dir = dir;
      populateForm();
      await persistConfig();
    }
  } else if (action === "apply_whiskey_6_12") {
    cfg.console = "series-s";
    cfg.texture_detail = "1 level down";
    cfg.optimize_6gb_vram = true;
    cfg.whiskey_low_ram_12gb = true;
    cfg.ui_half_res = true;
    cfg.shader_rt_profile = "balanced";
    cfg.vol_raymarch_low = true;
    cfg.alpha_trans_low = true;
    cfg.rt_fast_trace = true;
    cfg.inflate_cache_mb = "128";
    cfg.kept_mips_mb = "128";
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
  for (const a of list) {
    if (a.installed) installedCount++;
    const metaEl = document.getElementById(`addon-${a.id}-meta`);
    if (metaEl) {
      metaEl.textContent = a.installed
        ? `${a.version} · ${a.files_count} files (${a.size_kb} KB)`
        : "Not installed";
    }
  }
  document.getElementById("badge-addons").textContent = `${installedCount} in`;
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
  if (!data.slots.length) {
    list.innerHTML = `<div class="muted" style="padding:14px 4px">No save slots found yet. Play once or click <strong>Import Saves…</strong> to bring in existing saves.</div>`;
    return;
  }
  list.innerHTML = data.slots
    .map((s) => `<div class="save-row"><strong>${s.name}</strong><span>${s.size_kb} KB · ${s.modified}</span></div>`)
    .join("");
}

// ---------------- Console ----------------
function classifyLogLine(line) {
  const up = line.toUpperCase();
  if (up.includes(" ERROR ") || up.includes("ERR:") || up.includes("FATAL") || up.includes("CRASH")) return "error";
  if (up.includes(" WARN ") || up.includes("WARNING")) return "warn";
  return "info";
}

function renderConsole() {
  const box = document.getElementById("console-output");
  const filtered = rawLogLines.filter((l) => {
    const kind = classifyLogLine(l);
    if (logFilter === "all") return true;
    return kind === logFilter;
  });
  box.innerHTML = filtered
    .map((l) => {
      const kind = classifyLogLine(l);
      const safe = l.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
      return `<div class="log-line ${kind}">${safe}</div>`;
    })
    .join("");

  if (document.getElementById("console-autoscroll").checked) {
    box.scrollTop = box.scrollHeight;
  }
}

async function reloadLog() {
  if (!invoke) return;
  const text = await invoke("read_latest_log", { runtimeRoot: cfg.runtime_root });
  rawLogLines = text.split(/\r?\n/);
  renderConsole();
}

// ---------------- Prepare Shaders Modal ----------------
async function openPrepareShaders() {
  if (!invoke) return;
  await persistConfig();
  const res = await invoke("start_prepare_shaders", { cfg });
  if (!res.ok) {
    showToast(res.message);
    return;
  }
  document.getElementById("modal-prepare").hidden = false;
  document.getElementById("btn-prep-cancel").hidden = false;
  document.getElementById("btn-prep-close").hidden = true;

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
      refreshSystemInfo();
    }
  }, 450);
}

// ---------------- Update Checker Modal ----------------
async function openUpdateCheck(silentIfNone = false) {
  if (!invoke) return;
  const modal = document.getElementById("modal-update");
  const title = document.getElementById("upd-title");
  const badge = document.getElementById("upd-badge");
  const body = document.getElementById("upd-body");
  const notes = document.getElementById("upd-notes");
  const btnNow = document.getElementById("btn-upd-now");
  const btnLater = document.getElementById("btn-upd-later");

  if (!silentIfNone) {
    title.textContent = "Checking for Updates…";
    badge.textContent = `v${lastSysInfo?.version || "0.3.0"}`;
    body.textContent = "Contacting GitHub Releases for thelucyyferr/whiskey…";
    notes.hidden = true;
    btnNow.hidden = true;
    btnLater.textContent = "Close";
    modal.hidden = false;
  }

  const res = await invoke("check_app_update");
  if (!res.ok) {
    if (silentIfNone) return;
    title.textContent = "Update Check Failed";
    body.textContent = res.error || "Could not reach GitHub Releases.";
    return;
  }

  if (!res.has_update) {
    if (silentIfNone) return;
    title.textContent = "Whiskey is Up to Date";
    badge.textContent = `v${res.current_version}`;
    body.textContent = `You're already running the latest Whiskey release (v${res.current_version}).`;
    notes.hidden = true;
    btnNow.hidden = true;
    btnLater.textContent = "Nice";
    modal.hidden = false;
  } else {
    pendingUpdateUrl = res.download_url || "";
    title.textContent = `Whiskey v${res.latest_version} Available`;
    badge.textContent = `v${res.current_version} → v${res.latest_version}`;
    body.textContent = "A newer version of Whiskey is ready. Would you like to update now?";
    if (res.release_notes) {
      notes.textContent = res.release_notes;
      notes.hidden = false;
    }
    btnNow.hidden = false;
    btnLater.textContent = "Update Later";
    modal.hidden = false;
  }
}

// ---------------- Floating (i) Info Popover ----------------
function showInfoPopover(btn) {
  const doc = INFO_DOCS[btn.dataset.info];
  if (!doc) return;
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
  populateForm();
  await refreshSystemInfo();
  await refreshAddons();

  if (cfg.check_updates_at_start) {
    openUpdateCheck(true);
  }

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
        cfg[key] = btn.dataset.val;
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
  bindChk("play-12gb", "whiskey_low_ram_12gb", "cfg-12gb");
  bindChk("cfg-12gb", "whiskey_low_ram_12gb", "play-12gb");
  bindChk("play-skip-intro", "skip_intro", "cfg-skip-intro");
  bindChk("cfg-skip-intro", "skip_intro", "play-skip-intro");

  bindChk("cfg-stretch", "stretch");
  bindChk("cfg-hdr", "hdr");
  bindVal("cfg-hdr-pw", "hdr_paper_white");
  bindVal("cfg-exposure", "exposure");
  bindVal("cfg-hud-place", "hud_placement");
  bindVal("cfg-hud-scale", "hud_scale");
  bindVal("cfg-panel-corner", "panel_corner");
  bindVal("cfg-panel-scale", "panel_scale");
  bindVal("cfg-panel-opacity", "panel_opacity");
  bindVal("cfg-panel-color", "panel_color");
  bindChk("cfg-advisor", "advisor");

  bindVal("cfg-upscaler-scale", "upscaler_scale");
  bindVal("cfg-dlss-preset", "dlss_preset");
  bindVal("cfg-sharpening", "sharpening");
  bindVal("cfg-fg-gen", "frame_generator");
  bindChk("cfg-mfg", "mfg_unlocker", "addon-mfg-toggle");
  bindChk("addon-mfg-toggle", "mfg_unlocker", "cfg-mfg");
  bindChk("addon-vise-toggle", "vise_enabled");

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
  bindChk("cfg-trainer", "trainer");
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
  bindVal("cfg-inflate-mb", "inflate_cache_mb");
  bindVal("cfg-kept-mips", "kept_mips_mb");
  bindVal("cfg-stream-budget", "stream_budget");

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

  // Play / Stop / Prepare Shaders
  document.getElementById("btn-play").addEventListener("click", async () => {
    await persistConfig();
    const res = await invoke("launch_game", { cfg });
    showToast(res.message);
    await refreshSystemInfo();
  });

  document.getElementById("btn-stop").addEventListener("click", async () => {
    const res = await invoke("stop_game");
    showToast(res.message);
    await refreshSystemInfo();
  });

  document.getElementById("btn-prepare-shaders").addEventListener("click", openPrepareShaders);
  document.getElementById("btn-prep-cancel").addEventListener("click", async () => {
    clearInterval(prepPollTimer);
    const res = await invoke("cancel_prepare_shaders");
    document.getElementById("modal-prepare").hidden = true;
    showToast(res.message);
  });
  document.getElementById("btn-prep-close").addEventListener("click", () => {
    document.getElementById("modal-prepare").hidden = true;
  });

  // Quick & System buttons
  document.getElementById("btn-trim-ram").addEventListener("click", () => runSystemFix("trim_ram"));
  document.getElementById("btn-refresh-sys").addEventListener("click", refreshSystemInfo);
  document.getElementById("btn-open-pf-quick").addEventListener("click", () => runSystemFix("open_pagefile"));
  document.getElementById("btn-sys-recheck").addEventListener("click", refreshSystemInfo);
  document.getElementById("btn-sys-apply-all").addEventListener("click", async () => {
    await runSystemFix("apply_whiskey_6_12");
    await runSystemFix("set_high_perf_gpu");
    await runSystemFix("trim_ram");
  });

  document.getElementById("btn-heap-1024").addEventListener("click", () => runSystemFix("set_heap_1024"));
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
  wireFolderPicker("btn-pick-game", "game_dir", "Select GTA VI folder (game_scarlett_master.exe)");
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

  document.getElementById("btn-pick-controlsini").addEventListener("click", async () => {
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
    showToast(res.message);
    await refreshSystemInfo();
  });

  // Add-ons actions
  const wireAddon = (id, exts) => {
    document.getElementById(`btn-${id}-local`).addEventListener("click", async () => {
      const f = await invoke("pick_file", {
        title: `Select ${id.toUpperCase()} package`,
        filterName: "Add-on Package",
        extensions: exts,
        initialDir: "D:\\",
      });
      if (!f) return;
      const res = await invoke("install_addon_local", { runtimeRoot: cfg.runtime_root, addonId: id, filePath: f });
      showToast(res.message);
      await refreshAddons();
    });

    document.getElementById(`btn-${id}-update`).addEventListener("click", async () => {
      showToast(`Downloading latest ${id.toUpperCase()} from GitHub…`);
      const res = await invoke("update_addon_online", { runtimeRoot: cfg.runtime_root, addonId: id });
      showToast(res.message);
      await refreshAddons();
    });

    document.getElementById(`btn-${id}-verify`).addEventListener("click", async () => {
      const res = await invoke("verify_addon", { runtimeRoot: cfg.runtime_root, addonId: id });
      showToast(res.message);
    });

    document.getElementById(`btn-${id}-remove`).addEventListener("click", async () => {
      const res = await invoke("remove_addon", { runtimeRoot: cfg.runtime_root, addonId: id });
      showToast(res.message);
      await refreshAddons();
    });
  };
  wireAddon("mfg", ["zip", "dll"]);
  wireAddon("vise", ["zip"]);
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
  document.getElementById("btn-reload-log").addEventListener("click", reloadLog);
  document.getElementById("btn-open-logs-exp").addEventListener("click", async () => {
    await invoke("open_in_explorer", { path: `${cfg.runtime_root}\\logs` });
  });
  document.getElementById("btn-save-logs").addEventListener("click", async () => {
    const res = await invoke("save_logs_as", { runtimeRoot: cfg.runtime_root });
    if (res.message !== "Save cancelled") showToast(res.message);
  });

  // Reset buttons
  document.getElementById("btn-reset-graphics").addEventListener("click", async () => {
    Object.assign(cfg, {
      resolution: "1920x1080", display_mode: "borderless", stretch: false, hdr: false,
      hdr_paper_white: "150", hud_placement: "default", hud_scale: "default",
      perf_overlay: "0", panel_corner: "top-left", panel_scale: "100",
      panel_opacity: "50", panel_color: "black", advisor: true,
      texture_detail: "full", motion_blur: "default", exposure: "default",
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

  // Sidebar footer: Check Update & GitHub
  document.getElementById("btn-check-update").addEventListener("click", () => openUpdateCheck(false));
  document.getElementById("btn-check-update-folders").addEventListener("click", () => openUpdateCheck(false));
  document.getElementById("btn-upd-later").addEventListener("click", () => {
    document.getElementById("modal-update").hidden = true;
  });
  document.getElementById("btn-upd-now").addEventListener("click", async () => {
    if (!pendingUpdateUrl) {
      await invoke("open_url", { url: "https://github.com/thelucyyferr/whiskey/releases" });
      return;
    }
    showToast("Downloading update and restarting Whiskey…");
    const res = await invoke("apply_app_update", { downloadUrl: pendingUpdateUrl });
    if (!res.ok) showToast(res.message);
  });
  document.getElementById("btn-github").addEventListener("click", async () => {
    await invoke("open_url", { url: "https://github.com/thelucyyferr/whiskey" });
  });
}

window.addEventListener("DOMContentLoaded", init);
