<p align="center">
  <img src="assets/icon.png" width="128" height="128" alt="Physics Origin Icon" />
</p>

<h1 align="center">Physics Origin</h1>

<p align="center">
  <strong>纯原生跨学科经典物理 & 大尺度相对论仿真引擎与 2D CAD 桌面实验室（零浏览器 / 零 Electron / 零 HTML）</strong><br/>
  <em>Pure Native Classical & Relativistic Physics Simulation Engine & 2D CAD Desktop Studio — Python + Qt 6 (PySide6) + NumPy</em>
</p>

---

## 核心架构特性 (Pure Native Architecture)

- **100% 纯原生桌面软件**：完全基于 **Python 3.13 + Qt 6 (`PySide6`) + NumPy** 编写，底层采用原生 `QPainter` 渲染管线与操作系统窗口框架（支持 Windows 10/11 原生暗色标题栏），**彻底移除 Electron、Chromium、HTML 与 JavaScript**，打包为独立绿色单文件 `Physics Origin.exe`，双击即运行。
- **严守守恒律的理想无损默认态**：所有新建对象默认处于严格理想无损状态（恢复系数 $e = 1.0$，静/动摩擦 $\mu_s = \mu_k = 0$，空气阻力与弹簧阻尼为 $0$），严格遵循机械能守恒、线动量守恒与角动量守恒；同时也支持按需配置真实摩擦热耗散、焦耳热与流体阻力。
- **高精度辛几何数值求解器**：
  - **Velocity-Verlet + SHAKE/RATTLE** 全约束投影求解（默认 **3600 Hz**，支持最高 7200 Hz）；
  - **Boris 能量守恒回旋旋转积分器**（精准求解正交 $E \perp B$、非均匀磁场 $\nabla B$ 漂移、科里奥利力与马格努斯升力，确保洛伦兹力绝对不做功）；
  - 精确解析 **Sutherland–Hodgman / 圆弓形阿基米德静浮力与稳心扶正力矩**；
  - 解析指数积分 **法拉第-安培单/双导体棒与电容器电磁轨道炮回路**；
  - **NumPy 向量化** $C^1$ 移位力 **Lennard-Jones 12-6 分子动力学** 与 **二维相干波干涉场**；
  - 严格解析 **几何光学引擎**（斯涅尔折射、菲涅耳反射率、全反射临界角、7 波长柯西色散、球面凹凸透镜与球面凹面镜）。
- **双物理体系一键切换（经典物理 48 模型 ⇄ 大尺度相对论 22 模型 · 共计 70 个模型）**：
  - **经典物理模式（8 大专题 · 48 个模型）**：覆盖几何光学、热学与气体动理论、机械波与声学多普勒、有界电磁场与等离子体、传送带与流体空动、动量碰撞与变质量火箭、曲线轨道与刚体机构、天体万有引力与非惯性系（默认 **Obsidian 暗夜工程** 主题）；
  - **相对论物理模式（4 大专题 · 22 个大尺度模型）**：基于 RK4 史瓦西类时/类光测地线、夏皮罗坐标光速延迟、克尔旋转黑洞精确度规（2M 能层参考系拖拽与彭罗斯负能裂变获能）、强场 Zoom-Whirl 涡旋轨道、Peters–Mathews 2.5PN 引力波旋进与偏心圆化、爱因斯坦速度叠加与探照灯光行差、宇宙线 μ子固有时衰变、康普顿光子-电子散射、相对论胡克弹簧振子、同步加速器、高能对撞机静质量生成、1g 林德勒星舰，以及含空间曲率 $k$ 的二阶 FLRW 宇宙学（$\Lambda$CDM 膨胀、闭合大坍缩宇宙蓝移、德西特指数暴胀，默认 **Cosmos 深空视界** 主题）。
- **三套专属主题自由切换与中英双语即时切换**：
  - 17 种经典 CAD 工具 + 15 种相对论工具、悬浮三模式示波器、时间轴回放、原生 `.phso` 工程文件读写与高清 PNG 截图（`F12`）；
  - **Cosmos 深空视界（相对论默认）/ Obsidian 暗夜工程（经典默认）/ Blueprint 工程蓝图（浅色）** 三套主题在任意模式下均可自由切换 + **简体中文 / English** 一键热切换。

---

## 快速使用 (Quick Start)

### 方式一：直接运行独立 Windows 可执行文件（推荐）
前往本仓库 **[Releases](https://github.com/nhlrq9145-dev/physics-origin/releases/latest)** 页面下载 **`Physics-Origin.exe`**，双击即可启动，无需安装 Python。

### v2.2.0 相对论实验室

点击「运行仿真」或按空格，查看底部时间和进度条。空场景会提供「运行轨道示例」入口。单个固定黑洞不会自行移动，可以按提示添加绕行恒星。遇到不兼容的搭建方式，时间轴上方会说明原因和可用操作。

右上角的「暗夜」「深空」「蓝图」可以在仿真过程中直接切换。两个物理模式分别记住主题，恢复默认设置会保留当前模式。

下载 [克尔双向圆轨道示例](https://github.com/nhlrq9145-dev/physics-origin/releases/latest/download/kerr-orbits.phso)，在程序里点击「打开」并按空格运行。橙色探测器沿内圈顺行，青色探测器沿外圈逆行。源码包中也包含 [示例工程](examples/kerr-orbits.phso)。

![克尔黑洞周围的顺行与逆行轨道](docs/kerr-orbits.png)

### 方式二：从源码运行（开发者）
```bash
git clone https://github.com/nhlrq9145-dev/physics-origin.git
cd physics-origin
pip install -r requirements.txt
python -m physics_origin.main
```

### 从空白场景搭建相对论实验

切换到「相对论」后点击「新建」。默认按场景中的对象选择物理模型。右侧「场景与参数」可查看对象列表、手动选模型或调时间倍率。

| 实验 | 搭建方法 |
| --- | --- |
| 恒力下的粒子 | 按 `P` 在空白处放置粒子。右侧「速度」输入 X = 0.4、Y = 0，「外力」输入 X = 0、Y = 0.05，按回车后按空格。粒子向右运动并向上偏转。 |
| 黑洞圆轨道 | 按 `B` 单击放置黑洞，按 `M` 后按住 `Shift`，在距黑洞约 6 个史瓦西半径处单击。也可以选中恒星，在右侧切换顺时针或逆时针。按 `R` 可放置旋转黑洞。 |
| 双黑洞旋进 | 在空白画布用 `B` 分别单击两次，建议两个中心相距约 7 个默认黑洞半径。点击右侧「设置双黑洞绕转初速」，再运行。若要自定初速，直接拖动发射两个动态黑洞。 |
| 引力透镜 | 放置一个黑洞后，按 `O` 从左向右拖动。按住 `Shift` 可一次发射 5 条平行光线。 |
| 高速碰撞与散射 | 在新的空白画布上按 `P`，相向拖出两个粒子。也可按 `E` 放置靶电子，再按 `O` 向它发射光子。 |
| 宇宙膨胀 | 在新的空白画布上按 `G`，按住 `Shift` 在原点外单击生成一圈星系。在「场景与参数」中切换宇宙学参数。 |

按 `空格` 运行或暂停，按 `.` 单步，按 `Shift+R` 回到初态。按 `V` 选中对象后，拖动本体可移位，拖动箭头端点可调初速或光线方向。右键平移、滚轮缩放会固定镜头，`Home` 恢复自动取景。

**调整速度和外力**

- 按 `I` 设置速度，按 `F` 施加恒力。可以从物体上拖出箭头，也可选中物体后从空白处拖动。拖动时按住 `Shift` 锁定水平或竖直方向，按住 `Ctrl` 微调，按 `Esc` 取消。双击物体清除当前工具对应的向量。
- 在右侧「对象属性」中可直接输入 X、Y 分量，回车确认。速度以光速为单位，超限时显示实际采用的分量。两行分别有「归零」按钮，清除外力会保留独立的推力设置。
- 恒力作用于狭义相对论中的可动粒子、星舰或单黑洞周围的测试天体。狭义相对论采用实验室系的动量变化率，单黑洞采用局部无旋参考系的动量变化率。光子只能调整方向。固定物体、黑洞和共动星系不接受恒力。

单击查看、调时间倍率和回放会保留初态。暂停后修改物理参数或增删对象会把当前帧设为新初态，可按 `Ctrl+Z` 撤销。回放到中间帧再继续运行会从此处分支。保存的 `.phso` 保留当前状态和回初态所需的数据，轨迹与逐帧历史只保留在本次会话中。

**模型边界**　单黑洞模型使用赤道面坐标速度，显示的 `dt/dτ` 包含引力时间膨胀。近场圆轨道可能不稳定。双黑洞采用忽略自旋的后牛顿近似，近距高速时限制非物理速度，并合演示假设质量损失 5%。FLRW 使用 Gpc 和 Gyr 时，光速约为 0.3066 Gpc/Gyr。星系颜色表示退行速度比 `Hd/c`，不能直接当作光谱红移。数值演示在坍缩到 `a = 0.08` 或膨胀到 `a = 10⁹` 时停止。

### 物理公式对标与 70 模型全量解析验证（经典 48 + 相对论 22）
完整的解析公式对标记录与复现说明见 [物理公式对标结果](docs/physics-benchmark-results.md)，也可直接在本地一键复现全部自动化校验：
```bash
python tests/verify_physics.py
python tests/audit_all_48_models.py
python tests/audit_relativity.py
python -m unittest discover -s tests
```

### 本地打包单文件 `Physics Origin.exe`
```bash
python build_win.py
# 输出位于 dist/Physics Origin.exe
```

---

## 项目目录结构 (Project Structure)

```text
physics-origin/
├── assets/                          # 应用图标 (icon.ico / icon.png / icon-64.png)
├── physics_origin/
│   ├── main.py                      # 原生 Qt 6 桌面入口与命令行参数处理
│   ├── core/                        # 纯 Python + NumPy 物理与光学求解引擎
│   │   ├── vec2.py                  # 二维矢量与精确多边形质心/转动惯量
│   │   ├── body.py                  # 7 种刚体几何、9 种材质预设、光学/电磁/波动属性
│   │   ├── fields.py                # 有界匀强/梯度/高频交变电磁场区
│   │   ├── optics.py                # 几何光学光线追踪（斯涅尔/菲涅耳/柯西色散/球面透镜）
│   │   ├── collision.py             # 解析圆弧/SAT/圆形碰撞与传送带划痕摩擦求解器
│   │   ├── constraints.py           # 7 种完整与力约束（Pin/Rod/Rope/Spring/Pulley/Prismatic/Weld/Gear）
│   │   └── world.py                 # Velocity-Verlet + SHAKE/RATTLE + Boris + LJ + 浮力主求解器
│   ├── presets/
│   │   └── templates.py             # 8 大类 48 个经典物理模型预设
│   ├── relativity/                  # 大尺度狭义/广义相对论与宇宙学引擎
│   │   ├── world.py                 # 史瓦西/克尔测地线、2.5PN 引力波、康普顿/μ子/弹簧与弯曲 FLRW 求解器
│   │   └── presets.py               # 4 大类 22 个相对论与宇宙学模型预设
│   └── ui/                          # 纯原生 Qt 6 (PySide6) CAD 界面
│       ├── i18n.py                  # 中英双语词典与 JSON 持久化设置
│       ├── theme.py                 # Cosmos/Obsidian/Blueprint 三套 QSS 主题与 Win32 暗色标题栏
│       ├── viewport.py              # 经典物理 QPainter 2D CAD 视口与 17 种交互工具
│       ├── relativity_viewport.py   # 弯曲时空 QPainter 视口（克尔能层、引力波、哈勃球、弹簧、μ子标尺）
│       ├── oscilloscope.py          # 悬浮三模式实时物理遥测示波器
│       ├── inspector.py             # 经典物理属性检视器与全局力场面板
│       ├── relativity_inspector.py  # 相对论四维遥测、黑洞自旋与宇宙学参数检视器
│       ├── settings_dialog.py       # 精简设置弹窗（7 项非重复高级偏好）
│       └── main_window.py           # 主窗口、双体系切换栏、时间轴回放与快捷键管理
├── tests/
│   ├── verify_physics.py            # 24 项解析物理公式证明 + 48 经典模型稳态/双语自动化测试
│   ├── audit_all_48_models.py       # 48 经典物理模型逐一解析公式审计
│   └── audit_relativity.py          # 22 相对论模型逐一解析公式审计与零中文残留校验
├── build_win.py                     # PyInstaller 单文件打包脚本（剔除 WebEngine 冗余模块）
├── requirements.txt
├── pyproject.toml
└── .github/workflows/release.yml    # GitHub Actions 自动测试、编译与发布 Release 工作流
```

---

## Copyright & License / 版权声明

Copyright © 2026 **nhlrq9145-dev**. All rights reserved. Non-commercial use, copying, modification, and distribution are permitted when the copyright notice and license terms are retained. Commercial use or use for profit requires prior written permission. Third-party components remain subject to their own licenses. See [LICENSE](LICENSE).

本项目原创内容的版权由 **nhlrq9145-dev** 独有，保留所有权利。允许在保留版权声明和使用条款的前提下进行非商业使用、复制、修改和分发。未经版权所有者事先书面许可，禁止商业使用或利用本项目盈利。第三方组件遵循其各自的许可证。详见 [LICENSE](LICENSE)。
