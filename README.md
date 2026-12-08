<p align="center">
  <img src="assets/icon.png" alt="Physics Origin" width="112" />
</p>

<h1 align="center">Physics Origin</h1>

<p align="center">
  <strong>2D Classical Physics CAE &amp; Simulation Studio · 经典物理全学科交互仿真工作台</strong><br/>
  Zero-loss symplectic RATTLE rigid-body engine · 5 Classical Physics pillars · 48 canonical textbook models · Bilingual (简体中文 / English)
</p>

---

## Download & Install (For End Users / 普通用户直接下载使用)

无需安装 Node.js，也无需打开命令行或浏览器：

1. 如已发布发行版，点击本仓库右侧的 **[Releases](../../releases)** 页面。若尚无发行版，请参考下方步骤自行构建。
2. 选择以下任一 Windows 可执行文件下载并**双击运行**：
   - **[下载安装版 Physics-Origin-1.0.0-Setup.exe](https://github.com/nhlrq9145-dev/physics-origin/releases/latest/download/Physics-Origin-1.0.0-Setup.exe)**（推荐 · 标准安装程序，支持自选安装路径、自动创建桌面快捷方式与开始菜单图标）
   - **[下载免安装版 Physics-Origin-1.0.0-Portable.exe](https://github.com/nhlrq9145-dev/physics-origin/releases/latest/download/Physics-Origin-1.0.0-Portable.exe)**（免安装单文件绿色版，下载后双击直接启动）

---

## Highlights / 核心特性

- **Exact Ideal Lossless Defaults（默认理想无损耗与守恒律验证）**
  - Every unconfigured body, spring, and world defaults to $e = 1.0$, $\mu_s = \mu_k = 0$, $c = 0$, and zero air drag, strictly obeying conservation of energy, linear momentum, and angular momentum.
  - Symplectic **Velocity-Verlet + SHAKE/RATTLE** solver (up to `7200 Hz`) with Boris magnetic rotation, exact unsoftened $1/r^2$ gravitation/Coulomb interactions, exact Sutherland–Hodgman Archimedes buoyancy with metacentric righting torque, and exact exponential Faraday–Ampère induction.
- **5 Pillars of Classical Physics · 48 Built-In Models（经典物理五大支柱 · 48 个标准模型）**
  1. **Geometrical Optics（几何光学）**: Newton prism white-light Cauchy dispersion, spherical biconvex/biconcave lenses & concave mirrors, Snell critical angle & optical fiber total internal reflection (TIR).
  2. **Thermodynamics & Kinetic Theory（热学与分子动力学）**: Adiabatic piston compression, Brownian motion & binary gas equipartition, shifted-force Lennard-Jones 12-6 crystal lattice & impact melting.
  3. **Mechanical Waves & Acoustics（机械波与声学）**: Tensioned string standing eigenmodes, two-medium phonon wave-impedance chain, acoustic Doppler shift & supersonic Mach cone ($M = 1.6$), 2D coherent wave interference.
  4. **Electromagnetism & Plasma（电磁学与等离子体）**: Crossed $\mathbf{E} \perp \mathbf{B}$ velocity selector & mass spectrometer, Lawrence cyclotron with RF AC gap, capacitor-discharge EM railgun, single/double conducting rods on rails, $\mathbf{E} \times \mathbf{B}$ cycloid & $\nabla B$ guiding-center drift, Rutherford Coulomb scattering.
  5. **Classical Mechanics（经典力学与天体物理）**: Horizontal/inclined conveyor belts, block-on-plank slip, Magnus spin lift, Archimedes buoyancy, Newton's cradle, ballistic pendulum, center of percussion ($2L/3$), multi-stage rocket propulsion, vertical loop coaster ($\sqrt{5gR}$), flexible rope vs rigid rod, movable semicircular bowl & wedge, hemisphere detachment ($\cos\theta = 2/3$), Lagrangian double pendulum, slider-crank & meshing gears, Kepler orbits, Jupiter gravity assist, Lagrange $L_4$ Trojan, Figure-8 three-body choreography, Coriolis & Foucault rotating frame.
- **Interactive CAD Authoring & Telemetry（交互式搭建与实时示波器）**
  - 17 modeling, force, optical, EM-field, and kinematic joint tools with live transform gizmos, undo/redo, timeline scrubbing, and a 3-mode live oscilloscope (**Energy / Momentum / Kinematics**).
  - Native Windows desktop application (Electron) with frameless integrated titlebar, native `.phso` / `.json` project Open/Save, High-DPI PNG snapshot export (`F12`), Obsidian Dark / Blueprint Light themes, and live **Chinese ⇄ English** switching (`Ctrl+,`).

---

## Physics Benchmark Results / 物理公式对标结果

项目作者提供了经典物理公式对标数据，涉及力学、浮力、电磁学、天体运动和光学。结果包含每项仿真值、解析值及报告误差；完整记录、统计口径和复现限制见 [物理公式对标结果](docs/physics-benchmark-results.md)。这些数据尚未随原始测试设置和日志提供，暂不能独立复核全部通过结论。

---

## Quick Start / 快速开始

### Prerequisites
- [Node.js](https://nodejs.org/) v18+

### Run in Development / 开发模式运行
```bash
npm install
npm start
```

### Build Standalone Windows Executables / 打包 Windows 安装程序与绿色版
```bash
# Generate single-file Setup.exe + Portable.exe into release/
npm run dist:win
```
The distributable executables will be generated at:
```text
release/Physics-Origin-1.0.0-Setup.exe      # Windows installer (recommended for end users)
release/Physics-Origin-1.0.0-Portable.exe   # Single-file portable executable (no install needed)
```
Pushing a version tag (e.g., `git tag v1.0.0 && git push origin v1.0.0`) automatically builds and publishes both `.exe` files to GitHub Releases via `.github/workflows/release.yml`.

---

## Keyboard Shortcuts / 常用快捷键

| Shortcut | Action |
| --- | --- |
| `Space` | Run / Pause simulation |
| `.` | Single frame step ($\Delta t = 1/60\text{ s}$) |
| `Shift+R` | Rewind to authoring state ($t = 0$) |
| `Ctrl+,` | Open Preferences & Language Settings |
| `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | New / Open / Save `.phso` project |
| `F12` | Export High-DPI PNG viewport snapshot |
| `Ctrl+Z` / `Ctrl+D` / `Del` | Undo / Duplicate / Delete selected object |
| `Home` | Reset camera view |
| `V M B C W A T E O U F J G K S L P` | Switch modeling, load & joint tools |

---

## Project Structure / 项目结构

```text
├── assets/                   # Application icons (icon.ico, icon.png, icon-64.png)
├── src/
│   ├── main/                 # Electron desktop main process & native OS IPC bridge
│   │   ├── main.js
│   │   └── preload.js
│   └── renderer/             # Desktop window UI & simulation engine
│       ├── window.html       # Main desktop window layout & Preferences dialog
│       ├── styles/           # Obsidian Dark & Blueprint Light theme stylesheets
│       └── js/
│           ├── core/         # Symplectic physics, collision, joints, EM fields & optics
│           ├── presets/      # 48 canonical Classical Physics models
│           └── ui/           # Viewport renderer, oscilloscope, i18n/settings & studio app
├── LICENSE
├── README.md
└── package.json
```

---

## Copyright & License / 版权声明

Copyright © 2026 **nhlrq9145-dev**. All rights reserved. Non-commercial use, copying, modification, and distribution are permitted when the copyright notice and license terms are retained. Commercial use or use for profit requires prior written permission. Third-party components remain subject to their own licenses. See [LICENSE](LICENSE).

本项目原创内容的版权由 **nhlrq9145-dev** 独有，保留所有权利。允许在保留版权声明和使用条款的前提下进行非商业使用、复制、修改和分发。未经版权所有者事先书面许可，禁止商业使用或利用本项目盈利。第三方组件遵循其各自的许可证。详见 [LICENSE](LICENSE)。
