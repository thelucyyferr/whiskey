<div align="center">
  <br />
  <img src="assets/whiskey-logo.png" alt="Whiskey" width="104" height="104" />
  <h1>Whiskey</h1>
  <p><strong>Windows x64 launcher &amp; tuned D3D12 runtime</strong> — built to keep 6 GB VRAM / 12 GB RAM laptops smooth without holding back 16–24 GB desktop rigs.</p>

  <p>
    <a href="https://github.com/thelucyyferr/whiskey/releases/latest">
      <img src="https://img.shields.io/github/v/release/thelucyyferr/whiskey?style=for-the-badge&color=e2933b&labelColor=181411&label=Release" alt="Latest Release" />
    </a>
    <a href="https://github.com/thelucyyferr/whiskey/releases">
      <img src="https://img.shields.io/github/downloads/thelucyyferr/whiskey/total?style=for-the-badge&color=2b231c&labelColor=181411&label=Downloads" alt="Total Downloads" />
    </a>
    <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-241d17?style=for-the-badge&labelColor=181411" alt="Windows x64" />
    <img src="https://img.shields.io/badge/UI-EN%20%7C%20ID-241d17?style=for-the-badge&labelColor=181411" alt="EN / ID" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-e2933b?style=for-the-badge&labelColor=181411" alt="GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="#screenshots">Screenshots</a> &middot;
    <a href="#whats-new-in-v077">What's New</a> &middot;
    <a href="#pick-your-edition">Download</a> &middot;
    <a href="#setup--updating">Setup</a> &middot;
    <a href="#common-fixes">Fixes</a> &middot;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &middot;
    <a href="#build-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey v0.7.7 Dashboard" width="92%" />
</div>

> **Bring your own files:** No copyrighted assets, title binaries, or proprietary upscaler SDKs (`dlss/`, `fsr/`, `streamline/`) ship in this repo or its releases.

---

## Pick Your Edition

Every release ships two clean root-level ZIPs (plus optional NSIS `.exe` installer builds) with `Whiskey.exe`, `larp.exe` (`x86-64-v3`, Full LTO), `D3D12\D3D12Core.dll` (Agility SDK 1.620.2), `SDL3.dll`, `shader-replace\`, `xess\` (Intel XeSS SDK 3.0.2), and VC++ runtimes ready out of the box.

| Edition | Download Package | Built For |
| :--- | :--- | :--- |
| **NVIDIA Edition** | `Whiskey-v0.7.7-NVIDIA-windows.zip` | RTX 20 / 30 / 40 / 50 — DLSS SR (Full Presets + Smart Auto), Intel XeSS SR/FG, Native NGX &amp; Streamline FG (2x–6x), Reflex 2 Frame Warp, opt-in DLSS 5 Neural Rendering |
| **AMD Edition** | `Whiskey-v0.7.7-AMD-windows.zip` | Radeon RX 6000 / 7000 / 9000 — FSR 3/4, Intel XeSS SR/FG (2x–4x), MVFG (up to 6x), AMD RT tuning |

> **Already on v0.7.0 – v0.7.6?** Open Whiskey and click **Check Update** in the bottom-left sidebar. It opens the unified **Whiskey Updater &amp; Version Vault** popup — pull the latest release for your GPU or **1-click Rollback** to any previous GitHub version without touching your saves, config, shader cache, or SDK folders.
>
> **Clean fresh-install defaults:** Every Whiskey Tuning toggle, Dynamic Weather / Rain Fix, Frame Generation, Reflex 2 Frame Warp, and DLSS 5 starts **OFF / Stock / Auto** on a fresh install so you decide what to turn on (or hit **Auto-Apply Recommended** for your hardware).

---

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/upscaling-dlss5.png" alt="Upscaling, Reflex 2 & DLSS 5" />
      <br /><sub><b>Upscaling &amp; FG</b> &mdash; DLSS, FG backends, Reflex 2 Frame Warp &amp; opt-in DLSS 5</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/graphics-lod.png" alt="Graphics & Object LOD" />
      <br /><sub><b>Graphics</b> &mdash; Texture Detail, Object LOD (60%–150%), Crowd &amp; Traffic</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning v0.7.7" />
      <br /><sub><b>Whiskey Tuning</b> &mdash; 6 GB VRAM Guard, VRS, Kept Mips, Show Changed &amp; clean Play split-menu</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/updater-vault.jpg" alt="Unified Updater & Version Vault" />
      <br /><sub><b>Whiskey Updater &amp; Version Vault</b> &mdash; Check latest updates or 1-click Rollback to any previous release</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/f9-overlay.png" alt="SF90 Modena F9 & F10 Overlay" />
      <br /><sub><b>SF90 Modena F9 &amp; F10</b> &mdash; Slanted hero telemetry, -12&deg; Frame Trace B speed-bars &amp; centered F10 modal</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/console-tab.png" alt="Console & Diagnostics" />
      <br /><sub><b>Console &amp; Telemetry</b> &mdash; VRAM, Free RAM, Avail Commit, freeze/PSO tracking</sub>
    </td>
  </tr>
</table>

---

## What's New in v0.7.7

A complete summary of what landed in `v0.7.7` (**0% shader cache rebuild** — keep your existing shader cache warm):

| Area | What Changed |
| :--- | :--- |
| **Gate 2.2 Frame-LRU PSO Eviction** | Conservative fence-gated LRU eviction for cold graphics PSOs (`pipeline/make.rs`, `frame.rs`) — auto-enabled when the 6 GB VRAM Guard is active (`HIGH_WATER=2048`, `COLD_FRAMES=3600`, `MAX_EVICT=16`, `VRAM_PCT=90%`; override via `LARP_PSO_LRU=0/1`). Keeps `in_no_pool_mb` flat during long sessions and holds 6 GB VRAM under budget (`5,063 / 5,152 MB` median at `7,207 draws/frame`) with `0` dropped draws. |
| **Pre-FG Idle GPU Heap Trim** | Immediately sweeps empty slabs, idle pieces, and empty GPU heaps (`heaps::trim_idle_now()`, bypassing the 2s cooldown) right before enabling Streamline DLSS-G (`slfg.rs`). Frees local VRAM before Optical Flow / FG buffers allocate, slashing Streamline `manageVRAM` overflow warnings by ~97%. |
| **CPU Hot-Path `FastMap` / `FastSet`** | Replaced SipHash maps/sets across 6 per-frame GPU hot paths (`descriptor/host.rs` with capacity-reusing `drain()`, `host.rs`, `draw.rs`, `mips.rs`, `memory.rs`, `list.rs`) to trim CPU frame-prep overhead (`7.5–8.0 ms`). |
| **Memory &amp; Upload Safety** | Pruned stale weak `CARDED` shadow references (`shadow.rs`), re-checked texture upload arena state (`texevents.rs`), and added piece upload failure rejection + `ready` guards (`pieces.rs`) to prevent long-session leaks and upload stalls. |
| **Story Mission Crash Guards &amp; Input** | Added runtime crash guards for known story-mission script traps (`+0x3de5030`, `+0x4aad563` in `script_guard.rs` / `script_report.rs`) and throttled idle SDL GameInput polling to `16 ms` (`sdl.rs`). |
| **SF90 F9 DIN Motorsport Redesign** | Switched F9 overlay typography to native Windows **DIN Motorsport (`Bahnschrift`)**, added the bold angular **GT Twin-Blade `W`** vector emblem across Compiling, Compact, and Detailed headers, and highlighted **`WHISKEY`** in an ember-amber rounded pill (`cask.rs`, `font.rs`). |

---

## What's Included

### Launcher (`Whiskey.exe`)
- **Hardware-aware setup, zero forced overrides:** Reads your GPU, VRAM, RAM, and SSD pagefile at startup. Fresh installs stay Stock/OFF; click **Auto-Apply Recommended** anytime if you want a tuned starting point.
- **System tab:** Flags driver issues, NVIDIA 1024 MiB Shader Heap, High-Performance GPU routing, NVIDIA DRS VSync conflicts, HAGS, overlays, and lets you configure a `16 / 24 / 32 GB` Windows Pagefile on an internal SSD.
- **Add-ons &amp; Languages:** Direct GitHub install/toggle for **MFG Unlocker** and **VISE** (default `F4`), offline bonus pack toggles, 13 built-in game languages via `LARP_GAME_LOCALE`, and a 1-click isolated Indonesian subtitle installer that never modifies original game files.
- **Live Console &amp; EN/ID UI:** Real-time session summary (`Base FPS`, `FG`, `Peak VRAM`, `Max Freeze`, `Free RAM`, `Avail Commit`) with `All / Warnings / Errors` filters and full English / Indonesian interface + tooltips.

### Runtime (`larp.exe`, `x86-64-v3`)
- **6 GB VRAM Anti-Spill Guard:** Holds a 384 MiB WDDM headroom cushion on `< 7 GB` GPUs when Frame Generation is active (Native NGX, Streamline, or FSR) so Windows stops spilling textures into Shared RAM.
- **Anti-Freeze Shader Pacing:** Caps new graphics shader waits (`16 ms`) while P-core boosted workers finish compiling in the background, keeping high-speed city driving free of multi-second locks.
- **Depth-2 FG Pacing &amp; Reflex 2:** Depth-2 pre-tick fence cap keeps GPU usage near 96–100% across Native NGX and Streamline FG (`2x–6x`), with Reflex 2 Frame Warp working alongside or without FG.
- **SF90 Modena F9 &amp; F10 HUD:** Slanted hero telemetry (`SHOWN + REAL FPS`, `FRAMETIME + SPIKE`, `VRAM + TARGET`), **Frame Trace B** (`-12&deg;` speed-bars), centered **WHISKEY SETTINGS** F10 modal, 4 screen corners, and 11 live-synced color themes.
- **Visual &amp; QoL fixes:** Replaced pixel-shader `quad_mask` anti-flicker fix, water reflection temporal-resolve neon-halo fix, live Crowd/Traffic/Object LOD controls, and auto controller/keyboard prompt switching.

---

## Requirements

| | Minimum | Recommended |
| :--- | :--- | :--- |
| **OS** | Windows 10 x64 (with WebView2) | Windows 11 24H2+ x64 |
| **CPU** | x86-64-v3 (AVX2), 6+ cores | 8+ cores / 16 threads |
| **GPU** | DX12 SM 6.6, Mesh Shaders, DXR 1.1 (6 GB VRAM) | 8–12 GB+ VRAM (RTX 40 / RX 7000+) |
| **RAM** | 12 GB + 16–24 GB SSD Pagefile | 32 GB |
| **Storage** | Internal NVMe SSD | Internal NVMe SSD |

---

## Setup &amp; Updating

1. Download the ZIP matching your GPU from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) (`Whiskey-v0.7.7-NVIDIA-windows.zip` or `Whiskey-v0.7.7-AMD-windows.zip`) and check `SHA256SUMS.txt` if you like.
2. Extract to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`). Everything needed (`Whiskey.exe`, `larp.exe`, `D3D12\`, `SDL3.dll`, `shader-replace\`) is already at the root.
3. Drop your own upscaler SDK folders (`dlss\`, `fsr\`, and optionally `streamline\`) next to `larp.exe`.
4. Launch **`Whiskey.exe`**:
   - Set your title folder under **Settings &rarr; Game &amp; Folders** (or use Auto Scan).
   - Clear any yellow warnings in the **System** tab (NVIDIA Shader Heap 1024 MiB, High-Perf GPU, SSD Pagefile).
   - Optionally tune **Whiskey Tuning** or click **Auto-Apply Recommended**, run **Prepare Shaders** on a fresh setup, then click **Play**.

**Updating from v0.7.0 – v0.7.6:** Just open Whiskey Launcher and click **Check Update** at the bottom-left (or open **Version Vault** to rollback to any previous release in 1 click).

---

## Common Fixes

<details>
<summary><strong>Crash <code>0x887A0005</code> (DXGI_ERROR_DEVICE_REMOVED) on NVIDIA</strong></summary>

Open the **System** tab and click **NVIDIA Shader Heap 1024 MiB** (accept UAC once), then restart the game.
</details>

<details>
<summary><strong>Crash <code>0x8007000E</code> (Out of Memory) on 12 GB RAM</strong></summary>

1. Enable **Whiskey &le;12 GB RAM Mode** in **Whiskey Tuning**.
2. Set a `16–24 GB` Windows Pagefile on an internal SSD via the **System** tab.
3. Close heavy browser tabs or click **Trim Background RAM** on the **Play** tab before launching.
</details>

<details>
<summary><strong>VRAM spilling into Shared RAM on 6 GB cards</strong></summary>

1. Set **Texture Detail** to `1 level down` (avoid `full` on 6 GB GPUs).
2. Enable **6 GB VRAM Optimization**, **UI Half-Res Targets**, and **6 GB VRAM Anti-Spill Guard** in **Whiskey Tuning**.
</details>

<details>
<summary><strong>Streamline logging <code>DRS VSync mode (Force ON)</code> errors</strong></summary>

Open **NVIDIA Control Panel &rarr; Manage 3D Settings**, set **Vertical sync** to **Use the 3D application setting** (both Global Settings and `larp.exe` in Program Settings), and click Apply.
</details>

---

<details>
<summary><strong>Bahasa Indonesia</strong></summary>

<br />

**Whiskey** adalah launcher Windows x64 (`Whiskey.exe`) sekaligus runtime D3D12 (`larp.exe`, `x86-64-v3`) yang diracik supaya laptop **6 GB VRAM / 12 GB RAM** tetap enak dimainkan tanpa bikin PC spek tinggi kehilangan kualitas atau performa.

- **Edisi NVIDIA &amp; AMD terpisah:** Unduh ZIP sesuai GPU yang dipakai. User `v0.7.0` / `v0.7.1` / `v0.7.2` bisa langsung klik **Check Update** di pojok kiri bawah launcher — update otomatis tanpa menghapus save, config, shader cache, atau folder SDK.
- **Default bersih di v0.7.3:** Semua toggle **Whiskey Tuning**, Dynamic Weather / Rain Fix, Frame Generation, Reflex 2 Frame Warp, dan DLSS 5 mulai dalam kondisi **OFF / Stock / Auto** untuk instalasi baru. Bebas atur sendiri, atau klik **Auto-Apply Recommended** biar disesuaikan sama hardware.
- **Baru di v0.7.7 (0% rebuild shader cache):**
  - **Gate 2.2 Frame-LRU PSO Eviction:** Pembersihan otomatis PSO grafis yang lama tidak terpakai saat 6 GB VRAM Guard aktif (`HIGH_WATER=2048`, `COLD_FRAMES=3600`, override `LARP_PSO_LRU=0/1`). Menahan `in_no_pool_mb` tetap rata saat sesi panjang dan menjaga VRAM 6 GB di bawah budget (`5,063 / 5,152 MB` median di `7,207 draws/frame`) dengan `0` dropped draws.
  - **Pre-FG Idle GPU Heap Trim:** Mengosongkan slab, piece, dan GPU heap idle tepat sebelum Streamline DLSS-G mengalokasikan buffer Optical Flow / FG, memangkas spam warning `manageVRAM` hingga ~97%.
  - **Optimasi CPU Hot-Path + Keamanan Memori:** Konversi 6 hot-path GPU dari SipHash ke `FastMap`/`FastSet`, pruning weak-ref `CARDED` di `shadow.rs`, re-check upload arena di `texevents.rs`, dan `ready` guard di `pieces.rs`.
  - **Story Mission Crash Guards + SDL Idle Polling:** Proteksi crash skrip misi cerita (`+0x3de5030`, `+0x4aad563`) dan throttling polling SDL GameInput saat idle ke `16 ms`.
  - **Redesign Tipografi &amp; Header F9:** Font utama overlay F9 beralih ke **DIN Motorsport (`Bahnschrift` native Windows)**, emblem vektor **GT Twin-Blade `W`** baru di header Compiling/Compact/Detailed, serta highlight pill **`WHISKEY`** ember-amber.

**Cara pasang singkat:**
1. Unduh ZIP sesuai GPU dari [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest), ekstrak ke SSD internal (misal `D:\WHISKEY LAUNCHER`).
2. Taruh folder SDK upscaler (`dlss\`, `fsr\`, opsional `streamline\`) di sebelah `larp.exe`.
3. Jalankan `Whiskey.exe`, arahkan folder game di **Settings &rarr; Game &amp; Folders**, bereskan warning kuning di tab **System**, lalu klik **Play**.

</details>

---

## Build From Source

**Launcher (`Whiskey.exe`)** — Rust + Tauri v2:
```powershell
cd whiskey-launcher/src-tauri

# NVIDIA Edition
cargo build --release --no-default-features --features edition-nvidia

# AMD Edition
cargo build --release --no-default-features --features edition-amd
```

**Runtime (`larp.exe`)** — Rust + MSVC + Windows 11 SDK:
```powershell
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --release --bin larp
```

## License &amp; Credits

Licensed under **GNU GPL v3.0 or later** ([LICENSE](LICENSE)). See [CREDITS.md](CREDITS.md) for upstream projects and contributors.
