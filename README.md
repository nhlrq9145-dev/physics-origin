<p align="center">
  <img src="assets/icon.png" width="128" height="128" alt="Physics Origin Icon" />
</p>

<h1 align="center">Physics Origin RS v3.0.0</h1>

<p align="center">
  <strong>纯原生 Rust + WebGPU 高精度跨学科物理仿真引擎与 2D CAD 桌面实验室（经典力学 · 相对论 · 量子力学）</strong><br/>
  <em>Pure Native Rust + WebGPU Real-Time Physics Simulation Engine & Desktop Studio — Classical · Relativity · Quantum Mechanics</em>
</p>

---

## v3.0.0 核心特性 (Highlights)

- **100% 纯原生 Rust + WebGPU (`wgpu` / `egui`) 桌面软件**：
  - 零浏览器、零 Electron、零 Python 运行时依赖，编译为 **~10.7 MB 独立单文件 `Physics-Origin-RS.exe`**，双击即用。
  - 所有波场、弯曲时空度规、引力波应变、宇宙学膨胀与复波函数均通过 **自定义 WGSL GPU 着色器** 逐像素实时渲染。
- **三大物理体系一键切换（经典力学 · 相对论 · 量子力学）**：
  - **经典力学 (`physics-core`)**：自动 **4 阶 Yoshida 辛几何积分器** + 最高 **14,400 Hz** Velocity-Verlet / SHAKE / RATTLE 约束投影 + Boris 磁场回旋积分 + 精确阿基米德静浮力 + 7 波长柯西色散几何光学；支持风洞/粘滞场（精确伯努利解析 ODE）、中心引力/谐振场、恒温热壁、正多边形/三棱镜、滑轮/焊接/齿轮约束、粒子发射器、12 分子气体点阵、吸收板、光电门与实时场强探针。
  - **狭义/广义相对论与宇宙学 (`relativity-core`)**：自适应 **5 阶 Dormand–Prince `DOPRI5`**（`rtol = 1e-13, atol = 1e-14`）求解史瓦西/克尔测地线、能层参考系拖拽、彭罗斯裂变获能、完整 2.5PN 双黑洞引力波旋进、二阶弯曲 FLRW 宇宙学；支持局部相对论电磁场区（16× 边界微步长）、7 束平行光子束阵列与实时度规/红移探针。
  - **量子力学 (`quantum-core`)**：纯 Rust `f64` 2D FFT **二阶 Strang 分裂算符含时泡利-薛定谔 / 格罗斯-皮塔耶夫斯基（BEC）方程求解器**，预计算复相位传播子实现 **`128² ≈ 305 FPS` / `256² ≈ 69 FPS`** 实时演化：
    - 高斯波包（按 `I` 拖拽波矢 $\vec{k}$）、二维厄米-高斯本征态、双缝/多缝衍射挡板、量子隧穿势垒、二维谐振子势阱、对称双势阱（隧穿能级劈裂）、库仑原子核势、圆形量子点、匀强斜坡势、二维周期晶格；
    - **匀强磁场规范势 $B_z$**（量子回旋 & 最低朗道能级 $E_0=\frac{1}{2}\hbar\omega_c$）、**阿哈罗诺夫-玻姆（Aharonov-Bohm）磁通螺线管**（严格幺正 Peierls 规范相位，管外 $B\equiv 0$）、**双分量泡利自旋-1/2**（精确 $SU(2)$ 拉莫尔进动 & **施特恩-格拉赫梯度磁体分束**）、**BEC 非线性 $g|\psi|^2$** 与 **含时 AC 驱动**；
    - **格拉姆-施密特正交虚时多本征态求解器**（一键求 `|0>`~`|5>` 与精确能谱）、**波恩规则投影测量坍缩**、**5 种实时 WGSL 渲染视图**（复相位色轮 / 概率密度 $|\psi|^2$ / 实部波面 $\operatorname{Re}\psi$ / 实时动量空间 $|\tilde{\psi}(k_x,k_y)|^2$ / 自旋极化 $S_z$）、**规范不变概率流矢量场 $\vec{J}(x,y)$**、**1D 截面示波器（$|\psi(x,0)|^2 + V(x,0) + E$）** 与 **时间轴关键帧回放**。
- **空白自由沙盒 + 本地自建模型库 + 12 套持久化视觉主题**：
  - 移除全部内置固定预设，启动即进入纯净空白画布；按 `Ctrl+S` 即可将自建的经典/相对论/量子实验存入本地 **我的自建模型库**（`%APPDATA%\Physics Origin RS\models\`），支持分类筛选、重命名、一键切换与 `.phso` 文件导入/导出。
  - 内置 **12 套主题**（默认深色 `A 极简纯黑` / 默认浅色 `F 瑞士纯白` + 4 套精选配色 `G/I/K/M` + 6 套总改级主题 `T1 CRT 示波器 / T2 复古 95 / T3 漫画赛璐璐 / T4 NERV 战术 / T5 辉光管黄铜 / T6 液态玻璃`），主题、中英语言与网格吸附偏好自动持久化保存（`settings.json`）。
  - 完整工作流快捷键：`Ctrl+Z / Ctrl+Y` 撤销重做、`Ctrl+D` 复制、`G` 网格吸附（`Shift` 临时跳过）、`Delete / Backspace` 删除、画布右键菜单删除、右侧场景元件清单一键管理。

---

## 实机 WebGPU 渲染预览 (Live GPU Captures)

<p align="center">
  <img src="docs/quantum-tunneling-1d.png" width="88%" alt="Quantum Tunneling with Probability Current J(x,y) and 1D Cross-Section Oscilloscope" />
</p>
<p align="center"><em>量子隧穿（E &lt; V₀）：实时 WebGPU 复相位色轮 + 规范不变概率流矢量场 J(x,y) + 1D 截面示波器（V(x,0)、总能 E 与透射峰）+ 时间轴回放</em></p>

<p align="center">
  <img src="docs/quantum-double-slit-light.png" width="88%" alt="Young's Double-Slit Interference in Swiss White Light Theme" />
</p>
<p align="center"><em>杨氏双缝量子干涉（瑞士纯白浅色主题）：实时衍射波前 + 远场干涉探测屏累积条纹曲线 + 概率流矢量场</em></p>

---

## 快速开始 (Quick Start)

### 方式一：直接下载 Windows 独立可执行文件（推荐）
前往 **[Releases](https://github.com/nhlrq9145-dev/physics-origin/releases/latest)** 页面下载 **`Physics-Origin-RS.exe`**（约 10.7 MB，零依赖），双击即可启动。

### 方式二：从源码编译与验证（Rust 1.80+）
```bash
git clone https://github.com/nhlrq9145-dev/physics-origin.git
cd physics-origin/physics-origin-rs

# 运行全工作区解析物理公式验证与基准测试（经典 + 相对论 + 量子 + 持久化存储）
cargo test --release --workspace

# 编译独立 Release 可执行文件
cargo build --release --workspace
# 输出位于 physics-origin-rs/target/release/Physics-Origin-RS.exe
```

---

## 核心解析公式验证摘要（`cargo test --release --workspace` 14/14 全部通过）

完整的多版本对标记录见 [docs/physics-benchmark-results.md](docs/physics-benchmark-results.md)。

| 物理体系 | 关键解析公式 / 定律基准 | 实测精度 / 性能 |
| :--- | :--- | :--- |
| **经典力学** (`physics-core`) | 48 项经典力学/电磁/光学/热学模型 + 伯努利风洞解析 ODE + 恒温热壁 + 中心 $1/r^2$ 开普勒轨道 | 伯努利速度误差 $7.11\times 10^{-15}$，机械能守恒 $10^{-12}\text{–}10^{-15}$ |
| **相对论** (`relativity-core`) | 23 项 SR/GR/2.5PN GW/FLRW 模型 + 局部电磁场 16× 边界微步 + 度规红移探针 | `DOPRI5` 质量壳 $10^{-14}$，克尔/史瓦西与局部 EM 误差 $10^{-6}\text{–}10^{-14}$ |
| **量子力学** (`quantum-core`) | 幺正性 $\|\psi\|^2\equiv 1$、自由高斯波包色散、谐振子相干态、虚时基态/激发态 $E_0\dots E_3$、埃伦费斯特定理、量子隧穿传输矩阵、杨氏双缝、磁场回旋 & 最低朗道能级、阿哈罗诺夫-玻姆半磁通反转、泡利自旋 $SU(2)$ 拉莫尔进动 & 施特恩-格拉赫分束、BEC 能量守恒 & AC 驱动 | 幺正误差 $5.9\times 10^{-14}$；拉莫尔 $6.3\times 10^{-15}$；回旋 $1.5\times 10^{-6}$；朗道 $E_0$ $3.2\times 10^{-7}$；AB 中心抑制 53×；`128² ≈ 305 FPS` / `256² ≈ 69 FPS` |

---

## 仓库目录结构 (Project Structure)

```text
physics-origin/
├── assets/                                # 应用图标 (icon.png / icon.ico / icon-64.png)
├── docs/                                  # 渲染预览截图与解析公式基准报告
├── examples/                              # 示例 .phso 工程文件
├── physics-origin-rs/                     # ★ v3.0.0 主工程（纯原生 Rust + WebGPU 工作区）
│   ├── Cargo.toml
│   └── crates/
│       ├── physics-core/                  # 经典力学/电磁/光学/热学/波动 f64 求解引擎与审计测试
│       ├── relativity-core/               # 狭义/广义相对论与 FLRW 宇宙学 DOPRI5 引擎与审计测试
│       ├── quantum-core/                  # 2D FFT 泡利-薛定谔/GPE 量子引擎与 13 项解析审计测试
│       └── physics-app/                   # 原生 WebGPU 桌面工作台（WGSL 着色器 / 12 主题 / 模型库）
├── physics_origin/ & tests/               # 历史 v2.2.0 Python/Qt 6 版本归档参考
└── .github/workflows/release.yml          # GitHub Actions Rust 自动化测试、编译与发布工作流
```

---

## Copyright & License / 版权声明

Copyright © 2026 **nhlrq9145-dev**. All rights reserved. Non-commercial use, copying, modification, and distribution are permitted when the copyright notice and license terms are retained. Commercial use or use for profit requires prior written permission. Third-party components remain subject to their own licenses. See [LICENSE](LICENSE).

本项目原创内容的版权由 **nhlrq9145-dev** 独有，保留所有权利。允许在保留版权声明和使用条款的前提下进行非商业使用、复制、修改和分发。未经版权所有者事先书面许可，禁止商业使用或利用本项目盈利。第三方组件遵循其各自的许可证。详见 [LICENSE](LICENSE)。
