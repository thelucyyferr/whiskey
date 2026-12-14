<div align="center">
  <br />
  <img src="assets/whiskey-logo.png" alt="Whiskey" width="104" height="104" />
  <h1>Whiskey</h1>
  <p><strong>Standalone Windows x64 Compatibility Launcher &amp; Tuned D3D12 Runtime</strong></p>
  <p>Crafted for 6 GB VRAM &amp; &le;12 GB RAM laptops and modern PCs — zero clutter, zero visual compromise, full control.</p>

  <p>
    <a href="https://github.com/thelucyyferr/whiskey/releases/latest">
      <img src="https://img.shields.io/github/v/release/thelucyyferr/whiskey?style=for-the-badge&color=e2933b&labelColor=181411&label=Latest%20Release" alt="Latest Release" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-241d17?style=for-the-badge&labelColor=181411" alt="Windows x64" />
    <img src="https://img.shields.io/badge/UI-EN%20%7C%20ID-241d17?style=for-the-badge&labelColor=181411" alt="EN / ID" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-e2933b?style=for-the-badge&labelColor=181411" alt="GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="#preview">Preview</a> &nbsp;&middot;&nbsp;
    <a href="#key-features">Features</a> &nbsp;&middot;&nbsp;
    <a href="#quick-start">Quick Start</a> &nbsp;&middot;&nbsp;
    <a href="#troubleshooting">Troubleshooting</a> &nbsp;&middot;&nbsp;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &nbsp;&middot;&nbsp;
    <a href="#building-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey Launcher Dashboard" width="92%" />
</div>

<br />

> **Notice:** This repository and its releases contain **no game files, game code, copyrighted assets, or proprietary SDK DLLs**. You must supply your own compatible title files and archives.

---

## Preview

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/splash-screen.png" alt="Whiskey Adaptive Boot Splash" />
      <br /><sub><strong>Adaptive Boot Splash &amp; Logo Morph</strong> — scans GPU/VRAM, RAM &amp; Pagefile on launch</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning Tab" />
      <br /><sub><strong>Whiskey Tuning</strong> — zero-visual-loss CPU, NVMe, RT &amp; VRAM controls</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/f9-overlay.png" alt="Whiskey F9 Performance Overlay" />
      <br /><sub><strong>Custom Whiskey F9 Overlay</strong> — 3-row compact HUD &amp; full telemetry in 10 themes</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/console-tab.png" alt="Whiskey Live Console" />
      <br /><sub><strong>Live Console</strong> — White/Yellow/Red log classification, counters &amp; 1-click export</sub>
    </td>
  </tr>
</table>

---

## Key Features

### Hardware-Aware Launcher (`Whiskey.exe`)
- **First-Run Auto-Recommendations:** Reads your actual GPU VRAM, system RAM, and pagefile on first launch and offers a 1-click tailored profile right on the **Play** tab.
- **System Diagnostics &amp; Pagefile Manager:** Audits Driver, NVIDIA Shader Heap (`1024 MiB`), High-Performance GPU routing, HAGS, Overlays, and lets you configure a `16 / 24 / 32 GB` Windows Pagefile on any internal SSD directly from the **System** tab.
- **Built-In Add-ons Manager:** One-click GitHub install &amp; auto-setup for **VISE** (runs `Install-VISE.cmd` automatically + `Load with game` toggle) and **MFG Unlocker**, plus custom local ZIP/DLL add-ons with strict file verification.
- **Full EN / ID Localization &amp; Appearance Engine:** Instant **EN | ID** toggle (including all `(i)` tooltips), 4 themes, 7 accent palettes, corner radii, glass depth, and frameless standalone windows for **Prepare Shaders** &amp; **Check Update**.

### Tuned D3D12 Runtime (`bin\larp.exe` · `x86-64-v3`)
- **Zero-Visual-Loss Performance Tuning:**
  - **Async Queue Submit (`LARP_SUBMIT_AHEAD`)** — offloads D3D12 command submission to a dedicated worker thread for lower CPU frame-prep times.
  - **DirectStorage NVMe Cache (`2 / 4 / 6 GB`)** &amp; **Pipeline Compile Workers (`2 / 4 / 6`)** — faster world streaming and up to 2&times; faster startup pipeline loading.
  - **Keep Drawn Pipelines &amp; Quad Prewarm** — cuts camera-pan and interior-entry micro-stutters.
  - **RT Efficiency &amp; Pooled Target Reuse** — saves VRAM heap overhead without turning off reflections or GI.
- **6 GB VRAM &amp; &le;12 GB RAM Guards:** Calibrated stream pool budgets (`Auto / 3200 / 3500 / 4000 MB`), `UI Asset Cache` (`128 MB`) for snappy in-game menus, and silent NVIDIA DXCache trimming.
- **Whiskey Signature F9 Telemetry Overlay:** Ultra-compact **3-row F9 Compact HUD** (`FPS (FG) + ms`, `Render > Output`, `1% low`) and **F9 Detail** panel with always-on Frame Generation readout and 10 selectable **Panel Themes**.
- **Seamless Controls:** Live **Auto** button-prompt switching (`Keyboard` &harr; `Xbox` &harr; `PlayStation`) and clean map cursor hiding (`LARP_MAP_MOUSE=0`).

---

## Requirements

| Component | Minimum | Recommended |
| :--- | :--- | :--- |
| **OS** | Windows 10 64-bit (WebView2) | Windows 11 24H2+ 64-bit |
| **CPU** | x86-64-v3 (AVX2), 6+ cores | 8+ cores / 16 threads |
| **GPU** | DX12 SM 6.6, Mesh Shaders, DXR 1.1 (6 GB VRAM) | RTX 40-series / RX 7000+ (8–12 GB+ VRAM) |
| **RAM** | 12 GB RAM + 16–24 GB internal SSD Pagefile | 32 GB RAM |
| **Storage** | Internal NVMe SSD | Internal NVMe SSD |

---

## Quick Start

1. Download the latest archive from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) and extract it to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`).
2. Place your runtime libraries (`D3D12\`, `dlss\`, `fsr\`, `shader-replace\`, and optionally `streamline\`) inside `bin\` next to `larp.exe`.
3. Launch **`Whiskey.exe`**:
   - On first run, apply the tailored hardware recommendation banner on **Play** (or customize your own settings).
   - Open **Settings &rarr; Game &amp; Folders** to select your title folder (and optionally point **Shader Cache Folder** to an existing cache).
   - Open **System** to apply recommended fixes (NVIDIA Shader Heap `1024 MiB`, High-Performance GPU, internal SSD Pagefile).
4. Click **Prepare Shaders** (optional pre-warm) or press **Play**.

---

## Troubleshooting

<details>
<summary><strong>Crash <code>0x887A0005</code> (DXGI_ERROR_DEVICE_REMOVED) on NVIDIA GPUs</strong></summary>

Open **System** and click **NVIDIA Shader Heap 1024 MiB** (requires UAC once), then restart the session.
</details>

<details>
<summary><strong>Crash <code>0x8007000E</code> (Out of Memory) on 12 GB RAM systems</strong></summary>

1. Enable **Whiskey &le;12 GB RAM Mode** in **Whiskey Tuning**.
2. Use the built-in **Windows Pagefile Manager** in **System** to set `16–24 GB` on an internal NVMe SSD.
3. Click **Trim Background RAM** on **Play** before launching.
</details>

<details>
<summary><strong>Low-poly buildings or texture pop-in on 6 GB VRAM cards</strong></summary>

1. In **Whiskey Tuning**, set **Stream Pool Budget** to `Auto` or `3200 MB` (avoid `4000 MB` with Full textures on 6 GB cards).
2. Enable **Async Queue Submit**, **DirectStorage NVMe Cache (`4 GB`)**, and **RT Efficiency &amp; Pooled Target Reuse**.
</details>

---

<details>
<summary><strong>Bahasa Indonesia — Ringkasan &amp; Panduan Cepat</strong></summary>

<br />

**Whiskey** adalah launcher Windows x64 standalone (`Whiskey.exe`, Tauri v2 + Rust) dan runtime D3D12 (`bin\larp.exe`, `x86-64-v3`) yang dirancang khusus agar laptop **6 GB VRAM &amp; 12 GB RAM** maupun PC kelas menengah tetap mulus tanpa mengorbankan detail visual.

- **Splash Screen Adaptif &amp; Rekomendasi Otomatis:** Membaca spek GPU, VRAM, RAM, dan Pagefile saat pertama kali dibuka dan menyediakan tombol 1-klik **Terapkan Rekomendasi** di tab **Play**.
- **Whiskey Tuning Tanpa Bikin Burik:** Dilengkapi *Async Queue Submit*, *DirectStorage NVMe Cache* (`4–6 GB`), *Pipeline Compile Workers* (`4` worker), *Keep Drawn Pipelines &amp; Quad Prewarm*, serta *RT Efficiency &amp; Pooled Target Reuse*.
- **Custom Overlay F9 Khas Whiskey:** F9 Compact 3 baris ringkas (`FPS (FG) + ms`, `Render > Output`, `1% low`) &amp; F9 Detail dengan angka FG selalu tampil dan 10 tema warna.
- **Manajer Add-ons, Pagefile, Saves &amp; Console:** Auto-install VISE &amp; MFG Unlocker, atur Pagefile langsung dari tab **System**, filter log **All / Warnings / Errors** berwarna (Putih / Kuning / Merah), dan dukungan penuh **EN / ID**.

</details>

---

## Building From Source

**Launcher (`Whiskey.exe`)** — Rust `1.98.1` + Tauri v2:
```powershell
cd whiskey-launcher/src-tauri
cargo build --release
```

**Runtime (`larp.exe`)** — Rust `1.98.1` + MSVC + Windows 11 SDK:
```powershell
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --release --bin larp
```

## License &amp; Credits

Licensed under **GNU GPL v3.0 or later** ([LICENSE](LICENSE)). See [CREDITS.md](CREDITS.md) for upstream and community acknowledgements.
