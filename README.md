<p align="center">
  <img src="assets/nohitch-banner.svg" alt="NoHitch — Clean-Room Windows D3D12 Runtime and Control Deck" width="100%" />
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0--or--later-22C55E?style=flat-square&labelColor=121417" alt="License: GPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Engine-Rust%202024%20%2B%20D3D12%20SM%206.6-60A5FA?style=flat-square&labelColor=121417" alt="Rust + D3D12 SM 6.6" />
  <img src="https://img.shields.io/badge/Build%20Data-None%20Included%20(Clean--Room)-F59E0B?style=flat-square&labelColor=121417" alt="Clean-room framework with no game-specific build data" />
  <img src="https://img.shields.io/badge/Privacy-No%20telemetry%20upload-14B8A6?style=flat-square&labelColor=121417" alt="No analytics or telemetry upload" />
</p>

---

## What is NoHitch?

**NoHitch** is a clean-room Windows D3D12 runtime and PE/XEX-style Xbox Series executable loader & frame-pacing framework (Rust + D3D12 / DXIL SM 6.6) paired with a desktop **Control Deck** (Tauri v2 + React) and static verification tooling.

> **Clean-Room Public Export Notice:** **All game-specific hooks, shaders, and build data are stripped** (stubbed as empty tables / no-op adapters). This repository contains **no game-specific build data, executable hashes, RVAs, instruction prologues, decompiled/transcribed game code, decompiled/replacement shaders, shader-hash patch tables, bundled binary compression tables, encryption keys, DRM handling, or copyrighted assets.** All title-specific hook installers (`apps/larp/src/{hooks,copyback,pieces,heap_events,mips,subrender}.rs`), hook/build tables (`crates/larp-game/src/{lib,hooks,mips,subrender,settings}.rs` with synthetic placeholder `BLOCK_SIZE`), telemetry/height-range helpers (`crates/larp-hle/src/height_bounds.rs`, `crates/larp-gpu/src/skinstat.rs`), build-specific mouselook/watchdog offsets (`crates/larp-hle/src/mouselook.rs`, `crates/larp-loader/src/hooks.rs`), per-hash shader rules and dispatch tables (`crates/larp-shader/src/emit/by_hash/`, `crates/larp-shader/src/emit/sites/table.rs`, `crates/larp-gpu/src/indirect.rs`, `crates/larp-gpu/src/bvh.rs`, `crates/larp-gpu/src/draw.rs`), and replacement HLSL shaders (`shaders/replace/`) are empty or stubbed out. `crates/larp-formats/src/bcpack.rs` ships no binary table blob (`bcpack-tables.bin` removed). Every build lookup returns `None`, empty, or a no-op for unknown builds.

---

## What the Framework Provides

| Area | Description | Status in Public Export |
| :--- | :--- | :--- |
| **Cross-Vendor Descriptor Heap** | `1M` (NVIDIA) and `2M` (AMD / Intel) heap layouts sharing a unified host window (`nohitch_slots.hlsli` generated at build time from `crates/larp-gpu/src/descriptor/slots.in.rs`). | Framework code and unit tests; AMD/Intel untested on hardware. |
| **Frame Pacing & Presentation** | Fixed microsecond frame pacing grid, rational DXGI refresh rate handling (`60000/1001`), dead-window checks, and occluded-window backoff. | Framework code and unit tests. |
| **PSO Compile Gate** | Caps concurrent pipeline compiles based on free Windows commit memory above a reserve (`LARP_PIPELINE_WORKERS` override). | Framework code and unit tests. |
| **VRAM Placement Guard** | Limits placement copies relative to the reported card memory budget, with extra reserve when frame generation is enabled on smaller budgets. | Framework code and unit tests. |
| **Shader Translation Engine** | Generic DXBC/DXIL/GFX10 IR decoding, structurization, and lowering (`crates/larp-shader`) with empty per-hash override and ray-query site tables. | Compiles and passes unit tests; no retail shader tables included. |
| **Generic Hook & Archive Interfaces** | Typed traits/structs for build tables (`crates/larp-game`), packed shader archives (`shader_pack`, `SHPK`), mouselook hooks, and watchdog hooks. | All tables empty (`&[]`); returns `None` / disabled. |
| **Control Deck & CLI Tooling** | Tauri v2 + React desktop UI (`app/`), plus Node.js utilities (`tools/`) for setup diagnostics, shader hygiene checks, and privacy scanning. | Synthetic fixtures only; no game run included. |

---

## Repository Layout

| Path | Purpose |
| :--- | :--- |
| `crates/*` & `apps/larp` | Core Rust D3D12 / DXIL / HLE runtime framework (`larp.exe`) |
| `crates/larp-game` | Empty build-profile table types (`KNOWN_BUILDS = &[]`, `hooks() -> None`, `mips() -> None`, `SETTINGS = &[]`) and generic `SHPK` archive reader |
| `crates/larp-shader` | Shader IR and emitter framework with empty `emit/by_hash/` and `emit/sites/table.rs` tables |
| `shaders/replace/` | Placeholder directory for user-supplied HLSL SM 6.6 replacements (ships empty except `README.md`) |
| `app/` | Desktop Control Deck (React 19 + TypeScript + Tauri v2) |
| `site/` | Static project page |
| `tools/` & `scripts/` | Static audits (`shader-audit.mjs`, `cross-vendor-audit.mjs`, `privacy-check.mjs`), diagnostics, and verification scripts |
| `docs/` & `COMPATIBILITY.md` | Guides, compatibility tracking, ADRs, glossary, and changelog |

---

## Quick Start (Build & Test)

Requirements: **Windows 10/11 x64**, **Rust** (see `rust-toolchain.toml`), **Node.js 20+**, and **MSVC C++ build tools**.

```powershell
# Run all Rust unit tests across the workspace
cargo test --workspace

# Run shader audit unit tests (synthetic fixtures)
node --test tools/shader-audit.test.mjs

# Install and test the Control Deck frontend
cd app
npm ci
npm run build
cd ..
```

---

## Upstream Credits & License

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors — original base of the compatibility runtime (GPL-3.0-or-later).
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (GPL-2.0-only) — referenced upstream for architectural design.
- Licensed under **GNU GPL-3.0-or-later** — see [LICENSE](LICENSE).
