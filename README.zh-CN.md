# discratcher-holo-solver-plugin

<p align="center">
  <a href="README.md">English</a> | 简体中文 | <a href="README.zh-TW.md">正體中文</a>
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

面向 **[Discratcher](https://github.com/whoiswei114514/Discratcher)**（[上游仓库](https://github.com/POPCORNBOOM/Discratcher)）的独立 [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md) 外部光学求解引擎插件，将可移植 Rust 全息求解器、自适应 Hogel 分区、增强光谱彩色求解、彩色 3D 网格加载、光学顾问与无头预览渲染器以跨平台插件形式独立封装，支持 Windows（`x86_64`）、macOS（`aarch64` / `x86_64`）与 Linux（`x86_64`）。

## 在 Discratcher 中安装

打开 Discratcher 的 **设置 → 插件（Settings → Plugins）**，输入 GitHub 仓库安装：

```text
whoiswei114514/discratcher-holo-solver-plugin
```

（也可通过 [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) 的 `discratcher_install_plugin` 工具一键安装。）

## 核心特性

- **H1-H2 多帧序列复用（`angle` / `radialStrips` / `hogelGrid` / `sectors`）**：
  - `angle`：在同一圆盘网格中联合求解倾斜多帧，支持异角抑暗强度（`suppression`）抑制邻帧串扰。
  - `radialStrips`：同心圆环条带分区，从空间域隔离各帧衍射像素。
  - `hogelGrid`：沿径向与切向划分亚毫米级 H1-H2 全息方块阵，支持自定义 `stripWidthMm`。
  - `sectors`：扇形满铺圆盘分区（按各扇区外接框 `cover` 缩放并裁切，支持每帧连续位置/大小/旋转微调与 `sectorOffsetDeg` 分界线旋转偏移），提供 `sectorMode`（`singleActive` 单区独亮 / `standard` 同普通求解）切换，并自带独立沙盒化 `viewportEditors` 画布（`ui/sector-editor.html`），在主程序中自动展开为俯视编辑模式（支持单张扇区边界内微操、联动全部与锁定 X 切向仅调 Y 径向；后续改进画布只需更新插件）。
- **差异区自适应 Hogel（`hogelMode`：`uniform` / `adaptive`）**：
  - 在「动画／序列」面板中提供独立切换开关（当 `multiplex` 为 `hogelGrid` 或 `radialStrips` 时显示）。
  - `uniform` 对全盘均匀执行空间分区；`adaptive` 在静态、近似静态区域及暗背景上复用平滑全帧联合求解（彻底消除静态区颗粒感与暗场过曝），仅在具备光学可分性的真实差异区域进行动态二态聚类与羽化边界分区。
- **增强多角度光谱彩色求解器**：支持全彩 3D 模型（`colour: true`）与增强型彩色图片求解（`colourSolver: "enhanced"` 引入超低频载波与 `±0.5°` 俯仰稳健保护，同时保留 `"original"` 原版算法切换）。
- **全角度旋转求解与死区处理**：支持开启 `spin` 进行 360° 无死区旋转求解；关闭时可通过 `deadZoneFill` 在 `"background"`（柔和暗背景）与 `"spinFill"`（转角补刻）之间切换。
- **彩色 3D 网格加载器（`DMSH` v2）**：支持为 glTF / GLB / OBJ 模型加载顶点色与烘焙后的 UV 纹理图集。
- **手机闪光灯预设与外圈定位刻度（`sceneLighting` / `groupLighting`）**：通过声明式 `uiPanels` 向光照面板注入 `手机闪光灯` / `居中视线` 预设、`eyeOffsetMm` 视线偏移及 `v1.0.8` 简化版 `fiducial` 外圈光源方向刻度（仅保留单个指向设计光源方位的宽带中心箭头）。同时支持 Discratcher `v0.3.15` 浮动面板的紧凑 `animationFrame` / `groupLighting` 可折叠槽位。
- **光学物理顾问、无头预览渲染与 ISO 构建**：提供常驻 NDJSON JSON-RPC `worker`（`solveWeights`、`responseTables`、`prepare`、`loadMesh`、`advisor`、`renderPreview`）与可取消的 `build-iso` 子进程，以及 `预热光学码本（Prewarm Optical Codebook）` 自定义动作。

## MCP 自声明

本插件遵循 [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md)，在 `discratcher-plugin.json` 中自声明 `uiPanels` 参数、`servoSafeDither`/`maxDarkDutyCycle` 扩展、`holo_solver_prewarm_codebook` 工具与 `discratcher://plugin/discratcher-holo-solver/capabilities` 资源，供 `discratcher-mcp-plugin` 零合并自动发现。

## 开源许可

采用 `GPL-3.0-or-later` 许可（与 Discratcher 主程序一致），详见 [LICENSE](./LICENSE)。
