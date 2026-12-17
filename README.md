<div align="center">
  <br />
  <img src="assets/whiskey-logo.png" alt="Whiskey" width="96" height="96" />
  <h1>Whiskey</h1>
  <p>Windows x64 launcher and tuned D3D12 runtime, built mostly for 6 GB VRAM / 12 GB RAM laptops and mid-range PCs.</p>

  <p>
    <a href="https://github.com/thelucyyferr/whiskey/releases/latest">
      <img src="https://img.shields.io/github/v/release/thelucyyferr/whiskey?style=for-the-badge&color=e2933b&labelColor=181411&label=Release" alt="Latest Release" />
    </a>
    <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-241d17?style=for-the-badge&labelColor=181411" alt="Windows x64" />
    <img src="https://img.shields.io/badge/Lang-EN%20%7C%20ID-241d17?style=for-the-badge&labelColor=181411" alt="EN / ID" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-e2933b?style=for-the-badge&labelColor=181411" alt="GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="#screenshots">Screenshots</a> &middot;
    <a href="#whats-included">What's Included</a> &middot;
    <a href="#setup">Setup</a> &middot;
    <a href="#common-fixes">Common Fixes</a> &middot;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &middot;
    <a href="#build-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey Launcher" width="90%" />
</div>

> **Note:** No game files, copyrighted assets, or proprietary upscaler DLLs (`dlss/`, `fsr/`, `streamline/`) are included in this repo or its releases. Bring your own files.

---

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/splash-screen.png" alt="Boot splash" />
      <br /><sub>Startup hardware check (GPU, VRAM, RAM, Pagefile)</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning" />
      <br /><sub>Whiskey Tuning tab (VRAM, RT, streaming, workers)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/f9-overlay.png" alt="F9 overlay" />
      <br /><sub>F9 performance overlay (compact &amp; full telemetry)</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/console-tab.png" alt="Console tab" />
      <br /><sub>Live Console with All / Warnings / Errors filter</sub>
    </td>
  </tr>
</table>

---

## What's Included

### Launcher (`Whiskey.exe`)
- **Separate NVIDIA &amp; AMD builds:** Pick the ZIP that matches your GPU. Built-in **Check Update** pulls the right edition automatically without wiping your saves, settings, or shader cache.
- **Hardware presets:** Reads your GPU VRAM, RAM, and pagefile on first launch and suggests working defaults instead of forcing you to guess env vars.
- **System tab:** Checks driver version, NVIDIA 1024 MiB shader heap, High-Performance GPU routing, HAGS, background overlays, and lets you set a Windows Pagefile (`16 / 24 / 32 GB`) on an internal SSD.
- **Add-ons tab:** Direct GitHub install/remove/toggle for **MFG Unlocker** and **VISE**, plus custom local add-ons and offline bonus pack toggles.
- **EN / ID UI:** Switch between English and Indonesian anytime, including all `(i)` info tooltips.

### Runtime (`larp.exe`, `x86-64-v3`)
- **6 GB VRAM Anti-Spill Guard:** Reserves 384 MiB of WDDM headroom on `< 7 GB` GPUs when Frame Generation is on (Native NGX, Streamline, or FSR) so Windows stops spilling textures into Shared RAM.
- **Anti-Freeze Shader Wait (`16 ms`) &amp; Drawn PSO Retention:** Caps new graphics shader waits per frame while background workers finish compiling, cutting out multi-second driving freezes.
- **Depth-2 FG Pacing:** Lets the GPU stay near 95-100% utilization with Native NGX or Streamline FG (2x-6x) and Reflex 2 Frame Warp, without the CPU/GPU idle bubbles from depth-1 fence waits.
- **Cask Reserve F9 HUD:** Compact and detailed in-game overlay with live FPS/FG FPS, 1% &amp; 0.1% lows, CPU/thread load, physical RAM, VRAM pool breakdown, 4 screen corners, and 11 color themes.
- **Extra controls &amp; fixes:** Live Crowd &amp; Traffic Density sliders (launcher + F10), water reflection temporal-resolve neon halo fix, auto controller/keyboard prompt switching, and bundled Agility SDK (`D3D12\D3D12Core.dll`) + `SDL3.dll`.

---

## Requirements

| | Minimum | Recommended |
| :--- | :--- | :--- |
| **OS** | Windows 10 x64 (with WebView2) | Windows 11 24H2+ x64 |
| **CPU** | x86-64-v3 (AVX2), 6+ cores | 8+ cores / 16 threads |
| **GPU** | DX12 SM 6.6, Mesh Shaders, DXR 1.1 (6 GB VRAM) | 8-12 GB+ VRAM (RTX 40 / RX 7000+) |
| **RAM** | 12 GB + 16-24 GB SSD Pagefile | 32 GB |
| **Drive** | Internal NVMe SSD | Internal NVMe SSD |

---

## Setup

1. Grab the latest ZIP for your GPU from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) (`Whiskey-vX.Y.Z-NVIDIA-windows.zip` or `Whiskey-vX.Y.Z-AMD-windows.zip`).
2. Extract it to an internal SSD folder, e.g. `D:\WHISKEY LAUNCHER`. `larp.exe`, `D3D12\`, `SDL3.dll`, and `shader-replace\` are already in the root folder.
3. Put your own upscaler SDK folders (`dlss\`, `fsr\`, and optionally `streamline\`) next to `larp.exe`.
4. Run **`Whiskey.exe`**:
   - Point **Settings -> Game &amp; Folders** to your title directory (or hit Auto Scan).
   - Check the **System** tab for any yellow warnings (NVIDIA Shader Heap 1024 MiB, High-Perf GPU, SSD Pagefile).
   - Hit **Prepare Shaders** if it's a fresh install, then click **Play**.

Already on an older version? Open Whiskey and click **Check Update** in the bottom-left corner.

---

## Common Fixes

<details>
<summary><strong>Crash <code>0x887A0005</code> (DXGI_ERROR_DEVICE_REMOVED) on NVIDIA</strong></summary>

Go to the **System** tab and click **NVIDIA Shader Heap 1024 MiB** (accept UAC once), then restart the game.
</details>

<details>
<summary><strong>Crash <code>0x8007000E</code> (Out of Memory) on 12 GB RAM</strong></summary>

1. Turn on **Whiskey &le;12 GB RAM Mode** in **Whiskey Tuning**.
2. Set a `16-24 GB` Windows Pagefile on an internal SSD via the **System** tab.
3. Close heavy browser tabs / hit **Trim Background RAM** on the **Play** tab before launching.
</details>

<details>
<summary><strong>VRAM spilling into Shared RAM on 6 GB cards</strong></summary>

1. Keep **Texture Detail** at `1 level down` (avoid `full` on 6 GB GPUs).
2. Keep **6 GB VRAM Optimization**, **UI Half-Res Targets**, and **6 GB VRAM Anti-Spill Guard** turned ON in **Whiskey Tuning**.
</details>

<details>
<summary><strong>Streamline logging <code>DRS VSync mode (Force ON)</code> errors</strong></summary>

Open **NVIDIA Control Panel -> Manage 3D Settings**, find **Vertical sync** (check both Global Settings and `larp.exe` in Program Settings), set it to **Use the 3D application setting**, and click Apply.
</details>

---

<details>
<summary><strong>Bahasa Indonesia</strong></summary>

<br />

**Whiskey** itu launcher Windows x64 (`Whiskey.exe`) sekalian runtime D3D12 (`larp.exe`, `x86-64-v3`) yang dibikin biar laptop **6 GB VRAM / 12 GB RAM** dan PC spek menengah tetap nyaman main tanpa ribet edit file config manual.

- **Edisi NVIDIA &amp; AMD terpisah:** Tinggal download ZIP sesuai VGA lu. Fitur **Check Update** di dalam launcher otomatis narik edisi yang cocok tanpa ngapus save, setting, atau shader cache.
- **Tuning buat 6 GB VRAM &amp; 12 GB RAM:** Ada **6 GB VRAM Anti-Spill Guard** (cadangan 384 MB biar VRAM nggak luber ke Shared RAM pas pakai FG), **Anti-Freeze Shader Wait (16 ms)** biar nggak ngefreeze berdetik-detik pas nyetir, mode **RAM &le;12 GB**, plus slider **Crowd &amp; Traffic Density** langsung di launcher dan menu F10.
- **HUD F9 Cask Reserve:** Tampilan compact &amp; detail dengan FPS/FG FPS, 1% &amp; 0.1% low, CPU/Thread, RAM fisik, rincian VRAM, 4 posisi sudut, dan 11 tema warna.
- **Add-ons, System &amp; Console:** Install/hapus **MFG Unlocker** dan **VISE** tinggal klik, atur Pagefile SSD &amp; NVIDIA Shader Heap langsung dari tab **System**, plus Console dengan filter **All / Warnings / Errors** dan bahasa **EN / ID**.

**Cara pasang singkat:**
1. Download ZIP sesuai VGA lu di [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest), ekstrak ke SSD (misal `D:\WHISKEY LAUNCHER`).
2. Taruh folder SDK upscaler (`dlss\`, `fsr\`, opsional `streamline\`) di sebelah `larp.exe`.
3. Buka `Whiskey.exe`, pilih folder game di **Settings -> Game &amp; Folders**, beresin warning di tab **System**, lalu klik **Play**.

</details>

---

## Build From Source

**Launcher (`Whiskey.exe`)** (Rust + Tauri v2):
```powershell
cd whiskey-launcher/src-tauri

# NVIDIA Edition
cargo build --release --no-default-features --features edition-nvidia

# AMD Edition
cargo build --release --no-default-features --features edition-amd
```

**Runtime (`larp.exe`)** (Rust + MSVC + Windows 11 SDK):
```powershell
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --release --bin larp
```

## License &amp; Credits

Licensed under **GNU GPL v3.0 or later** ([LICENSE](LICENSE)). See [CREDITS.md](CREDITS.md) for upstream projects and contributors.
