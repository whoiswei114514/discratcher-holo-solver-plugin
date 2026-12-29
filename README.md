# discratcher-holo-solver-plugin

<p align="center">
  English | <a href="README.zh-CN.md">简体中文</a> | <a href="README.zh-TW.md">正體中文</a>
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

Standalone [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.md) external optical engine plugin for **[Discratcher](https://github.com/whoiswei114514/Discratcher)** ([Upstream](https://github.com/POPCORNBOOM/Discratcher)), providing the portable Rust hologram solver, Adaptive Hogel partitioning, enhanced spectral colour solver, colored 3D mesh loader, optical advisor, and headless preview renderer across Windows (`x86_64`), macOS (`aarch64` / `x86_64`), and Linux (`x86_64`).

## Install in Discratcher

Open **Settings → Plugins** in Discratcher and install from GitHub:

```text
whoiswei114514/discratcher-holo-solver-plugin
```

(Or install via the [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) tool `discratcher_install_plugin`.)

## Features

- **H1-H2 Sequence Multiplexing (`angle` / `radialStrips` / `hogelGrid` / `sectors`)**:
  - `angle`: Joint tilt-angle solving on one shared grid with configurable off-angle suppression (`suppression`).
  - `radialStrips`: Concentric radial strips isolating diffraction cells per frame.
  - `hogelGrid`: Sub-millimetre radial/tangential H1-H2 hogel partitions with configurable `stripWidthMm`.
  - `sectors`: Edge-to-edge pie-sector wedge filling (`cover` scaling with per-frame continuous position/scale/rotation and `sectorOffsetDeg` divider offset) for 360° spin playback, with selectable `sectorMode` (`singleActive` vs `standard` picture solving) and a plugin-owned sandboxed `viewportEditors` canvas (`ui/sector-editor.html`) for automatic top-down unfolded editing, per-sector drag clamping, link-all adjustment, and X-axis (tangent) lock (`Y` radial only).
- **Adaptive Hogel (`hogelMode`: `uniform` / `adaptive`)**:
  - Independent toggle in the **Animation** inspector slot (`visibleWhen` `multiplex` is `hogelGrid` or `radialStrips`).
  - `uniform` applies full-disc spatial partitioning everywhere; `adaptive` keeps static and near-static areas (plus dark backgrounds) on smooth full-frame joint solving, enabling dynamic 2-state clustering, optical separability gating, and feathered spatial Hogel partitioning only where real frame differences exist.
- **Enhanced Multi-Angle Spectral Colour Solver**: Full-colour 3D models (`colour: true`) and enhanced colour picture solving (`colourSolver: "enhanced"` with ultra-low-frequency carriers and `±0.5°` pitch robustness, or `"original"`).
- **Full-Angle Spin Solve & Dead-Zone Handling**: Toggle `spin` for dead-zone-free 360° tilt playback, or choose `deadZoneFill` (`"background"` soft dark background vs `"spinFill"` spin-angle fill) for fixed orientation.
- **Colored 3D Mesh Loader (`DMSH` v2)**: Loads vertex colours and baked UV texture atlases for glTF / GLB / OBJ models.
- **Phone Flash & Rim Alignment Fiducial (`sceneLighting` / `groupLighting`)**: Declarative `uiPanels` adding `Phone Flash` / `Center Eye` quick presets, `eyeOffsetMm`, and the `v1.0.8` rim alignment `fiducial` (single outward broadband center arrowhead at the design lamp azimuth). Also exposes compact `animationFrame` and `groupLighting` collapsible slots for Discratcher `v0.3.15`'s floating inspector.
- **Optical Advisor, Headless Preview Renderer & ISO Builder**: Persistent NDJSON JSON-RPC `worker` (`solveWeights`, `responseTables`, `prepare`, `loadMesh`, `advisor`, `renderPreview`) plus cancellable `build-iso` subprocess and the `Prewarm Optical Codebook` action.

## MCP Self-Declaration

This plugin self-declares its `uiPanels` parameters, `servoSafeDither`/`maxDarkDutyCycle` extensions, `holo_solver_prewarm_codebook` tool, and `discratcher://plugin/discratcher-holo-solver/capabilities` resource inside `discratcher-plugin.json` per [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.md#d-mcp-declarative-mcp-support--zero-merge-extension-contract).

## License

`GPL-3.0-or-later` (same as Discratcher) — see [LICENSE](./LICENSE).
