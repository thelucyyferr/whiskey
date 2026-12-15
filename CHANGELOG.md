# Whiskey Changelog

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
