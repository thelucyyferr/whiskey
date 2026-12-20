# Whiskey Changelog

## v0.7.5 - Edition-Safe Updater & DLSS Frame Generation Runtime Fix

### Bug Fixes
- **Edition-safe app updater (`whiskey-launcher/src-tauri/src/main.rs`):** Asset selection now runs in Rust and fails closed on edition mismatch — it only picks a Whiskey ZIP (or edition-specific EXE fallback) matching the target edition, never falling back to the first ZIP or the other edition. The updater detects the installed GPU vendor via `Win32_VideoController` and self-heals to the matching edition (e.g. an AMD-edition build on an NVIDIA GPU updates to the NVIDIA build, and an NVIDIA build on an AMD-only GPU updates to the AMD build, while NVIDIA dGPU + AMD iGPU stays NVIDIA); ambiguous or failed detection falls back to the compiled edition. When no matching asset exists, the popup stays usable and "Update Now" opens the GitHub release page for manual download with a clear edition notice.
- **Update install validation & edition-specific executable support (`apply_app_update`):** Validates the download URL filename matches the target edition before spawning the updater (rejects mismatched or ambiguous packages such as `Whiskey-Win64-Editions.zip`) and accepts `Whiskey-NVIDIA.exe` / `Whiskey-AMD.exe` when `Whiskey.exe` is not present in the package, while preserving existing copy/prune behavior and user folders (`dlss/`, `streamline/`, `fsr/`, `data/`, `mods/`, `profiles/`).
- **DLSS Frame Generation runtime (`scripts/get-runtimes.ps1`):** Now downloads `nvngx_dlssg.dll` (DLSS Frame Generation model, SHA-256 verified), fixing `0xbad00004 FeatureNotFound` when `nvngx_dlssg.dll` is missing. NVIDIA users missing this file should re-run `scripts/get-runtimes.ps1 -Edition NVIDIA`.
- **Version bump:** Launcher version bumped to `0.7.5`; reuses the verified `v0.7.3` `larp.exe` runtime (0% shader cache rebuild) with version fallbacks aligned to `0.7.5`.

## v0.7.4 - MFG Unlocker Installer Hotfix

### Bug Fixes
- **Fixed `setChk is not defined` on MFG Unlocker install/remove (`whiskey-launcher/frontend/app.js`):** Hoisted `setVal()` and `setChk()` helper functions out of `populateForm()` to top-level scope so `btn-mfg-install`, `btn-mfg-remove`, `frame_gen` `3x/4x/5x` auto-enable, and `controls_mode = auto` never throw a `ReferenceError` when updating UI switches and saving config.
- **Note:** Reuses the exact verified `v0.7.3` `larp.exe` runtime (0% shader cache rebuild, F9 header automatically displays `W WHISKEY // v0.7.4`).

## v0.7.3 - Nothing Dot Pro F9/F10, Dynamic Weather & Rain Fix, Cutscene VRAM Guard & Anti-Freeze Overhaul

### Nothing Dot Pro In-Game HUD (F9) & Settings Menu (F10)
- **Nothing Dot Pro F9 HUD (`overlay/cask.rs`, `build.rs`):** Complete native Rust redesign featuring procedural 5x7 LED dot-matrix FPS digits (zero external fonts), 34-column LED dot-matrix frametime equalizer (white peak caps + accent/coral hitch columns), 16-dot circular GPU/CPU/VRAM hardware meters with white WDDM budget notch, 2-column compact VRAM pool breakdown, dynamic `W WHISKEY // v0.7.3` header synced automatically to Launcher version, plus sleek capsule Compact mode and matching Compiling Pipelines banner.
- **Nothing Dot Pro F10 Settings Menu (`settings/look.rs`):** Replaced the legacy plum/pink UI with matte obsidian + hardware micro-dot grid, procedural 5x7 LED `F10` emblem, rounded capsule tabs (`Q`/`E` or `LB`/`RB` accent pills), hardware capsule rows, recessed right-side inspector card with dotted dividers, and live synchronization with all 11 Whiskey panel themes.

### Dynamic Weather Fix & Free-Roam Rain Fix (Zero Shader Cache Rebuild)
- **Dynamic Weather Fix (`apps/larp/src/weather.rs`, `larp-game/src/hooks.rs`):** Opt-in toggle (`LARP_WEATHER_FIX=1`, off by default) installing 11 atomic hooks with full rollback on mismatch to repair dynamic seasonal/subseason weather progression, day-0 cycle wraps, and stuck post-mission/save weather locks.
- **Free-Roam Rain Fix (`apps/larp/src/rain.rs`, `larp-hle/src/settings.rs`):** Opt-in Launcher switch + live F10 override (`LARP_RAIN_FIX=1`) remapping dry seasonal wet presets to working rain/storm presets and synchronizing falling-rain intensity while leaving mission and cutscene weather untouched. Uses a 16-slot `MappedCache` for zero `VirtualQuery` overhead in steady state.

### 6 GB VRAM Cutscene Guard, Anti-Freeze & Streamline Pacing (Zero Downgrade on >=8 GB GPUs)
- **Fixed Pre-Prime L3 World-Live Gate (`cardmem.rs`):** Locked `world_live` to `RayTracing >= 32 MiB` (with `3.2 GiB` fallback only when RT is disabled) so loading-screen pool growth no longer drops L3 early before spawn (`refused = 0` across 2h 42m marathon testing).
- **Cutscene Emergency Near-Band Relief & Fast Reclaim (`cardmem.rs`, `sparse.rs`, `cutscene.rs`):** Added `<7 GiB` guard `CARD_CRITICAL_OVER_GUARD` (triggers above `budget + 192 MiB` in cutscene prestream or `budget + 320 MiB` in gameplay, drops Band 3 by 1 mip temporarily and automatically restores full mip-0 at `<= budget`), `150 ms` sparse chunk reclaim during over-budget cutscene cuts, immediate `heaps::trim_idle()` on `>300m` camera cuts, and Critical residency repromotion when VRAM subsides.
- **Copy-Queue Batching & Balanced Compaction (`host.rs`, `rt.rs`, `mips.rs`, `ownedslab.rs`):** Merged reused copy-slab zero-clears directly ahead of `small_and_heap_send()` copies (zero extra copy-queue submit/fence), restored stock BLAS compaction cadence (`every=4`, `64` BLAS, `16 MiB`), softened `COMPACT_EVERY_OVER_BUDGET` (`8 -> 16`), removed hard E-core pins from DirectStorage/pipeline workers, and hardened `AutoLod` hysteresis/recovery (`75% -> 85% -> 100%`).
- **Streamline FG Camera Pacing & UI Exclusion (`slfg.rs`, `dlssfg.rs`, `hudless.rs`, `host.rs`):** Wired `BUFFER_HUDLESS_COLOR` + `carry_reset` latching across skipped frames/resizes/real freezes (`STUTTER_RESET_GAP = 350 ms` to avoid false resets on ordinary 100 ms frame jitter) and eliminated redundant per-frame null-tag spam.

### Profiles, Display, Input & Anti-Crash Bundle
- **PS5 Pro · 12GB+ Profile & 120 FPS Cap (`whiskey-launcher`, `frame.rs`, `settings.rs`):** Curated 47-override high-VRAM profile with automatic override cleanup on switch and `<11.5 GB` warning toast, plus `120 FPS Cap` with 60 Hz display-commit protection.
- **Native Ultrawide & DualSense Centering (`whiskey-launcher`, `playstation.rs`):** Added `Auto` + `3840x1600`, `5120x1440`, `5120x2160` presets and exact DualSense/DS4 stick center (`128 -> 0`).
- **Anti-Crash & Stability Bundle (`draw.rs`, `record_room.rs`, `pager.rs`, `dstorage.rs`, `resource.rs`, `host.rs`, `reflex.rs`, `whiskey-launcher/build.rs`):** `Dispatch` clamp (`65,535`), `20k -> 40k` draw-record pool, resting 4 KiB pager slots, uncached DirectStorage zlib retry, bounded 1,024-shard `texture_layout` cache, `title_window()` swapchain guard, Reflex flip rebasing (`LARP_FLIP_REBASE`), and Windows DLL search-path isolation in Launcher.

## v0.7.2 - Translation Overhaul, Object LOD, DLSS 5 NR, AVX2 Audio & 13+1 Languages

### D3D12 Translation & Command Pipeline Optimizations
- **Skip Redundant Draw-State Clears (`draw.rs`, `list.rs`):** Added `fresh_state` + `State::reset_clean()` so recycled command lists whose draw state was already cleared on retirement skip a second full `State::clear()` on every reset.
- **Cutscene Prestream & Camera-Cut Alignment (`cutscene.rs`, `hooks.rs`, `dlss.rs`, `dlssfg.rs`, `mips.rs`, `sparse.rs`, `shadow.rs`, `host.rs`):** Read-only observation of cutscene Prestream, `>300m` camera jumps, and `LoadAllRequestedObjects` resets DLSS & FG temporal history cleanly on shot cuts (removing cut ghosting/smear) and tightens idle VRAM/RAM eviction during scene transitions while keeping normal gameplay untouched.
- **4 KiB Striped Dirty-Tracked Sub-Range `OwnedSend` (`shadow.rs`, `host.rs`):** Large CPU-written buffer objects (`Shadow::uploaded`) now track 128-bit content hashes per 4 KiB stripe (`LARP_OBJECT_STRIPED`, default on), skipping unchanged stripes completely and uploading only coalesced dirty runs at `base_offset + at`.
- **64 MiB Whole-Committed Geometry Buffers & 1 Hz Reclaim (`pieces.rs`, `sparse.rs`, `host.rs`):** Whole-committed mode (`LARP_RT_WHOLE` / non-sparse GPUs) now allocates in `64 MiB` slots (`LARP_PIECES_WHOLE_MB`) and reclaims empty buffers at 1 Hz via `pieces::trim_idle()`, leaving native sparse 6 GB mode unchanged.
- **512-Way Lock-Striped Direct Heap Retained (`heapfeed.rs`):** Preserved Whiskey's 512-way cache-line-isolated 4 KiB stripe locks for parallel direct heap writes.

### Anti-Freeze Driving, Shader Pacing & Streaming
- **Dynamic P-Core Shader Compile Boost (`pipeline/make.rs`):** Background compile workers idle on efficiency cores, then automatically promote to `THREAD_PRIORITY_NORMAL`, disable EcoQoS, and unpin to all cores (including P-cores) whenever a draw blocks on a pending compile.
- **Hybrid-Aware Thin Command List Translators (`list/thin.rs`):** Scales `larp-list-*` translators (`6` on `<=16T`, `8` on `>16T`), raises `Rewriting` to `ABOVE_NORMAL`, boosts copy/compute queues, and skips empty state-only lists.
- **Lock-Free `mips::sent` & Paced Compaction (`mips.rs`):** Deferred `PENDING_SENT` removes lock contention and paces compaction (`12` textures / `12 MiB` under budget, `2x` over budget) to prevent driving hitches.
- **DirectStorage Off-Lock Eviction & Persistent ZLIB NVMe Cache (`dstorage.rs`, `inflate_cache.rs`, `store.rs`):** Evicts `inflate_cache` outside locks and caches decompressed `>=64 KiB` plain-ZLIB assets on NVMe (`LARP_DSTORAGE_ZLIB_CAP_MB`, default `4096 MB`).

### 6 GB VRAM Anti-Spill & Pool Efficiency (Zero Downgrade on >=8 GB GPUs)
- **Pre-Prime L3 + SLRU 64 MiB Hot-Mip Floor (`cardmem.rs`, `mips.rs`):** Holds pre-prime L3 cleanly until `world_live`, preserves a 64 MiB SLRU working set below budget, and keeps `pager.rs` 100% stock (`refused = 0`).
- **Producer-Segregated 4 MiB Copy Slabs & Trim (`ownedslab.rs`, `shadow.rs`, `host.rs`, `sparse.rs`, `texheap.rs`, `heaps.rs`):** Separated `UPLOADED_SLABS` from `OWNED_SLABS` (`4 MiB` slab / `16 MiB` slack on `<=6 GiB`), added 1 Hz `sweep_empty()` & `trim_bind_spares()`, tuned `500 ms` sparse unmap and 2-block over-budget compaction entry, and restored `TINY_TILE_HEAP` to `16 MiB` for clean sparse compaction.

### Audio Anti-Crackle & AVX2+FMA Acceleration
- **Async P-Core Opus & DSP Workers (`apu.rs`, `dsp.rs`, `placement.rs`):** Dedicated P-core worker pools (`larp-apu-0..2`, `larp-dsp-0`) at `THREAD_PRIORITY_HIGHEST`, EcoQoS disabled for title threads, and MXCSR `FTZ/DAZ` enabled.
- **AVX2+FMA DSP FFT & 4-Way Batched Reverb Convolver (`fft.rs`, `convolution.rs`):** Runtime-dispatched AVX2+FMA kernels with silent-partition skipping for dense crowd/collision audio.
- **XMA Decoder Hardening (`xma.rs`, `audio.rs`):** Fixed quant-step accuracy, 64-bit bit reservoir, bit-exact SIMD `to_i16`, and returned `LARP_AUDIO_BUFFER_MS` default to `0` (pure on-demand, `rest_ms = 1 ms`) to eliminate desync crackle.

### New Graphics Controls, Languages & Launcher Polish
- **Object LOD Distance (`60%–150%`):** New Graphics tab selector synced two-way with `object_detail_distance` in `settings.ini` and F10 (default `100% Stock`).
- **DLSS 5 Neural Rendering (`dlss/nr/`, Experimental):** Opt-in toggle (default **OFF**, 0% overhead when disabled) + resolution scale (`100% / 75% / 50% / 25%`) in **Upscaling & FG** (NVIDIA Edition) with automatic VRAM, driver `610.88+`, offline Authenticode/SHA-256 verification, and crash-recovery session lock guardrails.
- **Reflex 2 Frame Warp (`framewarp.rs`):** Restored `WITH_FG = true` so enabling the Reflex 2 Frame Warp switch in the Launcher works with both FG ON and FG OFF.
- **Game Subtitle & UI Language (`LARP_GAME_LOCALE`):** 13 official game languages via clean Win32/Xbox locale hooks (`xpackage.rs`, `kernel.rs`, `files.rs`) plus 1-click isolated Indonesian R709 subtitle pack installer in **Advanced**.
- **Clean Fresh-Install Defaults & Diagnostics:** All Whiskey Tuning toggles, Frame Generation, Reflex 2 Frame Warp, and DLSS 5 start clean OFF/Default for fresh installs so users choose their own setup; quieter `indirect execution` logs (`debug!`) and live `Free RAM` / `Avail Commit` Console parsing.

## v0.7.1 - P-Core Pro Audio, Anti-Flicker Shaders, Proactive 6 GB VRAM & Full LTO

### Audio Hardening & Configurable Buffer
- **5-Layer XMA Audio Pipeline (`placement.rs`, `audio.rs`):** Moved XMA audio workers from efficiency cores onto fast performance cores (`audio_thread`), opted out of Windows EcoQoS power throttling, elevated threads to `TIME_CRITICAL` with Windows MMCSS `"Pro Audio"` scheduling, scaled to 2 parallel XMA decoders (`XMA_WORKERS = 2`), and added a 60 ms speculative decode-ahead window with non-blocking mixer ring refills.
- **XMA Audio Buffer Control (`Whiskey Tuning`):** Exposed `60 ms` (Recommended · P-Core Pro Audio) and `100 ms` (4-6 Core Anti-Crackle) via `LARP_AUDIO_BUFFER_MS`.
- **Tree Tessellation Safety (`settings.rs`):** Marked `tree_tessellation_enabled` as restart-only (`When::Start`) so toggling it mid-session cannot crash the renderer.

### Anti-Flicker Rendering & Profile Clarity
- **Replaced Pixel Shader `quad_mask` Fallback (`pipeline.rs`):** `quad_translated()` now translates the original shader container with `quad_mask = true` whenever a replaced pixel shader is drawn with a quad sample mask, eliminating alpha-dither/LOD fade flicker on foliage, decals, and clouds.
- **Profile Guidance:** Added explicit UI notes under **Shader & RT Profile** that `Balanced` is recommended for 6 GB GPUs and `Extreme` may cause GI/LOD/foliage shimmer.

### Proactive 6 GB VRAM & Memory Efficiency
- **Proactive Guard Threshold (`cardmem.rs`):** When **Streamline VRAM Guard** is active on `< 7 GiB` GPUs, Level 3 streaming pressure now steps in proactively at `budget - 64 MiB` (`90` frames) before hitting the WDDM allocation cliff.
- **Tighter Small-Tile Packing & 1 Hz Heap Trim (`heaps.rs`):** Shrunk `TINY_TILE_HEAP` from `16 MiB` to `8 MiB` to reduce stranded tile-heap space (~30-60 MB saved on 6 GB cards), and added 1 Hz trimming of idle empty `CardRtTiles` and `CardSlabs`.
- **Auto-Linked Guard & Safer Defaults:** Enabling `6 GB VRAM Optimization` automatically arms the anti-spill VRAM Guard, and selecting `Full` texture detail on a `<= 6.5 GB` GPU displays an advisory toast.
- **Slimmer `<=12 GB RAM` Preset:** Tuned default `UI Asset Cache` to `64 MB` and `LARP_DSTORAGE_STAGING_MB` to `48 MB` when `<=12 GB RAM Mode` is active.

### Launcher Diagnostics, Updater & Build Performance
- **NVIDIA Vertical Sync Check (`System` tab):** Detects driver-forced `Vertical Sync = Force ON` conflicts (`vsyncState.cpp` / `DRS VSync`) in recent `logs\play.log` when Streamline Frame Generation is used.
- **Clean Auto-Updater (`apply_app_update`):** Syncs `shader-replace\` cleanly (removing orphaned `.dxil`/metadata files from older releases) and updates `SDL3.dll` alongside `larp.exe` and `D3D12\`.
- **Full LTO Release Build (`Cargo.toml`):** Switched `[profile.release]` to `lto = "fat"` and `codegen-units = 1` for higher hot-path throughput across command prep, DirectStorage, barriers, and audio.

## v0.7.0 - Cask Reserve HUD, Zero-Freeze Pacing, Water Fix & 6 GB VRAM Anti-Spill

### Cask Reserve F9 Performance Overlay
- Redesigned the F9 in-game overlay with an alpha-blended dark-amber **Cask Reserve** layout (compact & detailed views), 4 screen corners, adjustable scale and opacity, and **11 selectable panel themes**.
- Added live **CPU & thread telemetry** via `NtQuerySystemInformation` (process CPU %, whole-PC CPU %, and busiest-thread %).
- Switched **RAM** readout from virtual commit to **physical resident RAM** (matching Task Manager).
- Lowered `1% LOW`, `0.1% LOW`, and `LONGEST` sample threshold from `100` to `30` frames so stats appear within ~1.5 s of pressing F9.

### Zero-Freeze Shader Pacing & Startup Residency
- **Anti-Freeze Shader Wait (`LARP_PIPELINE_WAIT_MS=16`):** Closed the frame-2 loophole (`dropped_once`) that fell straight into multi-second blocking compiles; replaced with a per-frame `dropped_frames` 8-frame grace window and `bump(p)` queue prioritization.
- **Smart Startup Residency (`LARP_PRELOAD_NO_DEPTH`):** Keeps previously drawn graphics pipelines resident (`drawn` on `<=12 GB` RAM without `LARP_QUAD_PREWARM` overhead; `auto` on 16 GB+ RAM also preloads `NumRenderTargets == 0` depth-only shadow casters with a 4 GiB physical & commit safety floor).
- Enabled **Keep Drawn Pipelines** by default in the 6 GB recommended preset.

### Frame Generation Pacing, Backend Selector & Water Reflections Fix
- **Depth-2 Pre-Tick Fence Cap (`V_{K-1}`):** Changed `LARP_FG_FENCE_CAP` from depth-1 (`V_K`) to depth-2 (`V_{K-1}`) and expanded the capped input copy ring from `2` to `3` pairs, eliminating 15-23 ms CPU/GPU idle bubbles and lifting GPU utilization to ~96-100%.
- **Native NGX vs Streamline Backend Selector:** Restored the FG backend switch in Whiskey Launcher alongside Native NGX's built-in Ada MFG unlocker (`ngx_mfg_gate` patch) for 2x-6x FG.
- **Water Reflection Neon-Halo Fix:** Filtered rejected fallback rays (`WATER_REJECT_BIT`, bit 29) and added full-resolution indirect dispatch handling for `CS_TemporalResolve2_Water` (`9a33a94e28209a2f`), removing neon green/yellow/red/blue halos on shorelines and silhouettes.

### 6 GB VRAM Anti-Spill Guard & Crowd/Traffic Density
- **6 GB VRAM Anti-Spill Guard (`LARP_STREAMLINE_VRAM_GUARD=1`):** Extended from Streamline-only to **all FG backends (Native NGX, Streamline, and FSR)** on `< 7 GB` GPUs with a **384 MiB WDDM headroom cushion** (`~4,768 MB` target on 6 GB cards) and clamped `elastic_cap` to `target`.
- **Balanced RT/LOD Tuning:** Prevented low-poly geometry while preserving VRAM/GPU savings.
- **Crowd & Traffic Density:** Added live `10%-100%` sliders in Whiskey Launcher and the in-game F10 menu (`65%` default on the 6 GB preset).

### Launcher, Boot & Bundle Fixes
- Fixed FG `3x-6x` auto-unlock on MFG Unlocker install and clean disabled state with prompt on removal.
- Fixed stuck `Installing` button state after MFG Unlocker / VISE finishes installing.
- Fixed SDL 3.5.0 DirectInput 10-second startup boot hang.
- Cleaned 16 unused metadata files from `shader-replace/` (`refused=0`) and bundled clean root NVIDIA & AMD ZIPs with Agility SDK (`D3D12\D3D12Core.dll`), `SDL3.dll`, and VC++ runtimes.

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
