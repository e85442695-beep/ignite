<p align="center">
  <img src="docs/ignite-banner.jpg" alt="IGNITE — 4 GB Low-VRAM & No-RT Windows D3D12 Compatibility Layer" width="920" />
</p>

<h1 align="center">IGNITE</h1>

<p align="center">
  <strong>4 GB Low-VRAM &amp; No-RT Windows D3D12 Xbox Series Compatibility Layer</strong><br />
  <sub>Hardware-tuned fork of <code>skuza-oss/vodka</code> (0.7.2) &amp; <code>cgz12345/vodka-legacy</code> (0.8.7) for GTX 1650 4 GB, Turing, Pascal, Polaris &amp; RDNA 1 GPUs</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/VRAM_Target-%E2%89%A4_4_GB_GDDR5%2FGDDR6-ff5500?style=flat-square" alt="4 GB VRAM Target" />
  <img src="https://img.shields.io/badge/Ray_Tracing-Not_Required_(No--RT)-ff0066?style=flat-square" alt="No-RT" />
  <img src="https://img.shields.io/badge/Mesh_Shaders-Compute_Emulated_(NoMesh)-ff9900?style=flat-square" alt="Compute Mesh Emulation" />
  <img src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later" />
</p>

> [!IMPORTANT]
> **This repository contains no original game files, game code, game assets, saves, caches, or proprietary SDK binaries.** You must supply your own Xbox Series title dump at runtime. IGNITE is an independent open-source compatibility layer and is not affiliated with or endorsed by any game developer or publisher.

---

## Overview / Огляд проєкту

### 🇬🇧 English
**IGNITE** is an open-source Windows x64 Direct3D 12 Xbox Series translation layer and desktop launcher specifically engineered for **4 GB VRAM graphics cards without hardware Ray Tracing or Tensor Cores** (benchmarked extensively on **NVIDIA GeForce GTX 1650 4 GB GDDR5 + AMD Ryzen 5 5500 + 16 GB RAM**).

Built upon **Vodka 0.7.2** and **Vodka Legacy 0.8.7** (`VSH6` shader cache + compute-based Mesh Shader emulation + no-barycentrics lowering), IGNITE integrates a first-class **`--ignite-4gb` (`IGNITE_4GB=1`)** low-VRAM runtime profile directly in Rust ([`apps/larp/src/ignite_preset.rs`](apps/larp/src/ignite_preset.rs)) paired with a zero-warning sharp graphics preset ([`presets/gtx1650-4gb-sharp/settings.ini`](presets/gtx1650-4gb-sharp/settings.ini)). Together they cut committed GPU memory by **630–950 MB**, eliminate WDDM PCIe paging thrash, remove the ~24 ms/frame external compute-upscaler bottleneck on non-Tensor GPUs, and restore 4× sharper `1 level down` textures within a strict 4 GB frame budget.

### 🇺🇦 Українською
**IGNITE** — це оптимізований форк D3D12-шару сумісності Xbox Series для Windows x64 (на базі **Vodka 0.7.2** та **Vodka Legacy 0.8.7**), створений спеціально для **бюджетних відеокарт на 4 ГБ VRAM без апаратного Ray Tracing та Tensor-ядер** (протестовано й відкалібровано на **NVIDIA GeForce GTX 1650 4 ГБ GDDR5 + AMD Ryzen 5 5500 + 16 ГБ RAM**).

Профіль **`--ignite-4gb` (`IGNITE_4GB=1`)**, вбудований безпосередньо в Rust-рушій ([`apps/larp/src/ignite_preset.rs`](apps/larp/src/ignite_preset.rs)), зменшує споживання відеопам'яті на **630–950 МБ** (утримуючи `card_mb` у межах `3,94–4,00 ГБ`), прибирає фризи обміну пам'яттю через шину PCIe (`moved_mb = 41 МБ` замість `1,18 ГБ`), вимикає важкі зовнішні апскейлери (XeSS / FSR забирали до ~24 мс/кадр на TU117) на користь нативного реконструктора **Series S TAAU** та повертає чіткі текстури (`texture_detail = 1 level down` без мила й зерна).

---

## Hardware-Verified Benchmark (GTX 1650 4 GB + Ryzen 5 5500)

*Test system: NVIDIA GeForce GTX 1650 4 GB GDDR5 (Turing TU117, no DXR, no Tensor Cores), AMD Ryzen 5 5500 (6C/12T), 16 GB DDR4 RAM, Windows 11 x64, 1280×720 borderless output.*

| Configuration | Committed VRAM (`card_mb`) | WDDM Paging (`moved_mb`) | Native Real FPS (FG OFF) | Frame-to-Frame Delta (Median) | Texture Clarity |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Default Legacy 0.8.7 (Unoptimized 4 GB)** | `4,634 – 4,955 MB` *(spills to RAM)* | `485 – 1,187 MB` | `4.0 – 13.5 FPS` *(degrades over time)* | `18.0 – 38.0 ms` *(heavy stutters)* | `2 levels down` *(blurry)* |
| **Legacy 0.8.7 + Intel XeSS 2.0.2** | `4,290 MB` | `190 MB` | `10.8 FPS` *(+24 ms/frame GPU compute)* | `9.4 ms` | Sharp, GPU-bound |
| **IGNITE 4 GB Sharp (`--ignite-4gb`)** | **`3,946 – 4,005 MB`** | **`41 MB` (`no_room = 0`)** | **`14.2 – 22+ FPS`** *(city → open)* | **`1.8 ms`** *(rock-steady pacing)* | **`1 level down` (4× sharper + Native TAAU)** |
| **IGNITE 4 GB + MVFG 2× (`Play-Ignite-4GB-MVFG2x.cmd`)** | **`~4,030 MB`** | **`< 65 MB`** | **`28 – 40+ FPS`** *(effective output)* | **`~2.1 ms`** | **`1 level down` + Native TAAU** |

> **Tip for 4 GB GPUs:** Close background VRAM consumers before launching (NVIDIA GeForce Overlay / ShadowPlay, Discord hardware acceleration, and spare browsers can consume 250–450 MB of local DXGI budget on a 4 GB card).

---

## Key Architecture & 4 GB Low-VRAM Optimizations

1. **32 MiB Placed-Resource Heaps & Zero Evicted-Mip Retention (`--ignite-4gb`)**
   - Shrinks D3D12 placed-resource heap allocation granularity to 32 MiB (`LARP_CARD_HEAP_MB=32`), disables evicted mip hoarding (`LARP_KEPT_MIPS_MB=0`) and idle arena retention (`LARP_ARENA_KEEP=0`), packs copy-queue uploads (`LARP_PACK_COPIES=1`, `LARP_UPLOAD_TAILS=1`), and enforces `--card-budget 1900 --stream-budget 750` without triggering black-screen pool starvation.
2. **WDDM `HIGH` Render-Target Residency Alias Pool (`LARP_RESIDENCY_ALIAS_POOL=1`)**
   - Pins ~423 MiB of active G-Buffer, lighting, and swapchain render targets at `HIGH` WDDM residency priority so Windows never demotes active per-frame targets into system RAM under streaming bursts (`dropped = 0`, `no_room = 0`).
3. **Zero-Overhead Native Series S TAAU Clarity (`upscaler = off`, `texture_detail = 1 level down`)**
   - External AI/compute upscalers (XeSS 2.0 DP4a, FSR 3.1) cost up to **24 ms per frame** on entry-level non-Tensor GPUs like Turing TU117 / Pascal GP106. IGNITE bypasses external compute upscalers in favor of the engine's native **Series S TAAU (`< 1 ms`)** with `sharpen_intensity = default`, `tex_lod_scale_global = 0.75`, `draw_scale = 50%`, and `ssro_sample_count = 2`, while stripping blur-inducing post-FX (`LARP_DEPTH_OF_FIELD=0`, `LARP_VIGNETTE=0`, `LARP_DARK_EDGES=0`, `LARP_HEAT_HAZE=0`).
4. **Compute-Based Mesh Shader Emulation & Non-RT Compatibility (`VSH6`)**
   - Retains full compute-shader lowering for Xbox mesh pipelines (`NoMesh`), Polaris/Pascal no-barycentrics compatibility, and unpromoted ABI guards for the five ambient lighting compute families so older non-RT GPUs render outdoor & indoor global illumination without DXR hardware.
5. **Deterministic Frame Pacing & Startup Drawn-PSO Warmup**
   - Combines `LARP_LAZY_PIPELINES=1`, `LARP_THIN_LARGEST_FIRST=1`, `LARP_RECORD_PRIORITY=1`, `LARP_DSTORAGE_PRIORITY=match`, `LARP_TEXTURE_AT_CACHE=1`, and `LARP_STRIPED_SWEEP=1` with synchronous command submission to achieve a **`1.8 ms`** median frame-to-frame delta.

---

## Quick Start

### Requirements
- **OS:** Windows 10 or Windows 11 x64
- **CPU:** x86-64-v3 processor with AVX2 (e.g., AMD Ryzen 3000/5000+ or Intel Haswell/Skylake+)
- **GPU:** Direct3D 12 GPU with Shader Model 6.6, Enhanced Barriers & Resource Binding Tier 3 (**4 GB+ VRAM**; hardware RT and Mesh Shaders are **not** required)
- **Runtime:** Microsoft Direct3D 12 Agility SDK `1.620.2` (`.\scripts\get-runtimes.ps1 -Components D3D12`)
- **Build Toolchain (when compiling from source):** Rust `1.88+` (`rust-toolchain.toml`), Visual Studio C++ Build Tools, Windows 10/11 SDK (`dxc.exe`)

### 1. Build from Source

```powershell
# Compile the IGNITE runtime binary (produces target\release\ignite.exe and vodka.exe)
cargo build --release --locked -p larp

# Download the pinned Microsoft D3D12 Agility SDK runtime beside the binary
.\scripts\get-runtimes.ps1 -Components D3D12
```

### 2. Install the 4 GB Sharp Preset & Launch

Copy [`presets/gtx1650-4gb-sharp/settings.ini`](presets/gtx1650-4gb-sharp/settings.ini) into your title data profile folder (`<LARP_DATA_DIR>\<TITLE_ID>\settings.ini`), point `IGNITE_GAME_DIR` at your Xbox Series title dump, and launch:

```powershell
$env:IGNITE_GAME_DIR = 'D:\Games\YourXboxDump'

# Optional (recommended once after driver update): pre-compile shader & PSO cache
.\Warmup-Shaders.cmd

# Launch IGNITE 4 GB Sharp Native TAAU mode (lowest latency, < 4.0 GB VRAM)
.\Play-Ignite-4GB.cmd

# Or launch with 2x Motion-Vector Frame Generation (MVFG 2x)
.\Play-Ignite-4GB-MVFG2x.cmd

# Or launch on 8+ GB VRAM GPUs (1080p Series X profile)
.\Play-Ignite-HighEnd.cmd
```

You can also invoke the CLI flag directly from any custom script:

```powershell
.\ignite.exe run --execute --ignite-4gb "D:\Games\YourXboxDump\game_scarlett_master.exe" -- -skipToIIS
```

---

## Repository Layout

| Path | Description |
| :--- | :--- |
| [`apps/larp/`](apps/larp) | CLI & runtime front-end (`ignite` / `vodka` binaries), including [`ignite_preset.rs`](apps/larp/src/ignite_preset.rs) (`--ignite-4gb`) |
| [`crates/larp-gpu/`](crates/larp-gpu) | D3D12 device translation, 32 MiB placed-resource allocator, WDDM residency alias pool, MVFG & compute mesh emulation |
| [`crates/larp-shader/`](crates/larp-shader) | Xbox DXIL / shader translator, `VSH6` cache, wide/no-ray & no-barycentrics lowering |
| [`crates/larp-hle/`](crates/larp-hle) | Xbox Series OS, DirectStorage, XMem, audio, and native raw mouse/keyboard HLE modules |
| [`launcher/`](launcher) | Desktop GUI launcher (TypeScript + Tauri v2 Rust backend) branded for IGNITE |
| [`presets/gtx1650-4gb-sharp/`](presets/gtx1650-4gb-sharp) | Zero-warning 4 GB Low-VRAM & Sharp `settings.ini` configuration |
| [`Play-Ignite-4GB.cmd`](Play-Ignite-4GB.cmd) | One-click 4 GB Low-VRAM Sharp launcher script |

---

## Credits & License

<p align="center">
  <img src="docs/ignite-logo.png" alt="IGNITE Emblem" width="180" />
</p>

Licensed under the **[GNU General Public License v3.0 or later](LICENSE)** (`GPL-3.0-or-later`).

- **IGNITE 4 GB Low-VRAM & No-RT Edition:** Created & hardware-tuned by **Drevox** ([`e85442695-beep`](https://github.com/e85442695-beep)).
- **Upstream Projects & Contributors:**
  - **[VODKA](https://github.com/skuza-oss/vodka)** by **skuza** — high-performance Windows D3D12 Xbox Series compatibility layer & desktop launcher (`0.7.2` base, `eeb86aeed7`).
  - **[Vodka Legacy](https://github.com/cgz12345/vodka-legacy)** by **cgz12345** & contributors (`lucabae`, `rafabots`) — compute-based Mesh Shader emulation (`NoMesh`), no-barycentrics lowering, `VSH6` cache, and legacy-GPU memory-pressure backports (`0.8.7` candidate base, `a6bac01298`).
  - **larp / LarpCity**, **VI-Ultrawide** (`outcome`), **CNF-Mouse-Keyboard**, **NativeKeyboardandMouse** (`Night6767`), **Darner**, and **DarlingLucia / MiniXS** allocator tuning.
