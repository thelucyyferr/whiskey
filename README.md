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
    <a href="#whats-new-in-v072">What's New</a> &middot;
    <a href="#pick-your-edition">Download</a> &middot;
    <a href="#setup--updating">Setup</a> &middot;
    <a href="#common-fixes">Fixes</a> &middot;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &middot;
    <a href="#build-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey v0.7.2 Dashboard" width="92%" />
</div>

> **Bring your own files:** No copyrighted assets, title binaries, or proprietary upscaler SDKs (`dlss/`, `fsr/`, `streamline/`) ship in this repo or its releases.

---

## Pick Your Edition

Every release ships two clean root-level ZIPs with `Whiskey.exe`, `larp.exe` (`x86-64-v3`, Full LTO), `D3D12\D3D12Core.dll` (Agility SDK 1.620.2), `SDL3.dll`, `shader-replace\`, and VC++ runtimes ready out of the box.

| Edition | Download Package | Built For |
| :--- | :--- | :--- |
| **NVIDIA Edition** | `Whiskey-v0.7.2-NVIDIA-windows.zip` | RTX 20 / 30 / 40 / 50 — DLSS SR, Native NGX &amp; Streamline FG (2x–6x), Reflex 2 Frame Warp, opt-in DLSS 5 Neural Rendering |
| **AMD Edition** | `Whiskey-v0.7.2-AMD-windows.zip` | Radeon RX 6000 / 7000 / 9000 — FSR 3/4 upscaling, FSR Frame Generation, AMD RT tuning |

> **Already on v0.7.0 or v0.7.1?** Open Whiskey and click **Check Update** in the bottom-left sidebar. It pulls the right edition for your GPU, syncs `shader-replace\` and `SDL3.dll`, and leaves your saves, config, shader cache, and SDK folders untouched.
>
> **Clean fresh-install defaults:** Starting in `v0.7.2`, every Whiskey Tuning toggle, Frame Generation, Reflex 2 Frame Warp, and DLSS 5 starts **OFF / Stock / Auto** on a fresh install so you decide what to turn on (or hit **Auto-Apply Recommended** for your hardware).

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
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning" />
      <br /><sub><b>Whiskey Tuning</b> &mdash; Clean Stock defaults with 1-click Hardware Auto-Apply</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/f9-overlay.png" alt="Cask Reserve F9 Overlay" />
      <br /><sub><b>Cask Reserve F9 HUD</b> &mdash; Live FPS/FG, 1%/0.1% lows, CPU/RAM &amp; VRAM pools</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/console-tab.png" alt="Console & Diagnostics" />
      <br /><sub><b>Console &amp; Telemetry</b> &mdash; VRAM, Free RAM, Avail Commit, freeze/PSO tracking</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/splash-screen.png" alt="Startup Hardware Check" />
      <br /><sub><b>Startup Check</b> &mdash; GPU, VRAM, physical RAM &amp; SSD Pagefile detection</sub>
    </td>
  </tr>
</table>

---

## What's New in v0.7.2

A quick look at what landed since `v0.7.1` — see [CHANGELOG.md](CHANGELOG.md) for the full release history.

| Area | What Changed |
| :--- | :--- |
| **D3D12 Translation** | 4 KiB striped dirty-tracked sub-range `OwnedSend` uploads (skips untouched CPU buffer stripes), skip redundant draw-state clears on recycled lists, cutscene &amp; `>300m` camera-cut DLSS/FG resets + eviction alignment, and 64 MiB whole-committed geometry buffers with 1 Hz reclaim for non-sparse GPUs. |
| **Anti-Freeze Driving** | Background shader workers now dynamically promote off E-cores onto P-cores (`THREAD_PRIORITY_NORMAL`, EcoQoS off) whenever a draw blocks on a compile, plus hybrid-scaled list translators (`6` on &le;16T / `8` on &gt;16T), lock-free `mips::sent`, paced mip compaction, and a persistent NVMe ZLIB cache (`4 GB` default). |
| **6 GB VRAM Efficiency** | Pre-prime L3 holds cleanly until world live, 64 MiB SLRU hot-mip floor stops hot textures from thrashing, producer-segregated 4 MiB copy slabs with 1 Hz `sweep_empty()` &amp; `trim_bind_spares()`, and 0% downgrade on 8 GB+ cards. |
| **AVX2+FMA Audio** | Dedicated P-core Opus (`larp-apu-0..2`) &amp; DSP (`larp-dsp-0`) workers at `HIGHEST` priority, AVX2+FMA FFT &amp; 4-way batched reverb convolver with silent-partition skip, XMA quant-step &amp; 64-bit reservoir fix, EcoQoS opt-out + FTZ/DAZ, and pure on-demand audio (`LARP_AUDIO_BUFFER_MS=0`). |
| **New Controls** | **Object LOD Distance** (`60%–150%`) in Graphics + F10, **DLSS 5 Neural Rendering** (opt-in, default OFF, VRAM/driver/SHA-256 guardrails), **Reflex 2 Frame Warp** active with both FG ON and FG OFF, and **13 official languages** + 1-click isolated Indonesian subtitle pack in Advanced. |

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
- **Cask Reserve F9 HUD:** Compact and detailed overlay with live FPS/FG, 1% &amp; 0.1% lows, process/PC/thread CPU %, physical resident RAM, VRAM pool bars, 4 screen corners, and 11 color themes.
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

1. Download the ZIP matching your GPU from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) (`Whiskey-v0.7.2-NVIDIA-windows.zip` or `Whiskey-v0.7.2-AMD-windows.zip`) and check `SHA256SUMS.txt` if you like.
2. Extract to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`). Everything needed (`Whiskey.exe`, `larp.exe`, `D3D12\`, `SDL3.dll`, `shader-replace\`) is already at the root.
3. Drop your own upscaler SDK folders (`dlss\`, `fsr\`, and optionally `streamline\`) next to `larp.exe`.
4. Launch **`Whiskey.exe`**:
   - Set your title folder under **Settings &rarr; Game &amp; Folders** (or use Auto Scan).
   - Clear any yellow warnings in the **System** tab (NVIDIA Shader Heap 1024 MiB, High-Perf GPU, SSD Pagefile).
   - Optionally tune **Whiskey Tuning** or click **Auto-Apply Recommended**, run **Prepare Shaders** on a fresh setup, then click **Play**.

**Updating from v0.7.0 / v0.7.1:** Just open Whiskey Launcher and click **Check Update** at the bottom-left.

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

- **Edisi NVIDIA &amp; AMD terpisah:** Unduh ZIP sesuai GPU yang dipakai. User `v0.7.0` / `v0.7.1` bisa langsung klik **Check Update** di pojok kiri bawah launcher — update otomatis tanpa menghapus save, config, shader cache, atau folder SDK.
- **Default bersih di v0.7.2:** Semua toggle **Whiskey Tuning**, Frame Generation, Reflex 2 Frame Warp, dan DLSS 5 mulai dalam kondisi **OFF / Stock / Auto** untuk instalasi baru. Bebas atur sendiri, atau klik **Auto-Apply Recommended** biar disesuaikan sama hardware.
- **Baru di v0.7.2:**
  - **Translasi D3D12 lebih hemat CPU &amp; PCIe:** Upload buffer objek pakai dirty-tracking per 4 KiB, skip clear state ganda, reset DLSS/FG otomatis saat potong kamera/cutscene (`>300m`), dan reclaim buffer geometri 64 MiB untuk GPU non-sparse.
  - **Anti-freeze pas ngebut:** Worker shader otomatis naik ke P-core saat ada draw yang menunggu compile, translator list ikut skala core, dan cache NVMe ZLIB permanen (`4 GB`).
  - **Audio AVX2+FMA bebas brebet:** Worker Opus &amp; DSP khusus di P-core (`HIGHEST`), reverb AVX2+FMA, perbaikan XMA decoder, dan audio on-demand murni (`LARP_AUDIO_BUFFER_MS=0`).
  - **Kontrol baru:** **Object LOD Distance** (`60%–150%`), **DLSS 5 Neural Rendering** (opt-in, default OFF), **Reflex 2 Frame Warp** aktif baik dengan FG ON maupun FG OFF, serta **13 bahasa resmi** + installer 1-klik subtitle Bahasa Indonesia terisolasi (tanpa ubah file asli game).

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
