# discratcher-holo-solver-plugin

<p align="center">
  <a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | 正體中文
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

面向 **[Discratcher](https://github.com/whoiswei114514/Discratcher)**（[上游專案](https://github.com/POPCORNBOOM/Discratcher)）的獨立 [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md) 外部光學求解引擎外掛，將可攜式 Rust 全像求解器、差異區自適應 Hogel 分區、增強光譜彩色求解、彩色 3D 網格載入、光學物理顧問與無頭預覽算圖器封裝為跨平台獨立外掛，支援 Windows（`x86_64`）、macOS（`aarch64` / `x86_64`）與 Linux（`x86_64`）。

## 在 Discratcher 中安裝

開啟 Discratcher 的 **設定 → 外掛（Settings → Plugins）**，填入 GitHub 倉庫位址安裝：

```text
whoiswei114514/discratcher-holo-solver-plugin
```

（亦可透過 [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) 的 `discratcher_install_plugin` 工具一鍵安裝。）

## 核心功能

- **H1-H2 多影格序列複用（`angle` / `radialStrips` / `hogelGrid` / `sectors`）**：
  - `angle`：於同一圓碟網格中聯合求解傾斜多影格，並可透過異角抑暗強度（`suppression`）壓抑鄰影格串擾。
  - `radialStrips`：同心圓環條帶分區，從空間域徹底隔離各影格繞射單元。
  - `hogelGrid`：沿徑向與切向劃分亞毫米級 H1-H2 全像方塊陣，可自訂 `stripWidthMm`。
  - `sectors`：扇形滿鋪圓碟分區（依各扇區外接框 `cover` 縮放並裁切，支援每影格連續位置/大小/旋轉微調與 `sectorOffsetDeg` 分界線旋轉偏移），提供 `sectorMode`（`singleActive` 單區獨亮 / `standard` 同普通求解）切換，並自帶獨立沙盒化 `viewportEditors` 畫布（`ui/sector-editor.html`），於主程式自動展開為俯視編輯模式（支援單張扇區邊界內微操、聯動全部與鎖定 X 切向僅調 Y 徑向；後續改進畫布只需更新外掛）。
- **差異區自適應 Hogel（`hogelMode`：`uniform` / `adaptive`）**：
  - 於「動畫／序列」面板提供獨立切換開關（當 `multiplex` 為 `hogelGrid` 或 `radialStrips` 時顯示）。
  - `uniform` 會對整張光碟進行均勻空間分區；`adaptive` 則於靜態、近似靜態區域及暗背景自動複用平滑全影格聯合求解（消除靜態區顆粒感與暗場過曝），僅在具備光學可分性的真實差異區域進行動態二態聚類與羽化邊界分區。
- **增強多角度光譜彩色求解器**：支援全彩 3D 模型（`colour: true`）與增強型彩色圖片求解（`colourSolver: "enhanced"` 採用超低頻載波與 `±0.5°` 俯仰穩健保護，並保留 `"original"` 原版演算法切換）。
- **全角度旋轉求解與死區處理**：可開啟 `spin` 進行 360° 無死區旋轉求解；關閉時可透過 `deadZoneFill` 於 `"background"`（柔和暗背景）與 `"spinFill"`（轉角補刻）之間切換。
- **彩色 3D 網格載入器（`DMSH` v2）**：支援為 glTF / GLB / OBJ 模型載入頂點色與烘焙後的 UV 紋理圖集。
- **手機閃光燈預設與外圈定位刻度（`sceneLighting` / `groupLighting`）**：透過宣告式 `uiPanels` 向光照面板注入 `手機閃光燈` / `居中視線` 預設、`eyeOffsetMm` 視線偏移與 `v1.0.8` 簡化版 `fiducial` 外圈光源方向刻度（僅保留單個指向設計光源方位的寬帶中心箭頭）。同時支援 Discratcher `v0.3.15` 浮動面板的緊湊 `animationFrame` / `groupLighting` 可折疊槽位。
- **光學物理顧問、無頭預覽算圖與 ISO 建置**：提供常駐 NDJSON JSON-RPC `worker`（`solveWeights`、`responseTables`、`prepare`、`loadMesh`、`advisor`、`renderPreview`）與可中途取消的 `build-iso` 子程序，並附帶 `預熱光學碼本（Prewarm Optical Codebook）` 自訂動作。

## MCP 自聲明

本外掛遵循 [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md)，於 `discratcher-plugin.json` 中自聲明 `uiPanels` 參數、`servoSafeDither`/`maxDarkDutyCycle` 擴充、`holo_solver_prewarm_codebook` 工具與 `discratcher://plugin/discratcher-holo-solver/capabilities` 資源，供 `discratcher-mcp-plugin` 零合併自動發現。

## 開源授權

採用 `GPL-3.0-or-later` 授權條款（與 Discratcher 主程式一致），詳見 [LICENSE](./LICENSE)。
