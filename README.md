<div align="center">
  <br />
  <img src="assets/whiskey-logo.png" alt="Whiskey" width="100" height="100" />
  <h1>Whiskey</h1>
  <p>Windows x64 launcher and tuned D3D12 runtime. Made to keep 6 GB VRAM / 12 GB RAM laptops playable without holding back desktop rigs.</p>

  <p>
    <a href="https://github.com/thelucyyferr/whiskey/releases/latest">
      <img src="https://img.shields.io/github/v/release/thelucyyferr/whiskey?style=for-the-badge&color=e2933b&labelColor=181411&label=Release" alt="Latest Release" />
    </a>
    <a href="https://github.com/thelucyyferr/whiskey/releases">
      <img src="https://img.shields.io/github/downloads/thelucyyferr/whiskey/total?style=for-the-badge&color=2b231c&labelColor=181411&label=Downloads" alt="Total Downloads" />
    </a>
    <a href="https://ko-fi.com/imlucyfer">
      <img src="https://img.shields.io/badge/Ko--fi-Support-29abe0?style=for-the-badge&logo=ko-fi&logoColor=ffffff&labelColor=181411" alt="Support on Ko-fi" />
    </a>
    <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-241d17?style=for-the-badge&labelColor=181411" alt="Windows x64" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/GPL--3.0-e2933b?style=for-the-badge&labelColor=181411" alt="GPL-3.0" />
    </a>
  </p>

  <p>
    <a href="#whats-new-in-v079">What's New</a> &middot;
    <a href="#downloads">Downloads</a> &middot;
    <a href="#screenshots">Screenshots</a> &middot;
    <a href="#setup">Setup</a> &middot;
    <a href="#troubleshooting">Fixes</a> &middot;
    <a href="#bahasa-indonesia">Bahasa Indonesia</a> &middot;
    <a href="#building-from-source">Build</a>
  </p>

  <br />
  <img src="assets/screenshots/play-dashboard.png" alt="Whiskey Launcher Dashboard" width="90%" />
</div>

> **Bring your own files.** No copyrighted assets, game binaries, or proprietary upscaler SDKs (`dlss/`, `fsr/`, `streamline/`) ship in this repo or its releases.

---

## What's New in v0.7.9

No shader cache rebuild needed. Keep your existing cache warm.

### Engine &amp; Streaming
- **Full native pool for Categories 1–9 (`pager.rs`):** Buildings, vehicles, `.ybn` collision, and map chunks now stay at 100% of their native pool budget under the 6 GB guard instead of being trimmed to 90%. Only distant Category 0 textures scale down when VRAM gets tight. Held at `0` pager refusals across a 2.5-hour test run.
- **8 GB default DirectStorage NVMe cache (`dstorage`):** Raised the `Auto` cache size from `2 GB` to `8 GB` and added `8 GB` and `12 GB` options in **Whiskey Tuning**, stopping SSD thrashing during fast driving.
- **Less PSO recompile stutter (`pipeline/make.rs`):** Bumped LRU eviction high-water from `2,048` to `3,584` and cold frame threshold from `3,600` to `7,200`. Cut mid-session PSO rehydration from `6,330` down to `171` over 2.5 hours and cleared out multi-second recompile stalls.
- **Calmer mip compaction (`mips.rs`):** Replaced the old over-budget multiplier with a `5x` cooldown (`600` submissions) so mip compaction stops fighting the mutex during VRAM spikes (`no_room` drops cut by 82%).

### Launcher UI
- **Slide-Over Show Changed sheet:** Replaced the old flat drawer with a right-edge floating sheet. Includes category filter chips, click-to-jump to the exact subtab, per-item Undo, and Reset All. Also fixed the bugs where it stayed open across tabs, pushed page layout, or disagreed with Rust defaults.
- **Redrawn icons:** Replaced the sidebar navigation and Play split-menu icons with clean duotone SVGs.
- **Ko-fi link:** Added a **Support on Ko-fi** button under Check Update in the sidebar footer.

---

## Downloads

Each release ships two root-level ZIPs with `Whiskey.exe`, `larp.exe` (`x86-64-v3`, Full LTO), `D3D12\D3D12Core.dll` (Agility SDK 1.620.2), `SDL3.dll`, `shader-replace\`, `xess\` (Intel XeSS SDK 3.0.2), and VC++ runtimes bundled.

| Edition | Package | Target GPUs |
| :--- | :--- | :--- |
| **NVIDIA** | `Whiskey-v0.7.9-NVIDIA-windows.zip` | RTX 20 / 30 / 40 / 50 (DLSS SR, Intel XeSS SR/FG, Native NGX &amp; Streamline FG 2x–6x, Reflex 2 Frame Warp, opt-in DLSS 5) |
| **AMD** | `Whiskey-v0.7.9-AMD-windows.zip` | Radeon RX 6000 / 7000 / 9000 (FSR 3/4, Intel XeSS SR/FG 2x–4x, MVFG up to 6x, AMD RT tuning) |

**Updating from v0.7.0+:** Click **Check Update** in the bottom-left sidebar. The built-in updater downloads the right edition for your GPU or lets you roll back to an older GitHub release from **Version Vault** without touching saves, config, shader cache, or SDK folders.

**Fresh installs stay clean:** Whiskey Tuning toggles, Frame Generation, Reflex 2 Frame Warp, and DLSS 5 all default to **OFF / Stock / Auto**. Turn on what you want, or hit **Auto-Apply Recommended** to match your hardware.

---

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/upscaling-dlss5.png" alt="Upscaling & Frame Generation" />
      <br /><sub><b>Upscaling &amp; FG</b> — DLSS, XeSS, FG backends, Reflex 2 &amp; opt-in DLSS 5</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/whiskey-tuning.png" alt="Whiskey Tuning" />
      <br /><sub><b>Whiskey Tuning</b> — 6 GB VRAM Guard, DirectStorage cache, VRS &amp; Show Changed</sub>
    </td>
  </tr>
</table>

<div align="center">
  <img src="assets/screenshots/f9-overlay.png" alt="F9 & F10 In-Game Overlay" width="70%" />
  <br /><sub><b>F9 &amp; F10 Overlay</b> — Compact/Full telemetry, frame trace bars &amp; centered F10 settings</sub>
</div>

---

## What's Inside

- **Launcher (`Whiskey.exe`):** Reads your GPU, VRAM, RAM, and SSD pagefile at startup. The **System** tab flags driver issues, NVIDIA 1024 MiB shader heap, GPU routing, DRS VSync conflicts, HAGS, and lets you set a `16 / 24 / 32 GB` SSD pagefile. Includes GitHub add-on management (**MFG Unlocker**, **VISE**), 13 built-in locales, an isolated Indonesian subtitle installer, live **Console** telemetry, and full EN/ID UI.
- **Runtime (`larp.exe`):** 6 GB VRAM Anti-Spill Guard (384 MiB WDDM headroom cushion on `< 7 GB` GPUs with FG), 16 ms shader wait cap with P-core worker boost, Depth-2 FG pacing across Native NGX / Streamline / FSR, Reflex 2 Frame Warp, SF90 Modena F9/F10 HUD with 11 synced themes, and visual/stability fixes (pixel-shader `quad_mask` anti-flicker, water reflection temporal-resolve fix, live Crowd/Traffic/LOD controls).

---

## Requirements

| | Minimum | Recommended |
| :--- | :--- | :--- |
| **OS** | Windows 10 x64 (WebView2) | Windows 11 24H2+ x64 |
| **CPU** | x86-64-v3 (AVX2), 6+ cores | 8+ cores / 16 threads |
| **GPU** | DX12 SM 6.6, Mesh Shaders, DXR 1.1 (6 GB VRAM) | 8–12 GB+ VRAM (RTX 40 / RX 7000+) |
| **RAM** | 12 GB + 16–24 GB SSD Pagefile | 32 GB |
| **Storage** | Internal NVMe SSD | Internal NVMe SSD |

---

## Setup

1. Grab the ZIP for your GPU from [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest) and verify `SHA256SUMS.txt` if needed.
2. Extract to an internal SSD folder (e.g. `D:\WHISKEY LAUNCHER`).
3. Place your own upscaler SDK folders (`dlss\`, `fsr\`, optional `streamline\`) next to `larp.exe`.
4. Open **`Whiskey.exe`**:
   - Point **Settings &rarr; Game &amp; Folders** to your game directory (or hit Auto Scan).
   - Clear any yellow warnings in **System** (NVIDIA Shader Heap 1024 MiB, High-Perf GPU, SSD Pagefile).
   - Run **Prepare Shaders** once on a fresh install, then hit **Play**.

---

## Troubleshooting

<details>
<summary><strong>Crash <code>0x887A0005</code> (DXGI_ERROR_DEVICE_REMOVED) on NVIDIA</strong></summary>

Open **System** and click **NVIDIA Shader Heap 1024 MiB** (accept UAC once), then relaunch.
</details>

<details>
<summary><strong>Crash <code>0x8007000E</code> (Out of Memory) on 12 GB RAM</strong></summary>

1. Turn on **Whiskey &le;12 GB RAM Mode** in **Whiskey Tuning**.
2. Set a `16–24 GB` Windows Pagefile on an internal SSD in **System**.
3. Close heavy browser tabs or click **Trim Background RAM** on the **Play** tab before launching.
</details>

<details>
<summary><strong>VRAM spilling into Shared RAM on 6 GB cards</strong></summary>

1. Set **Texture Detail** to `1 level down` (avoid `full` on 6 GB cards).
2. Enable **6 GB VRAM Optimization**, **UI Half-Res Targets**, and **6 GB VRAM Anti-Spill Guard** in **Whiskey Tuning**.
</details>

<details>
<summary><strong>Streamline logging <code>DRS VSync mode (Force ON)</code></strong></summary>

In **NVIDIA Control Panel &rarr; Manage 3D Settings**, set **Vertical sync** to **Use the 3D application setting** for both Global Settings and `larp.exe`, then Apply.
</details>

---

<details>
<summary><strong>Bahasa Indonesia</strong></summary>

<br />

**Whiskey** adalah launcher Windows x64 (`Whiskey.exe`) dan runtime D3D12 (`larp.exe`, `x86-64-v3`) yang disetel supaya laptop **6 GB VRAM / 12 GB RAM** tetap lancar tanpa membatasi PC spek tinggi.

**Yang baru di v0.7.9 (tidak perlu rebuild shader cache):**
- **Category 1–9 100% Native (`pager.rs`):** Bangunan, mobil, collision `.ybn`, dan map tidak lagi dipangkas ke 90% saat 6 GB Guard aktif. Cuma tekstur jauh Category 0 yang diturunkan saat VRAM mepet. Hasil tes 2,5 jam: `0` pager refusal.
- **DirectStorage Cache default 8 GB:** Opsi `Auto` naik dari `2 GB` ke `8 GB` + tambahan pilihan `8 GB` &amp; `12 GB` di **Whiskey Tuning** biar SSD tidak bolak-balik baca ulang saat ngebut.
- **Anti-Freeze PSO (`pipeline/make.rs`):** High-water LRU naik `2,048` &rarr; `3,584` dan cold threshold `3,600` &rarr; `7,200` frame. Rehydration turun drastis dari `6,330` ke `171` dalam sesi 2,5 jam.
- **Cooldown Compaction 5x (`mips.rs`):** Mengganti eskalasi over-budget dengan cooldown `600` submission biar nggak rebutan mutex saat VRAM penuh (`no_room` turun 82%).
- **Show Changed Slide-Over Sheet, ikon baru &amp; tombol Ko-fi:** Panel Show Changed sekarang jadi slide-over dari kanan dengan filter kategori, klik langsung lompat ke subtab, Undo per setting, dan bug-bug drawer lama sudah beres. Ikon sidebar &amp; menu Play dirombak, plus tombol **Support on Ko-fi** di bawah Check Update.

**Cara pasang:**
1. Unduh ZIP sesuai GPU di [**Releases**](https://github.com/thelucyyferr/whiskey/releases/latest), ekstrak ke SSD internal (misal `D:\WHISKEY LAUNCHER`).
2. Taruh folder SDK upscaler (`dlss\`, `fsr\`, opsional `streamline\`) di sebelah `larp.exe`.
3. Buka `Whiskey.exe`, pilih folder game di **Settings &rarr; Game &amp; Folders**, bereskan warning di tab **System**, lalu klik **Play**.
4. Sudah pakai `v0.7.0+`? Klik **Check Update** di kiri bawah untuk update otomatis atau rollback lewat **Version Vault**.

</details>

---

## Building From Source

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

## License &amp; Support

Licensed under **GNU GPL v3.0 or later** ([LICENSE](LICENSE)). See [CREDITS.md](CREDITS.md) for upstream projects and contributors.

If Whiskey helped your setup, you can buy me a coffee on [Ko-fi](https://ko-fi.com/imlucyfer).
