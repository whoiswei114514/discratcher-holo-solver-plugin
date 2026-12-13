# discratcher-holo-solver-plugin

Official-style external Schema v1 plugin for **Discratcher** providing the portable Rust hologram solver and optical toolkit as a standalone cross-platform plugin.

## Install in Discratcher

Open **Settings → Plugins** in Discratcher and install from GitHub:

```
whoiswei114514/discratcher-holo-solver-plugin
```

(Or install via the `discratcher-mcp-plugin` tool `discratcher_install_plugin`.)

## Features

- **H1-H2 Sequence Multiplexing**: Concentric radial strips (`radialStrips`), rectangular Hogel grids (`hogelGrid`), angular sectors (`sectors`), and angle-switch cross-talk suppression.
- **Enhanced Multi-Angle Spectral Colour Solver**: Full-colour 3D models (`colour: true`) and enhanced colour picture solving (`colourSolver: "enhanced"`).
- **Spin Animation & Dead-Zone Harmonic Fill**: Full-spin animation support and dead-zone carrier fill (`deadZoneFill: "spinFill"`).
- **Colored 3D Mesh Loader**: Vertex-color + baked UV texture atlas display meshes (`DMSH` v2) for glTF/GLB/OBJ/textured models.
- **Co-Located Phone Flash & Rim Fiducial**: Declarative `uiPanels` adding the Phone Flash preset, `eyeOffsetMm`, and `fiducial` alignment marker directly in the Holo Designer.
- **Optical Advisor & Headless Preview Renderer**: Powers `/advisor` and `/render-preview` for MCP and CLI automation.

## License

GPL-3.0-or-later (same as Discratcher).
