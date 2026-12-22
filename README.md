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
    <a href="#whats-new-in-v076">What's New</a> &middot;
    <a href="#pick-your-edition">Download</a> &middot;
    <a href="#setup--updating">Setup</a> &middot;
    <a href="#common-fixes">Fixes</a> &middot;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &middot;
    <a href="#build-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey v0.7.6 Dashboard" width="92%" />
</div>

> **Bring your own files:** No copyrighted assets, title binaries, or proprietary upscaler SDKs (`dlss/`, `fsr/`, `streamline/`) ship in this repo or its releases.

---

## Pick Your Edition

Every release ships two clean root-level ZIPs (plus optional NSIS `.exe` installer builds) with `Whiskey.exe`, `larp.exe` (`x86-64-v3`, Full LTO), `D3D12\D3D12Core.dll` (Agility SDK 1.620.2), `SDL3.dll`, `shader-replace\`, `xess\` (Intel XeSS SDK 3.0.2), and VC++ runtimes ready out of the box.

| Edition | Download Package | Built For |
| :--- | :--- | :--- |
| **NVIDIA Edition** | `Whiskey-v0.7.6-NVIDIA-windows.zip` | RTX 20 / 30 / 40 / 50 — DLSS SR (Full Presets + Smart Auto), Intel XeSS SR/FG, Native NGX &amp; Streamline FG (2x–6x), Reflex 2 Frame Warp, opt-in DLSS 5 Neural Rendering |
| **AMD Edition** | `Whiskey-v0.7.6-AMD-windows.zip` | Radeon RX 6000 / 7000 / 9000 — FSR 3/4, Intel XeSS SR/FG (2x–4x), MVFG (up to 6x), AMD RT tuning |

> **Already on v0.7.0 – v0.7.5?** Open Whiskey and click **Check Update** in the bottom-left sidebar. It opens the unified **Whiskey Updater &amp; Version Vault** popup — pull the latest release for your GPU or **1-click Rollback** to any previous GitHub version without touching your saves, config, shader cache, or SDK folders.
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
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning v0.7.6" />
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

## What's New in v0.7.6

A complete summary of what landed in `v0.7.6` (**0% shader cache rebuild** — keep your existing shader cache warm):

| Area | What Changed |
| :--- | :--- |
| **SF90 Modena F9 &amp; F10 Redesign** | Brand-new **SF90 Modena Deck** across F9 Detailed &amp; F9 Compact (`cask.rs`, `perf.rs`): 3 slanted hero telemetry cells (`SHOWN + REAL FPS`, `FRAMETIME + SPIKE`, `VRAM + TARGET`), **Frame Trace B** (36 skewed `-12&deg;` speed-bars), compact GPU/CPU/VRAM gauges, 6-pool breakdown, updated *Compiling Pipelines* banner, and a centered **WHISKEY SETTINGS** F10 modal (`look.rs`). |
| **Intel XeSS SR + XeSS FG (2x–4x)** | Full native integration of **Intel XeSS Super Resolution** (`xess.rs`) and **Intel XeSS Frame Generation** (`xefg.rs`, SDK 3.0.2 with XeLL low-latency &amp; HUD-less tagging across both direct and exposure/filtered present paths). Works on any SM 6.4+ GPU (2x on RTX/Radeon, up to 4x on Intel Arc) with `xess\` DLLs bundled. |
| **6 GB VRAM Compaction &amp; VRS** | Added `texheap` fragmentation compaction (`mips.rs`), `LARP_SEND_AS_PREPARED=0` for 6 GB/12 GB modes, `ELASTIC_BASE` pager fix, DLSS live leak trim + cooldown, and working **Variable-Rate Shading (`vrs_enabled = on`)** toggle. Verified on a **58-minute 6 GB RTX 4050 run (`0` errors, `0` crashes, median VRAM `5147 / 5152 MB`)**. |
| **DLSS Presets + Smart Auto** | Expanded NVIDIA DLSS presets (`Default/Auto`, `K`, `M`, `L`, `J`, `E`, `F`, `D`, `C`, `B`, `A`). In `Default (Auto)` mode, Whiskey automatically picks **L** (`&le;38%`), **M** (`39–55%`), or **K** (`&gt;55%`). |
| **Unified Updater + 1-Click Rollback** | **Check Update** now opens a single unified Whiskey popup with **Latest Update** and **Version Vault (Rollback)** tabs — browse up to 12 GitHub releases and **1-click download &amp; rollback** directly inside the launcher. |
| **Launcher UX &amp; Setup Polish** | Added **Show Changed (N)** drawer with per-setting &amp; Reset All, clean **Play Split-Button Menu** (*Instant Launch*, *Warm &amp; Launch*, *Shader Pre-Warm*, *Engine Switches*, *Add-on Vault*), **First-Time Setup Wizard**, automatic `00000000 &rarr; 7952987A` save recovery, Yellow-Cast Reduction, First-Person FOV + controller shortcut, Headlight Shadow Ripple fix, 16:10 native support, and NSIS `.exe` installer config. |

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

1. Download the ZIP matching your GPU from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) (`Whiskey-v0.7.6-NVIDIA-windows.zip` or `Whiskey-v0.7.6-AMD-windows.zip`) and check `SHA256SUMS.txt` if you like.
2. Extract to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`). Everything needed (`Whiskey.exe`, `larp.exe`, `D3D12\`, `SDL3.dll`, `shader-replace\`) is already at the root.
3. Drop your own upscaler SDK folders (`dlss\`, `fsr\`, and optionally `streamline\`) next to `larp.exe`.
4. Launch **`Whiskey.exe`**:
   - Set your title folder under **Settings &rarr; Game &amp; Folders** (or use Auto Scan).
   - Clear any yellow warnings in the **System** tab (NVIDIA Shader Heap 1024 MiB, High-Perf GPU, SSD Pagefile).
   - Optionally tune **Whiskey Tuning** or click **Auto-Apply Recommended**, run **Prepare Shaders** on a fresh setup, then click **Play**.

**Updating from v0.7.0 – v0.7.5:** Just open Whiskey Launcher and click **Check Update** at the bottom-left (or open **Version Vault** to rollback to any previous release in 1 click).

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
- **Baru di v0.7.6 (0% rebuild shader cache):**
  - **Desain Baru F9 &amp; F10 (SF90 Modena + Frame Trace B):** 3 sel hero miring (`SHOWN + REAL FPS`, `FRAMETIME + SPIKE`, `VRAM + TARGET`), grafik **Frame Trace B** 36 bar miring `-12&deg;`, banner *Compiling Pipelines* baru, serta modal kotak terpusat **WHISKEY SETTINGS** (F10).
  - **Intel XeSS SR + XeSS FG (2&times;–4&times;):** Integrasi penuh Intel XeSS Super Resolution &amp; Frame Generation (SDK 3.0.2 + XeLL) untuk semua GPU SM 6.4+ (2&times; di RTX/Radeon, hingga 4&times; di Intel Arc), lengkap dengan DLL `xess\`.
  - **Compaction VRAM 6 GB + VRS + Smart Auto DLSS Preset:** Compaction fragmentasi `texheap`, `LARP_SEND_AS_PREPARED=0`, toggle **Variable-Rate Shading (`vrs_enabled`)**, dan preset DLSS lengkap (`Default/Auto` otomatis pilih `L` / `M` / `K`). Teruji 58 menit non-stop di RTX 4050 6 GB (`0` error, `0` crash, median VRAM `5147 / 5152 MB`).
  - **Launcher UX Baru:** Popup **Check Update + Version Vault (1-klik Rollback)** terpadu, menu **Play** split-button bersih, drawer **Show Changed (N)**, **First-Time Setup Wizard**, auto-recovery save `00000000 &rarr; 7952987A`, Yellow-Cast Reduction, dan First-Person FOV.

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
