# Whiskey Changelog

## v0.6.6 (Pre-release) - Smart Category Streaming & Reflex 2 Frame Warp Optimizations

### Engine & Runtime (`larp.exe`)
- **Native Total Pool + Protected Category-Only Soft Scaling (`pager.rs`):** Preserves the native console `g_mem_stream_pool_budget` (`t.budget` is never lowered) so mandatory streamed assets (animations, world map, required models, phone/UI) are never refused and `TileHeap` OOM asserts (`0x80000003`) are eliminated. On `< 10 GiB` GPUs, scales only per-category soft targets (`process_budget / 3`), letting Category 0 (distant streamed textures) thin smoothly before VRAM spills over the WDDM budget while protecting non-texture categories (animations, vehicles, buildings) at `>= 62%` and small mandatory categories (`<= 16 MiB`) at `100%` native.
- **FG-Aware Copy Placement Cap & Sustained Over-Budget Level 3 Escalation (`cardmem.rs`):** On `< 10 GiB` GPUs with Frame Generation active, reserves `512 MiB` below `70%` (`< 6.5 GiB` budget) or `80%` (`6.5-10 GiB`) for hidden Streamline/NGX FG buffers so early copies do not push local VRAM over the WDDM cliff, and escalates streaming pressure from level 2 to level 3 (`[2, 2, 1, 0]` — nearest textures stay full) if raw VRAM stays `> budget + 96 MiB` for ~10s, recovering cleanly back to level 2 once VRAM drops below target (level 4 remains refusal-only; FG-off and `>= 10 GiB` GPUs remain 100% unchanged).
- **Reflex 2 Frame Warp Optimizations (`framewarp.rs` & `framewarp/field.rs`):**
  - Eliminated double NGX Feature 15 initialization (lazy-init primary `NgxLatewarpState` only when zero-margin or margin fallback is active, avoiding duplicate VRAM allocations).
  - Added VRAM-aware automatic edge margin (`auto_edge_pad_for_vram`): `<= 7 GiB` GPUs automatically use the `0 px` Zero-Margin Fast Path (cutting Reflex 2 GPU cost by ~65% to ~0.12 ms and saving ~25-45 MB VRAM), `8 GB` GPUs use `48 px`, and `12 GB+` GPUs keep `96 px` (respects explicit `LARP_FRAME_WARP_EDGE_PAD` overrides).
  - Skipped redundant zero-fill barriers and compute dispatches in `framewarp/field.rs` on consecutive still-camera frames (`identity == 1`).
- **GPU/CPU Hot-Path & Audio Optimizations (Zero Visual Downgrade):**
  - Targeted per-resource buffer UAV barriers (`list.rs`, `shadow.rs`) replacing broad global pipeline-flush `UAV_BARRIER`s on materialized shadows + skipping read-to-read / `BEGIN_ONLY` / no-op buffer barriers.
  - 256-bit Wyhash `fast_hash` readback dirty checks + direct mapped hashing in `land()` + TLS scratch buffer trimming (`> 4 MiB` -> `256 KiB`) in `copyback/readbacks.rs`.
  - Zero-alloc `SmallVec` hot paths (`draw.rs`, `list/thin.rs`) and bounded `texevents::SHAPES` (`8,192` cap) to prevent long-session RAM creep.
  - Bit-exact AVX2+FMA XMA IMDCT FFT & window-overlap kernels (`xma.rs`) with automatic scalar fallback (`LARP_XMA_SIMD=0` opt-out).
  - Anti-whitescreen `title_window()` overlay filter (`host.rs`, `lifecycle.rs`) preventing mod menu overlays (`WS_EX_LAYERED` / `WS_EX_TOOLWINDOW`) from hijacking the D3D12 swap chain.
  - Periodic process/system RAM & commit telemetry (`ram_mb`, `committed_mb`, `ram_free_mb`, `commit_free_mb`) in `cardmem` summary logs.

### Launcher UX
- **VISE Default Menu Hotkey Restored to `F4`:** Automatically configures `plugins\vise-menu-settings.json` (`toggle_vk = 115` / `F4`) on VISE install and launch while preserving user bookmarks, settings, and explicit custom keys (`F5` / `Home`).
- **Frame Warp Margin Selector (`BETA`, NVIDIA Edition):** Added **Frame Warp Margin** dropdown (`Auto (VRAM-Aware)`, `0 px`, `32 px`, `48 px`, `96 px`) under Upscaling & FG with EN/ID tooltips.
- **Updated 6 GB Recommended Preset:** Switched `Auto-Apply Recommended` on 6 GB GPUs back to `Stream Pool Budget = Auto` (Smart Category Scaling) and `Kept Mips = 128 MB`.

## v0.6.5 - VISE Space-Path Installer Fix & Dedicated Owned Editions / Bonus Packs in Add-ons

### Add-ons & Entitlements
- **VISE Installer & Uninstaller Space-Path Fix:** Fixed `'D:\WHISKEY' is not recognized...` errors when installing or removing VISE inside folders containing spaces (runs `Install-VISE.cmd` via `.current_dir` with `cmd /d /c` so Windows never strips outer quotes).
- **Owned Editions & Bonus Packs in Add-ons Tab:** Moved entitlement toggles out of Whiskey Tuning into a dedicated section inside the **Add-ons** tab with separate toggles for **Ultimate Edition Upgrade (`9PN4LLBR8RCH`)** and **Vintage Vice City Pack (`9PLVSSH8849X`)** (default OFF on fresh installs; automatically migrates existing configs; works on both NVIDIA and AMD Editions).
- **Engine `xstore.rs` `LARP_OWNED` Support & Console Verification:** Added explicit Store ID support for `LARP_OWNED`, `LARP_OWNED_DURABLES`, and `VICTORY_OWNED_DURABLES` (while preserving `WHISKEY_UNLOCK_DLC=1` compatibility) and `INFO`-level Console logging for every queried durable entitlement (`granted` / `not owned`).
- **Add-ons Polish:** Marked MFG Unlocker card NVIDIA-only (`data-edition="nvidia"`), aligned `verify_addon` DLL lookup with `is_mfg_installed`, and updated Add-ons card path labels for the root-level layout.

## v0.6.4 - Bundled DirectX 12 Agility SDK, Smart Game Folder Auto-Detect, FG Lock UX & RAM-Aware Pagefile Check

### Compatibility & Runtime Packaging
- **Bundled Microsoft DirectX 12 Agility SDK 1.620.2 (`D3D12\D3D12Core.dll`):** Included directly in both NVIDIA and AMD Edition releases (and copied automatically by the built-in auto-updater). Fixes `no D3D12 enhanced barriers` startup failures on Windows 10 and Windows 11 22H2/23H2 without manual downloads.
- **Root-Layout VISE & MFG Add-on Fix:** `Install-VISE.cmd /install` and MFG Unlocker installation now resolve root-level `larp.exe` and legacy `bin\larp.exe` installations automatically.

### Launcher UX
- **3-Tier Async Game Folder Auto-Detection (`game_scarlett_master.exe`):**
  - Fast background startup scan across fixed drives when the configured game folder is missing.
  - New `Auto-Scan PC` button in Game & Folders and System Check for deeper async drive scanning.
  - Smart subfolder auto-resolution when picking a parent folder via `Change...` (automatically locates `_game\`, `Game\`, or nested `game_scarlett_master.exe`).
- **Frame Gen `3x / 4x / 5x` Lock Polish (NVIDIA Edition):**
  - Removed padlock icons from `3x / 4x / 5x` buttons and added an instant dark-amber hover tooltip when MFG Unlocker is not installed.
  - Automatically unlocks `3x / 4x / 5x` immediately after installing MFG Unlocker in the Add-ons tab (no restart required) and auto-enables MFG Unlocker when `3x`, `4x`, or `5x` is selected.
- **RAM-Aware Windows Pagefile Check:** Evaluates total commit (`RAM + Pagefile`) by physical RAM tier so 24 GB / 32 GB / 64 GB RAM systems are no longer warned to set a large pagefile, while 8-12 GB RAM systems keep OOM protection guidance.

## v0.6.3 — Split NVIDIA & AMD Editions, FG 3x Pacing, Reflex 2 (BETA) & Full Dev Console

### Editions & Clean Package Layout
- **Split NVIDIA & AMD Editions:** Two purpose-built builds — `Whiskey-v0.6.3-NVIDIA-windows.zip` (DLSS, Streamline FG, MFG Unlocker, Reflex & Reflex 2 `BETA`, NVIDIA Shader Heap) and `Whiskey-v0.6.3-AMD-windows.zip` (FSR 3.1, FSR FG, AMD RT Minimum Preset anti-hang, Radeon streaming tuning).
- **Edition-Aware Auto-Updater:** NVIDIA Edition updates exclusively to NVIDIA builds; AMD Edition updates exclusively to AMD builds, replacing `Whiskey.exe`, `larp.exe`, and `shader-replace/` cleanly.
- **Root-Level Portable Layout:** `Whiskey.exe`, `larp.exe`, `shader-replace/`, `scripts/get-runtimes.ps1`, `licenses/`, `README.md`, `CHANGELOG.md`, and `LICENSE` all live cleanly at the root (with 100% automatic fallback for legacy `bin\` folders).

### Engine & Runtime (`larp.exe`)
- **Complete 4-Part AMD SMT XMA Audio Fix:** `Arc<Block>` heap pinning, `RwLock<Heap>`, off-lock page allocation/locking, and strict overlap rejection eliminate NPC dialogue stuttering on AMD Ryzen CPUs (active in both NVIDIA & AMD Editions).
- **FG 3x Frame Pacing & CPU Guardrails:**
  - Scoped Enhanced Buffer Barriers on `card_constants_at` (eliminates full-GPU `SYNC_ALL` stalls & compute-queue sync mismatches).
  - Descriptor spin yield (`READ_RECORD_YIELD = 64`) prevents SMT sibling starvation without 1 ms sleep spikes.
  - `<=16T` oversubscription guardrail in `sendprep` + Windows 11 EcoQoS opt-out preserving 1 ms mixer timers.
- **Texture Flicker Guard (`LARP_SYNC_AFTER_GUARD`, default ON):** Preserves `SYNC_ALL_SHADING` across intervening compute passes on direct lists to eliminate texture flickering and stale patches.
- **Global VRAM Stability:** Rolled back RT BLAS `MINIMIZE_MEMORY` bloat (+54 MB regression fixed), restored stock `may_place` (80%), and relaxed opt-in Streamline 6 GB guard to `256 MiB` (default OFF).
- **Reflex 2 Frame Warp (`BETA`, NVIDIA Edition, opt-in / default OFF):** Full `framewarp.rs` integration with mirrored edge padding, Streamline DLSS-G pairing, live F10 controls, F9 telemetry, and 1-click SHA-256-verified `nvngx_latewarp.dll` installer.

### Launcher UX
- **Frame Gen Multiplier Lock (`3x / 4x / 5x`):** Automatically locked with lock badge until MFG Unlocker is installed and enabled.
- **Fresh Install Tuning Defaults = ALL OFF:** New installations start with a clean stock baseline.
- **1-Click `Auto-Apply Recommended for My PC`:** Dynamically configures optimal settings for the user's exact CPU threads, GPU vendor/VRAM (including `2150 MB` Stream Pool & `192 MB` Kept Mips for 6 GB + Streamline), and RAM.
- **Full Developer Console & Diagnostic Export:** Live startup/hardware/System Check/action/error logs combined with up to 1,500 lines of `play.log`, plus combined `Save Logs` export and 1-click `Clear Shader & Pipeline Cache`.
