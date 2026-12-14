<div align="center">
  <br />
  <img src="assets/whiskey-logo.png" alt="Whiskey" width="112" height="112" />
  <h1>Whiskey</h1>
  <p><strong>Standalone Windows x64 Compatibility Launcher &amp; Tuned D3D12 Runtime</strong></p>
  <p>Engineered for 6 GB VRAM &amp; &le;12 GB RAM laptops and mid-range PCs — fast, clean, and fully customizable.</p>

  <p>
    <a href="https://github.com/thelucyyferr/whiskey/releases">
      <img src="https://img.shields.io/github/v/release/thelucyyferr/whiskey?style=for-the-badge&color=d98a36&labelColor=191715&label=Release" alt="Release" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-1f1d1a?style=for-the-badge&labelColor=191715" alt="Windows x64" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-d98a36?style=for-the-badge&labelColor=191715" alt="GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="#highlights">Highlights</a> &nbsp;&middot;&nbsp;
    <a href="#quick-start">Quick Start</a> &nbsp;&middot;&nbsp;
    <a href="#launcher-modules">Launcher Modules</a> &nbsp;&middot;&nbsp;
    <a href="#troubleshooting">Troubleshooting</a> &nbsp;&middot;&nbsp;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &nbsp;&middot;&nbsp;
    <a href="#building-from-source">Build</a>
  </p>
</div>

<br />

> **Notice:** This repository and its releases contain **no game files, game code, copyrighted assets, or proprietary SDK DLLs**. You must supply your own compatible title files and archives.

---

## Highlights

**Whiskey** pairs a lightweight native desktop launcher (`Whiskey.exe`, Tauri v2 + Rust) with a hardware-tuned D3D12 compatibility runtime (`bin\larp.exe`, compiled for `x86-64-v3`). Every default is calibrated so tight systems—like **6 GB VRAM** GPUs and **12 GB RAM** laptops—stay smooth without OOM crashes, SSD streaming stalls, or VRAM spillover.

| Capability | What Whiskey Does |
| :--- | :--- |
| **6 GB VRAM Optimization** | Tier-A ray-tracing roughness/distance trims + optional `LARP_UI_HALF=1` (~420 MB VRAM saved) and calibrated `1 level down` texture streaming while preserving visual clarity. |
| **Whiskey &le;12 GB RAM Mode** | `LARP_WHISKEY_LOW_RAM=1` — caps compile workers to `2`, quietly trims NVIDIA `.nvph` DXCache, caps kept mips to `128 MiB`, raises DirectStorage workers (`4`) and staging (`64 MB`), and keeps `0%` shader cache invalidation. |
| **UI Asset Cache** | Allocates a `96–192 MB` decoded zlib working set on 10–14 GB RAM systems so in-game menus and overlays never stall on SSD reads. |
| **System Diagnostics** | Live hardware audit (Driver, Shader Heap, Developer Mode, HAGS, GPU routing, RAM, Pagefile, Overlays, VRAM) with 1-click fixes. |
| **Shader Cache Reuse & Prep** | Point Whiskey to any existing shader cache folder to skip recompiling, or run **Prepare Shaders** (`LARP_PRELOAD=1`) with a live progress modal. |
| **Built-In Add-ons Manager** | Install **VISE** and **MFG Unlocker** from local `.zip`/`.dll` files or update directly from GitHub, with On/Off toggles, Verify, and Remove. |
| **Appearance Customization** | 4 surface themes (*Dark, Midnight, Espresso, Light*), 7 accent palettes, 3 corner styles, UI density, font scaling, and ambient surface depth. |
| **Zero CMD Popups & Auto-Updater** | Launches cleanly without black console windows, minimizes to taskbar by default, and checks GitHub Releases with 1-click self-update. |

---

## Launcher Modules

| Tab | What's Inside |
| :--- | :--- |
| **Play** | Live hardware telemetry (GPU, VRAM, RAM bar, Pagefile, Cache size), quick profile/resolution/FPS controls, and 1-click background RAM trimmer. |
| **System** | Hardware readiness score (`X to fix`), recommended tweaks, NVIDIA Shader Heap (`1024 MiB`), High-Perf GPU routing, and Virtual Memory shortcut. |
| **Settings** | Clean top sub-tab bar: **Graphics**, **Upscaling & Frame Gen**, **Controls**, **Game & Folders**, **Whiskey Tuning**, and **Advanced** — every option includes an interactive `(i)` tooltip. |
| **Add-ons** | Manage **MFG Unlocker** (`bin\mfg\`) and **VISE Script Extender** (`bin\vise\`) with local ZIP/DLL install, online GitHub update, integrity verify, and remove. |
| **Saves** | Inspect detected save slots, open saves in native Windows Explorer, create timestamped backups, or cleanly import saves from another installation. |
| **Console** | Color-coded live `logs\play.log` viewer with **All / Warnings / Errors** filters, **Auto-scroll** toggle, **Open Logs Folder**, and **Save Logs** export. |
| **Appearance** | Live theme, accent color, corner radius, UI density, and text scale customization. |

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

1. Download the latest release from [**Releases**](https://github.com/thelucyyferr/whiskey/releases) and extract it to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`).
2. Place your runtime libraries (`D3D12\`, `dlss\`, `fsr\`, `shader-replace\`, and optionally `streamline\`) inside `bin\` next to `larp.exe`.
3. Run **`Whiskey.exe`**:
   - Open **Settings &rarr; Game &amp; Folders** and select your title directory.
   - *(Optional)* Point **Shader Cache Folder** to an existing compiled cache so you don't have to recompile pipelines.
   - Open **System** and apply any recommended fixes (NVIDIA Shader Heap `1024 MiB`, High-Performance GPU, 16–24 GB SSD Pagefile).
4. Click **Prepare Shaders** (optional pre-warm) or press **Play**.

---

## Troubleshooting

<details>
<summary><strong>Crash <code>0x887A0005</code> (DXGI_ERROR_DEVICE_REMOVED) on NVIDIA GPUs</strong></summary>

Open **System** (or **Settings &rarr; Whiskey Tuning**) and click **NVIDIA Shader Heap 1024 MiB** (requires UAC once). Restart the session after applying.
</details>

<details>
<summary><strong>Crash <code>0x8007000E</code> (Out of Memory) on 12 GB RAM systems</strong></summary>

1. Enable **Whiskey &le;12 GB RAM Mode** in **Whiskey Tuning**.
2. Set a **16–24 GB Windows Pagefile** on an internal NVMe SSD (never on a USB drive).
3. Click **Trim Background RAM** on the **Play** tab before launching.
</details>

<details>
<summary><strong>Slow interior streaming or sluggish in-game menus on 6 GB VRAM</strong></summary>

1. Keep **Texture Detail** at `1 level down` (frees ~600–900 MB VRAM and eliminates streamed-pool refusals).
2. In **Settings &rarr; Whiskey Tuning**, set **UI Asset Cache** to `128 MB` (or `192 MB`).
</details>

<details>
<summary><strong>Using VISE or MFG Unlocker from local ZIP/DLL files</strong></summary>

Open the **Add-ons** tab, click **Install ZIP / DLL**, select your package via Windows Explorer, toggle **Load with game** to **On**, and click **Verify** to confirm all files are in place.
</details>

---

<details>
<summary><strong>Bahasa Indonesia — Ringkasan &amp; Panduan Cepat</strong></summary>

<br />

**Whiskey** adalah launcher Windows x64 standalone (`Whiskey.exe`, Tauri v2 + Rust) beserta runtime D3D12 (`bin\larp.exe`, `x86-64-v3`) yang dioptimalkan khusus untuk laptop &amp; PC berspesifikasi ketat seperti **GPU 6 GB VRAM** dan **RAM 12 GB**, namun tetap kencang di GPU 8 GB ke atas.

- **Mode RAM &le;12 GB &amp; Optimasi 6 GB VRAM:** Membatasi worker compile shader, memangkas DXCache NVIDIA secara senyap, menjaga *kept mips* di `128 MiB`, meningkatkan worker DirectStorage (`4` worker / `64 MB` staging), serta menambahkan *UI Asset Cache* (`128 MB`) agar streaming ruangan dan menu tetap responsif.
- **Tab System &amp; Rekomendasi Otomatis:** Deteksi langsung kondisi GPU, Driver, Shader Heap, Pagefile, Overlay, dan RAM lengkap dengan tombol perbaikan 1-klik.
- **Tab Settings dengan Sub-Tab Atas:** Semua pengaturan (*Graphics, Upscaling &amp; Frame Gen, Controls, Game &amp; Folders, Whiskey Tuning, Advanced*) rapi dengan icon `(i)` penjelasan fitur. Bisa pilih folder **Shader Cache** dari lokasi lain supaya tidak compile ulang dari nol.
- **Tab Add-ons (VISE &amp; MFG Unlocker):** Pasang langsung dari file `.zip`/`.dll` lokal atau update otomatis dari GitHub, lengkap dengan switch On/Off, Verify, dan Remove.
- **Tab Saves, Console &amp; Appearance:** Manajemen save terpisah (Explorer native), console dengan filter *All / Warnings / Errors* + *Save Logs*, serta kustomisasi tema, warna aksen, dan sudut UI.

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
