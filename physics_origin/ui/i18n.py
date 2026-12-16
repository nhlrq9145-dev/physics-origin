"""Bilingual i18n (zh-CN / en-US) and persistent JSON Settings manager."""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

DEFAULT_SETTINGS: dict[str, Any] = {
    "lang": "zh-CN",  # 'zh-CN' | 'en-US'
    "realm": "classical",  # 'classical' | 'relativity'
    "theme": "obsidian",  # legacy mirror of active realm theme
    "classicalTheme": "obsidian",  # 'obsidian' (default) | 'blueprint' | 'cosmos'
    "relativityTheme": "cosmos",  # 'cosmos' (default) | 'obsidian' | 'blueprint'
    "uiScale": "standard",  # 'compact' | 'standard' | 'comfortable'
    "maxHistoryFrames": 1800,  # 600 | 1800 | 3600
    "maxTrailLength": 320,  # 120 | 320 | 720
    "velScale": 0.22,
    "forceScale": 0.045,
    "precision": 3,  # 2 | 3 | 4
    "showGrid": True,
    "snapToGrid": True,
    "showVelocity": True,
    "showForces": True,
    "showCom": False,
    "showTrails": True,
    "showOscilloscope": True,
}

REL_OPTGROUP_LABELS: list[tuple[str, str]] = [
    ("一 · 自由沙盒与史瓦西黑洞时空 (7)", "I · Blank Sandbox & Schwarzschild Spacetime (7)"),
    ("二 · 克尔旋转黑洞、引力波与强场混沌 (5)", "II · Kerr Spinning BH, Gravitational Waves & Strong GR (5)"),
    ("三 · 狭义相对论、光行差与高能粒子物理 (8)", "III · Special Relativity, Aberration & High-Energy Physics (8)"),
    ("四 · 大尺度宇宙学、暴胀与终极命运 (3)", "IV · Large-Scale Cosmology, Inflation & Cosmic Fate (3)"),
]

REL_TEMPLATE_TITLES: dict[str, tuple[str, str]] = {
    "rel_empty": (
        "空白相对论时空台 (自由搭建 · 自动识别物理体制)",
        "Blank Relativity Sandbox (Free Build · Auto Regime)",
    ),
    "schwarzschild_precession": (
        "水星/S2 近日点进动 · 史瓦西广义相对论玫瑰轨道",
        "Schwarzschild Perihelion Precession · GR Rosette vs Newton",
    ),
    "gravitational_lensing": (
        "爱因斯坦引力透镜 · 光子球 (1.5r_s) 与黑洞阴影",
        "Einstein Gravitational Lensing · Photon Sphere & BH Shadow",
    ),
    "isco_black_hole": (
        "黑洞事件视界与 ISCO 最内稳定圆轨道 (r = 3 r_s)",
        "Black Hole Event Horizon, ISCO (3 r_s) & Plunging Orbit",
    ),
    "gravitational_redshift": (
        "引力时间膨胀原子钟与爱因斯坦引力红移",
        "Gravitational Time Dilation Clocks & Einstein Redshift",
    ),
    "shapiro_time_delay": (
        "夏皮罗雷达时间延迟 · 弯曲时空坐标光速变慢检验",
        "Shapiro Radar Time Delay · Coordinate Light Slowdown",
    ),
    "tidal_spaghettification": (
        "黑洞潮汐撕裂与面条化 · 洛希潮汐张量拉伸挤压",
        "Black Hole Tidal Disruption & Spaghettification",
    ),
    "kerr_frame_dragging": (
        "克尔旋转黑洞参考系拖拽 · 2M 能层与 ZAMO 旋涡",
        "Kerr Spinning Black Hole · Ergosphere & Lense-Thirring Drag",
    ),
    "penrose_energy_extraction": (
        "彭罗斯能层黑洞能量提取 · 负能轨道裂变获能",
        "Penrose Process Energy Extraction · Negative Killing Energy",
    ),
    "black_hole_slingshot_zoom_whirl": (
        "强场黑洞 Zoom-Whirl 涡旋轨道 · 同宿多圈狂旋弹射",
        "Strong-Field BH Zoom-Whirl Orbit · Homoclinic Whirl vs Newton",
    ),
    "binary_inspiral_gw": (
        "双黑洞引力波旋进 · 2.5PN 能量辐射与并合啁啾",
        "Binary Black Hole GW Inspiral · 2.5PN Radiation & Chirp",
    ),
    "eccentric_gw_circularization": (
        "高偏心双黑洞引力波圆化 · 近心点脉冲辐射衰减",
        "Eccentric Binary BH GW Circularization · Peters 2.5PN Damping",
    ),
    "twin_paradox_dilation": (
        "狭义相对论双生子佯谬 · 钟慢效应与洛伦兹尺缩",
        "Special Relativity Twin Paradox · Time Dilation & Contraction",
    ),
    "velocity_addition_beaming": (
        "爱因斯坦速度叠加与相对论探照灯光行差聚束",
        "Einstein Velocity Addition & Relativistic Headlight Beaming",
    ),
    "muon_atmospheric_decay": (
        "宇宙线 μ子大气穿透实验 · 固有时衰变与钟慢实证",
        "Cosmic-Ray Muon Atmospheric Survival · Time Dilation Proof",
    ),
    "relativistic_synchrotron": (
        "相对论同步加速器 · 质增回旋半径 R = γmv/qB",
        "Relativistic Synchrotron · Mass Increase R = γmv/qB",
    ),
    "relativistic_collider": (
        "相对论高能对撞机 · 四维动量守恒与静质量生成",
        "Relativistic Collider · 4-Momentum & Rest-Mass Creation",
    ),
    "compton_photon_scattering": (
        "康普顿光子-电子散射 · 波长红移与四维动量反冲",
        "Compton Photon-Electron Scattering · Δλ Shift & Recoil",
    ),
    "relativistic_harmonic_osc": (
        "相对论胡克弹簧振子 · 锯齿光速上限与周期展宽",
        "Relativistic Hookean Spring Oscillator · |v|<c & Longer Period",
    ),
    "thomas_hyperbolic_rocket": (
        "1g 恒固有加速光子星舰 · 林德勒双曲线时空世界线",
        "1g Constant Proper-Acceleration Starship · Rindler Motion",
    ),
    "friedmann_cosmology": (
        "弗里德曼 ΛCDM 宇宙膨胀 · 哈勃定律与暗能量加速",
        "FLRW ΛCDM Expanding Universe · Hubble Law & Dark Energy",
    ),
    "cosmology_big_crunch": (
        "闭合高密度宇宙大坍缩 · 空间正曲率转向与宇宙蓝移",
        "Closed High-Density Universe Big Crunch · Turnaround & Blueshift",
    ),
    "cosmic_inflation_desitter": (
        "德西特真空指数暴胀 · 恒定哈勃率与静态宇宙视界",
        "de Sitter Exponential Cosmic Inflation · Static Event Horizon",
    ),
}

OPTGROUP_LABELS: list[tuple[str, str]] = [
    ("一 · 几何光学、折射全反射与色散专题", "I · Geometrical Optics, Refraction & Dispersion"),
    ("二 · 热学、气体动理论与统计物理专题", "II · Thermodynamics & Kinetic Theory of Gases"),
    ("三 · 机械波、声学多普勒与相干干涉专题", "III · Mechanical Waves, Acoustics & Interference"),
    ("四 · 有界电磁场、电磁感应与等离子体漂移", "IV · Bounded EM Fields, Induction & Plasma Drift"),
    ("五 · 传送带、板块摩擦与流体空气动力学", "V · Conveyor Belts, Friction & Fluid Aerodynamics"),
    ("六 · 动量守恒、变质量反冲、打击中心与碰撞", "VI · Momentum, Propulsion, Percussion & Collisions"),
    ("七 · 曲线轨道、刚体机构、简正模与混沌振动", "VII · Curved Tracks, Mechanisms & Nonlinear Oscillations"),
    ("八 · 天体万有引力、引力弹弓与非惯性参考系", "VIII · Celestial Gravitation, Slingshot & Rotating Frames"),
]

TEMPLATE_TITLES: dict[str, tuple[str, str]] = {
    "prism_dispersion": (
        "牛顿三棱镜白光色散 · 柯西定律彩虹光谱分离",
        "Newton Prism White-Light Dispersion · Cauchy Spectrum",
    ),
    "lens_mirror_optics": (
        "球面凹凸透镜组与凹面镜 · 平行光束聚焦成像",
        "Spherical Lenses & Concave Mirror · Beam Focusing",
    ),
    "total_internal_reflection": (
        "斯涅尔全反射临界角与光导纤维波导传光",
        "Snell Critical Angle & Optical Fiber Waveguide (TIR)",
    ),
    "adiabatic_piston_gas": (
        "绝热气缸活塞压缩气体 · 做功升温与能量守恒",
        "Adiabatic Piston Gas Compression · Work & Heating",
    ),
    "brownian_equipartition": (
        "布朗运动随机游走 · 双组分气体能量均分定理",
        "Brownian Random Walk · Binary Gas Equipartition",
    ),
    "lennard_jones_crystal": (
        "伦纳德-琼斯分子动力学 · 晶格热振动与撞击熔化",
        "Lennard-Jones Molecular Dynamics · Lattice & Melting",
    ),
    "string_standing_wave": (
        "张紧弦横波传播 · 固定端反相反射与驻波本征模",
        "Tensioned String Transverse Wave · Standing Eigenmode",
    ),
    "wave_impedance_chain": (
        "一维双介质声子链 · 波阻抗突变界面反射与透射",
        "Two-Medium Phonon Chain · Wave Impedance Junction",
    ),
    "doppler_mach_cone": (
        "声学多普勒效应与超音速马赫锥激波包络",
        "Acoustic Doppler Shift & Supersonic Mach Cone (M=1.6)",
    ),
    "double_slit_interference": (
        "双波源相干叠加 · 二维干涉条纹与节线双曲线",
        "Two-Source Coherent Wave Interference & Nodal Lines",
    ),
    "velocity_selector": (
        "速度选择器与质谱仪 · 正交场选速与同位素分离",
        "Velocity Selector & Mass Spectrometer (Crossed E⊥B)",
    ),
    "cyclotron_accel": (
        "劳伦斯回旋加速器 · 双D磁场与交变电场加速",
        "Lawrence Cyclotron · Dual Dees & RF Accelerating Gap",
    ),
    "capacitor_railgun": (
        "电容器放电电磁轨道炮 · 静电能转化与收尾速度",
        "Capacitor-Discharge EM Railgun · Energy Conversion",
    ),
    "em_rail_single": (
        "单导体棒切割磁感线 · 恒力牵引与收尾速度",
        "Single Conducting Rod on Rails · Terminal Velocity",
    ),
    "em_rail_double": (
        "双导体棒切割磁感线 · 安培力耦合与动量守恒",
        "Double Conducting Rods · Ampere Coupling & Momentum",
    ),
    "exb_trochoid_drift": (
        "正交电磁场摆线漂移与非均匀磁场梯度漂移 (∇B)",
        "Crossed E×B Cycloid Drift & ∇B Guiding-Center Drift",
    ),
    "rutherford_cyclotron": (
        "卢瑟福库仑散射与有心静电场",
        "Rutherford Coulomb α-Scattering",
    ),
    "conveyor_horiz": (
        "水平传送带模型 · 无初速滑上加速至共速与划痕",
        "Horizontal Conveyor Belt · Co-Speed & Slip Scratch Δs",
    ),
    "conveyor_incline": (
        "倾斜传送带模型 · 斜向上输送与反向往复临界",
        "Inclined Conveyor Belt · Uphill Transport & Friction",
    ),
    "plank_block": (
        "经典滑块-木板模型 · 相对滑行共速与动量守恒",
        "Block-on-Plank Slip · Momentum & Frictional Heat",
    ),
    "magnus_aerodynamics": (
        "马格努斯效应弧线球 · 伯努利旋转升力对照",
        "Magnus Spin Lift · Backspin vs Neutral vs Topspin",
    ),
    "buoyancy_osc": (
        "阿基米德静浮力 · 理想无损浮体简谐沉浮",
        "Archimedes Buoyancy · SHM Bobbing & Metacentric Stability",
    ),
    "workbench": (
        "理想综合实验台 · 弹性碰撞与简谐弹簧",
        "Ideal Mechanics Workbench · Collisions & Harmonic Spring",
    ),
    "empty": (
        "空白理想工程台 (自由建模 · 默认无损耗)",
        "Blank Ideal Workbench (Free Authoring · Lossless Default)",
    ),
    "elastic_momentum": (
        "二维完全弹性斜碰与等质量正碰",
        "2D Elastic Oblique & Equal-Mass Head-On Collisions",
    ),
    "newtons_cradle": (
        "五球牛顿摆 · 一维弹性动量波传递",
        "Five-Ball Newton's Cradle · Momentum Wave Transfer",
    ),
    "ballistic_pendulum": (
        "子弹打木块冲击摆 · 完全非弹性俘获与摆升",
        "Ballistic Pendulum · Inelastic Capture & Swing Height",
    ),
    "center_of_percussion": (
        "刚体复摆与打击中心 · 2/3L处零支反力冲击对照",
        "Center of Percussion · Zero Pivot Reaction at 2L/3",
    ),
    "rocket_propulsion": (
        "齐奥尔科夫斯基反冲推进 · 多级喷射动量守恒",
        "Tsiolkovsky Multi-Stage Reaction Propulsion (P = 0)",
    ),
    "loop_coaster": (
        "竖直圆环过山车 · 最高点临界速度 v=√(5gR)",
        "Vertical Loop Coaster · Critical Speed v = √(5gR)",
    ),
    "rope_vs_rod": (
        "竖直圆周对比 · 轻绳最高点脱轨 vs 轻杆支撑",
        "Vertical Circle · Flexible Slack Rope vs Rigid Rod",
    ),
    "movable_bowl": (
        "自由可动光滑半圆槽 · 水平动量与能量双守恒",
        "Freely Sliding Semicircular Bowl · Recoil & Energy",
    ),
    "dome_detach": (
        "光滑凸半球面滑落 · cosθ=2/3 脱离临界角",
        "Frictionless Hemisphere Slide · Detachment at cosθ = 2/3",
    ),
    "incline_wedge": (
        "自由可动光滑楔形劈 · 斜面反冲动量守恒",
        "Movable Frictionless Wedge · Horizontal Recoil",
    ),
    "projectile": (
        "理想斜抛弹道 · 30°/45°/60° 等速率发射",
        "Ideal Projectile Trajectories · 30° / 45° / 60° Range",
    ),
    "coupled_modes": (
        "双振子耦合振动 · 简正模拍频能量交替",
        "Coupled Oscillators · Normal Modes & Beat Exchange",
    ),
    "forced_resonance": (
        "受迫简谐振动 · 正弦激励力共振放大",
        "Forced Harmonic Oscillation · Resonance Amplification",
    ),
    "double_pendulum": (
        "拉格朗日双摆 · 非线性混沌与扭簧摆",
        "Lagrangian Double Pendulum · Chaos & Torsion Pendulum",
    ),
    "slider_crank": (
        "曲柄滑块与齿轮啮合传动机构",
        "Slider-Crank & Meshing Gear Train Mechanism",
    ),
    "atwood": (
        "阿特伍德定滑轮机与胡克弹簧振子",
        "Atwood Pulley Machine & Hookean Spring Oscillator",
    ),
    "incline_pulley": (
        "斜面-定滑轮连接体系统",
        "Inclined Plane & Summit Pulley Coupled System",
    ),
    "linkage": (
        "曲柄摇杆四连杆机构",
        "Crank-Rocker Four-Bar Linkage",
    ),
    "rolling_race": (
        "转动惯量对照 · 滑块 vs 实心柱 vs 空心环",
        "Rotational Inertia Race · Block vs Cylinder vs Hoop",
    ),
    "kepler_orbit": (
        "开普勒有心引力 · 椭圆轨道与角动量守恒",
        "Keplerian Central Gravity · Elliptical Orbit & Lz",
    ),
    "gravity_slingshot": (
        "行星引力弹弓效应 · 木星借力加速飞掠",
        "Planetary Gravity Assist · Jupiter Slingshot Flyby",
    ),
    "lagrange_trojan": (
        "限制性三体拉格朗日点 · L4等边三角特洛伊伴星",
        "Restricted 3-Body Lagrange L4 · Trojan Asteroid",
    ),
    "three_body_fig8": (
        "三体问题 · 陈氏无穷八字周期编舞轨道",
        "Three-Body Problem · Chenciner-Montgomery Figure-8",
    ),
    "coriolis_frame": (
        "旋转非惯性参考系 · 科里奥利偏转与傅科玫瑰",
        "Rotating Reference Frame · Coriolis & Foucault Rose",
    ),
}

MATERIAL_NAMES_EN: dict[str, str] = {
    "ideal": "Ideal Lossless (e=1, μ=0)",
    "ideal_brass": "Ideal Brass Weight (e=1, μ=0)",
    "aluminum": "Anodized Aluminum",
    "steel": "Precision Steel",
    "brass": "Damped Brass",
    "wood": "Hardwood Oak",
    "rubber": "High-Bounce Rubber",
    "ice": "Frictionless Ice",
    "stone": "Granite Base",
}

TOOL_PROMPTS: dict[str, tuple[str, str]] = {
    "select": (
        "选择/变换 (V)：点击选中刚体/场区/光源/约束，拖拽变换手柄平移旋转，拖拽矢量箭尖实时调速",
        "Select/Transform (V): Click any body/field/optics/joint; drag gizmos or velocity arrow tips",
    ),
    "particle": (
        "质点 (M)：左键放置无自转理想质点，拖动赋予初速度矢量 (按住 Shift 创建静态点)",
        "Particle (M): Click to place point mass, drag to set initial velocity (Shift = Static)",
    ),
    "box": (
        "矩形刚体 (B)：拖拽绘制矩形刚体，默认理想无损材质 (按住 Shift 创建固定静态障碍)",
        "Box Body (B): Drag to draw rectangle, lossless by default (Shift = Static)",
    ),
    "circle": (
        "圆柱刚体 (C)：拖拽半径创建实心圆柱，可在检视器切换空心薄环 (Shift = 静态)",
        "Circle/Cylinder (C): Drag radius to create cylinder; toggle hollow hoop in Inspector (Shift = Static)",
    ),
    "wedge": (
        "楔形斜面 (W)：拖拽创建直角斜面劈块，默认光滑无摩擦 (Shift = 静态固定斜面)",
        "Wedge/Incline (W): Drag to create right-triangle wedge (Shift = Static)",
    ),
    "arc": (
        "圆弧轨道 (A)：拖拽圆心与半径绘制圆弧光滑轨道，可在检视器调起止角与壁厚",
        "Arc Track (A): Drag center & radius for curved frictionless track (Shift = Static)",
    ),
    "conveyor": (
        "传送带 (T)：拖拽创建恒速传送带，在检视器可设带速 v_b 与摩擦系数 μ",
        "Conveyor Belt (T): Drag to place constant-speed belt; edit belt speed & friction in Inspector",
    ),
    "field": (
        "有界电磁场区 (E)：拖拽框选局部匀强/梯度电磁场区 (Ex, Ey, Bz, ∇B, RF 交变)",
        "Bounded EM Field (E): Drag rectangle to place localized E/B/∇B/RF field zone",
    ),
    "optics": (
        "光学光源 (O)：左键定点并拖拽方向创建激光/平行光/扇形光/白光色散束",
        "Optical Ray Source (O): Click origin & drag beam direction for laser / parallel / fan / white light",
    ),
    "velocity": (
        "初速度矢量 (U)：点击刚体并拖拽设定该物体的初速度矢量 v₀",
        "Initial Velocity (U): Click body & drag to assign initial velocity vector v₀",
    ),
    "force": (
        "施加外力 (F)：点击刚体某作用点并拖拽添加恒力或正弦交变激励外力",
        "External Force (F): Click anchor on body & drag to attach constant or sinusoidal force",
    ),
    "pin": (
        "转动铰链 (J)：点击两刚体交点或刚体与背景创建 Pin 铰链（支持马达/扭簧）",
        "Pin Revolute Joint (J): Click overlap or body-to-world to place pin joint (motor/torsion)",
    ),
    "prismatic": (
        "直线导轨副 (G)：点击刚体并沿导轨轴向拖拽创建无摩擦滑动导轨约束",
        "Prismatic Slider (G): Click body & drag along rail axis to create frictionless slider guide",
    ),
    "weld": (
        "固接焊缝 (K)：点击两接触刚体将其刚性焊接在一起（可设断裂阈值）",
        "Weld Joint (K): Click two overlapping bodies to rigidly weld them (optional break force)",
    ),
    "spring": (
        "胡克弹簧 (S)：拖拽连接两点创建理想无损弹簧（默认阻尼 c=0）",
        "Hookean Spring (S): Drag between two anchors (body or world) for lossless spring (c=0)",
    ),
    "rod": (
        "刚杆 / 轻绳 (L)：拖拽连接两点创建刚性轻杆（可在检视器切换单向松弛轻绳）",
        "Rod / Rope (L): Drag between two anchors for rigid rod (toggle unilateral rope in Inspector)",
    ),
    "pulley": (
        "定滑轮绳组 (P)：依次点击左物体锚点 → 滑轮悬点 → 右物体锚点创建定滑轮约束",
        "Pulley System (P): Click Body A anchor → Pulley pivot → Body B anchor",
    ),
}

_RAW_SCENE_NAME_PHRASES: list[tuple[str, str]] = [
    ("重火石玻璃等边三棱镜", "Flint-Glass Equilateral Prism"),
    ("强色散", "High Dispersion"),
    ("光谱观测接收屏", "Spectrum Observation Screen"),
    ("红680nm → 紫410nm", "Red 680nm → Violet 410nm"),
    ("辅助镀银平面反射镜", "Silvered Flat Mirror"),
    ("准直太阳白光束 (7波长复合光)", "Collimated White Sunbeam (7λ)"),
    ("上光路：双凸球面会聚透镜", "Upper Path: Biconvex Converging Lens"),
    ("上光路焦后成像屏", "Upper Imaging Screen"),
    ("532nm 绿光平行准直光束", "532nm Green Collimated Beam"),
    ("下光路：双凹发散球面透镜", "Lower Path: Biconcave Diverging Lens"),
    ("右侧凹面球面反射镜", "Concave Spherical Mirror"),
    ("465nm 蓝光平行准直光束", "465nm Blue Collimated Beam"),
    ("高折射率光导波导芯层", "High-Index Optical Waveguide Core"),
    ("全反射传光", "TIR Guiding"),
    ("光纤耦合红光激光器", "Fiber-Coupled Red Laser"),
    ("半厚玻璃砖", "Glass Slab"),
    ("临界角", "Critical Angle"),
    ("扇形激光束 (展示折射→掠射临界→全反射)", "Laser Fan (Refraction → Grazing → TIR)"),
    ("绝热气缸底壁", "Adiabatic Cylinder Base"),
    ("绝热气缸左壁", "Adiabatic Left Wall"),
    ("绝热气缸右壁", "Adiabatic Right Wall"),
    ("绝热重活塞", "Heavy Adiabatic Piston"),
    ("重力压缩气体升温", "Adiabatic Compression"),
    ("无摩擦竖直气缸导轨", "Frictionless Vertical Guide"),
    ("气体分子_", "Gas Molecule_"),
    ("绝热容器下壁", "Adiabatic Bottom Wall"),
    ("绝热容器上壁", "Adiabatic Top Wall"),
    ("绝热容器左壁", "Adiabatic Left Wall"),
    ("绝热容器右壁", "Adiabatic Right Wall"),
    ("悬浮布朗花粉微粒", "Brownian Pollen Grain"),
    ("初静止→随机游走", "Rest → Random Walk"),
    ("重气体分子", "Heavy Gas"),
    ("轻气体分子", "Light Gas"),
    ("腔体下壁", "Chamber Bottom"),
    ("腔体上壁", "Chamber Top"),
    ("腔体左壁", "Chamber Left"),
    ("腔体右壁", "Chamber Right"),
    ("晶格原子_", "Crystal Atom_"),
    ("高能撞击团簇_", "Impactor Atom_"),
    ("驻波弦质点_", "Standing String Bead_"),
    ("驻波本征谐振激励", "Standing-Wave Eigenmode Driver"),
    ("横波导引_", "Transverse Guide_"),
    ("弦张力段_", "String Tension_"),
    ("右固定端锚点", "Right Fixed Anchor"),
    ("左边界弹性端", "Left Boundary Spring"),
    ("脉冲弦质点_", "Pulse String Bead_"),
    ("脉冲横波导引_", "Pulse Guide_"),
    ("脉冲左固定端", "Pulse Left Anchor"),
    ("脉冲右固定端", "Pulse Right Anchor"),
    ("脉冲张力段_", "Pulse Tension_"),
    ("重介质质点_", "Dense Medium Bead_"),
    ("轻介质质点_", "Light Medium Bead_"),
    ("介质横波导引_", "Medium Guide_"),
    ("耦合张力_", "Coupling Spring_"),
    ("左端锚点", "Left Anchor"),
    ("右端锚点", "Right Anchor"),
    ("亚音速多普勒波源", "Subsonic Doppler Source"),
    ("前密后疏", "Compressed Ahead"),
    ("超音速飞行波源", "Supersonic Source"),
    ("马赫锥", "Mach Cone"),
    ("相干波源", "Coherent Source"),
    ("电磁炮导轨匀强磁场室", "Railgun Magnetic Chamber"),
    ("电磁炮上导电轨", "Upper Conducting Rail"),
    ("电磁炮下导电轨", "Lower Conducting Rail"),
    ("电枢弹丸", "Armature Projectile"),
    ("无摩擦发射导轨约束", "Frictionless Launch Rail"),
    ("上室：正交电磁场 E×B 摆线漂移区", "Upper: Crossed E×B Cycloid Drift Zone"),
    ("初静止正离子 (标准旋轮线/摆线漂移", "Positive Ion from Rest (Cycloid Drift"),
    ("下室：非均匀磁场 ∇B 导心梯度漂移区", "Lower: Inhomogeneous ∇B Drift Zone"),
    ("回旋正离子 (强场曲率小·弱场曲率大 → ∇B漂移)", "Gyrating Ion (∇B Guiding-Center Drift)"),
    ("绿茵球场地面", "Pitch Ground"),
    ("下旋飘升球", "Backspin Lift Ball"),
    ("向上马格努斯升力", "Upward Magnus Lift"),
    ("无旋标准抛体球", "Non-Spinning Ball"),
    ("伽利略抛物线基准", "Galileo Parabola"),
    ("上旋急坠弧线球", "Topspin Diving Ball"),
    ("向下伯努利压降", "Downward Magnus Dip"),
    ("左自由刚杆：正中打击中心 (顶端瞬心零反冲!)", "Left Free Rod: Struck at 2L/3 (Zero Top Recoil!)"),
    ("左顶端瞬心见证球 (纹丝不动 v=0!)", "Left Witness Sphere (Remains Motionless v=0!)"),
    ("左撞击球 (精确击中打击中心 d≈2L/3)", "Left Striker (Hits Center of Percussion 2L/3)"),
    ("右自由刚杆：偏离打击中心 (顶端剧烈后坐反冲!)", "Right Free Rod: Off-Center Hit (Top Kicks Back!)"),
    ("右顶端反冲见证球 (被剧烈弹飞!)", "Right Witness Sphere (Kicked Violently!)"),
    ("右撞击球 (偏离打击中心击中底端)", "Right Striker (Off-Center Bottom Hit)"),
    ("主箭体载荷舱", "Main Rocket Payload"),
    ("反冲加速", "Reaction Thrust"),
    ("一级推进工质质量块", "Stage-1 Propellant Mass"),
    ("二级高速喷射工质", "Stage-2 High-Isp Propellant"),
    ("一级发动机推力", "Stage-1 Engine Thrust"),
    ("一级尾喷口反作用力", "Stage-1 Exhaust Reaction"),
    ("二级离子推力", "Stage-2 Ion Thrust"),
    ("二级高速羽流反冲", "Stage-2 Plume Reaction"),
    ("巨行星木星", "Planet Jupiter"),
    ("轨道速度", "Orbital Speed"),
    ("旅行者号探测器", "Voyager Spacecraft"),
    ("弹弓加速至", "Slingshot Boost to"),
    ("中心恒星", "Central Star"),
    ("主行星木星", "Primary Planet Jupiter"),
    ("L4 特洛伊小行星 (等边三角稳定点伴行)", "L4 Trojan Asteroid (Equilateral Libration)"),
    ("水平恒速传送带", "Horizontal Conveyor Belt"),
    ("右侧光滑接收台", "Smooth Receiving Platform"),
    ("无初速工件 A", "Workpiece A from Rest"),
    ("加速至共速", "Accelerates to Co-Speed"),
    ("反向滑入物块 B", "Reverse-Entry Block B"),
    ("折返", "Reversal"),
    ("倾斜上行传送带", "Inclined Uphill Conveyor"),
    ("底端轻放输送工件", "Bottom-Placed Workpiece"),
    ("理想无摩擦水平地面", "Frictionless Horizontal Floor"),
    ("理想光滑弹性地面", "Ideal Smooth Elastic Ground"),
    ("长木板 M", "Long Plank M"),
    ("初静止", "Initially at Rest"),
    ("滑块 m", "Slider Block m"),
    ("速度选择器", "Velocity Selector"),
    ("准直狭缝上挡板", "Upper Collimator Baffle"),
    ("狭缝下挡板 + 感光底片 (e=0 离子落点记录)", "Lower Baffle & Detector Plate (e=0)"),
    ("质谱偏转磁场室", "Mass Spectrometer Chamber"),
    ("轻同位素离子", "Light Isotope Ion"),
    ("重同位素离子", "Heavy Isotope Ion"),
    ("超速杂散粒子", "Fast Stray Ion"),
    ("被滤除", "Filtered Out"),
    ("左 D 形盒磁场", "Left Dee Magnetic Zone"),
    ("右 D 形盒磁场", "Right Dee Magnetic Zone"),
    ("高频交变加速缝", "RF AC Accelerating Gap"),
    ("回旋加速质子", "Cyclotron Proton"),
    ("螺旋扩轨加速", "Outward Spiral"),
    ("导轨匀强磁场区", "Rail Magnetic Field Zone"),
    ("平行金属上导轨", "Upper Parallel Rail"),
    ("平行金属下导轨", "Lower Parallel Rail"),
    ("切割磁感线导体棒", "Flux-Cutting Conducting Rod"),
    ("恒定外拉牵引力 F", "Constant Pulling Force F"),
    ("光滑导轨线性约束", "Frictionless Rail Guide"),
    ("宽域匀强磁场区", "Wide Uniform Magnetic Zone"),
    ("入射导体棒 1", "Incident Conducting Rod 1"),
    ("受感导体棒 2", "Induced Conducting Rod 2"),
    ("平行导轨", "Parallel Rail"),
    ("固定金原子核", "Fixed Gold Nucleus"),
    ("小瞄准距 α粒子", "Small-b α-Particle"),
    ("大角背散射", "Backscatter"),
    ("中瞄准距 α粒子", "Medium-b α-Particle"),
    ("大瞄准距 α粒子", "Large-b α-Particle"),
    ("微偏转", "Small Deflection"),
    ("左侧理想发射台", "Left Launch Platform"),
    ("右侧弹性挡墙", "Right Elastic Wall"),
    ("理想弹性发射球", "Elastic Launch Sphere"),
    ("理想光滑滑块", "Ideal Smooth Block"),
    ("理想光滑斜面", "Ideal Smooth Ramp"),
    ("斜面底端固定座", "Ramp Base Stopper"),
    ("斜面无阻尼弹簧振子", "Undamped Ramp Oscillator"),
    ("理想无损弹簧", "Ideal Lossless Spring"),
    ("正碰入射球", "Head-On Incident Sphere"),
    ("正碰静止球", "Head-On Target Sphere"),
    ("二维偏心入射球", "2D Off-Center Sphere"),
    ("自由刚性长梁", "Free Rigid Beam"),
    ("牛顿摆球", "Cradle Sphere"),
    ("悬索", "Suspension Cord"),
    ("冲击摆靶木块", "Ballistic Pendulum Block"),
    ("前悬绳", "Front Suspension"),
    ("后悬绳", "Rear Suspension"),
    ("高速弹丸", "High-Speed Bullet"),
    ("嵌入木块!", "Embeds on Hit!"),
    ("碰撞俘获固接", "Inelastic Impact Weld"),
    ("助跑水平光滑轨道", "Smooth Approach Track"),
    ("竖直圆环轨道", "Vertical Circular Loop"),
    ("过山车质点", "Coaster Particle"),
    ("左：轻绳小球", "Left: Flexible Rope Ball"),
    ("高处松弛脱轨!", "Goes Slack Near Top!"),
    ("单向柔索轻绳 (松弛不承压)", "Unilateral Rope (No Compression)"),
    ("右：轻杆小球", "Right: Rigid Rod Ball"),
    ("杆支撑整周圆周!", "Full 360° Support!"),
    ("双向刚性轻杆 (最高点可提供支持力)", "Rigid Massless Rod"),
    ("自由可动光滑半圆槽", "Movable Semicircular Bowl"),
    ("光滑水平桌面导轨", "Frictionless Table Guide"),
    ("槽内滑落小球", "Sliding Sphere in Bowl"),
    ("水平接收地面", "Horizontal Ground"),
    ("光滑固定凸半球面", "Fixed Smooth Hemisphere"),
    ("顶端静止释放质点 (在 cosθ=⅔ 处精确脱离!)", "Apex Particle (Detaches at cosθ = 2/3!)"),
    ("理想光滑水平导轨", "Smooth Horizontal Guide"),
    ("自由可动光滑劈块", "Movable Smooth Wedge"),
    ("下滑理想刚球", "Sliding Rigid Sphere"),
    ("理想发射质点", "Ideal Projectile"),
    ("最大射程", "Max Range"),
    ("左振子", "Left Oscillator"),
    ("初始激发", "Initially Displaced"),
    ("右振子", "Right Oscillator"),
    ("拍频共振接收", "Beat Receiver"),
    ("水平无损导轨", "Horizontal Lossless Guide"),
    ("左端主弹簧", "Left Main Spring"),
    ("弱耦合弹簧", "Weak Coupling Spring"),
    ("右端主弹簧", "Right Main Spring"),
    ("水平导轨", "Horizontal Guide"),
    ("固有弹簧", "Natural Spring"),
    ("简谐激励力", "Harmonic Driving Force"),
    ("共振受迫振子", "Resonant Driven Block"),
    ("离振对照振子", "Off-Resonance Block"),
    ("小齿轮轴", "Pinion Axle"),
    ("大齿轮轴", "Gear Wheel Axle"),
    ("啮合齿轮副", "Meshing Gear Pair"),
    ("往复活塞滑块", "Reciprocating Piston"),
    ("气缸直线导轨副", "Cylinder Slider Guide"),
    ("活塞连杆", "Connecting Rod"),
    ("重配重块", "Heavy Weight"),
    ("轻配重块", "Light Weight"),
    ("理想阿特伍德定滑轮组", "Ideal Atwood Pulley"),
    ("独立无损弹簧振子", "Independent Spring Oscillator"),
    ("理想胡克弹簧", "Ideal Hookean Spring"),
    ("光滑固定斜面", "Smooth Fixed Incline"),
    ("斜面滑块", "Incline Block"),
    ("竖直悬挂重物", "Hanging Weight"),
    ("斜面顶端定滑轮绳组", "Summit Pulley Rope"),
    ("光滑滑块", "Frictionless Block"),
    ("实心圆柱", "Solid Cylinder"),
    ("空心薄环", "Hollow Hoop"),
    ("水池底部基座", "Tank Floor"),
    ("轻质浮块 A (无损简谐沉浮)", "Light Float A (Lossless SHM)"),
    ("宽体浮船 B (演示浮心稳心恢复力矩扶正!)", "Wide Barge B (Metacentric Righting!)"),
    ("椭圆轨道内行星", "Elliptical Inner Planet"),
    ("近圆轨道外行星", "Near-Circular Outer Planet"),
    ("三体恒星", "Three-Body Star"),
    ("旋转参考系原点盘", "Rotating Frame Origin"),
    ("径向发射质点 A (向右科里奥利偏转)", "Radial Particle A (Coriolis Deflection)"),
    ("反向径向质点 B", "Opposite Radial Particle B"),
    ("傅科摆进动振子 (花瓣玫瑰轨)", "Foucault Precessing Oscillator"),
    ("中心各向同性恢复力弹簧", "Central Isotropic Spring"),
    ("铰链_", "Pin_"),
    ("刚杆_", "Rod_"),
    ("弹簧_", "Spring_"),
    ("定滑轮组_", "Pulley_"),
    ("滑轮组_", "Pulley_"),
    ("导轨副_", "Slider_"),
    ("固接焊缝_", "Weld_"),
    ("齿轮副_", "Gear_"),
    ("底端无初速货箱 (μk>tanθ 加速上送)", "Bottom Crate from Rest (μk > tanθ Uphill)"),
    ("理想光滑地面 (μ₁=0, 系统动量守恒)", "Frictionless Floor (μ₁=0, Momentum Conserved)"),
    ("上平行金属导轨", "Upper Parallel Metal Rail"),
    ("下平行金属导轨", "Lower Parallel Metal Rail"),
    ("无摩擦导轨约束", "Frictionless Rail Guide"),
    ("光滑上导轨", "Smooth Upper Rail"),
    ("光滑下导轨", "Smooth Lower Rail"),
    ("双杆共用匀强磁场", "Shared Uniform Magnetic Field"),
    ("摆球 #", "Pendulum Sphere #"),
    ("悬线 #", "Suspension Line #"),
    ("冲击摆沙箱木块 M", "Ballistic Sandbox Block M"),
    ("左悬绳", "Left Suspension Cord"),
    ("右悬绳", "Right Suspension Cord"),
    ("共振振子", "Resonant Oscillator"),
    ("非共振对照振子", "Off-Resonance Oscillator"),
    ("上摆锤", "Upper Bob"),
    ("下摆锤", "Lower Bob"),
    ("扭转弹簧谐振梁", "Torsion-Spring Beam"),
    ("第一刚杆", "Upper Rigid Rod"),
    ("第二刚杆", "Lower Rigid Rod"),
    ("中心扭簧轴承", "Center Torsion Pivot"),
    ("主动小齿轮", "Driving Pinion"),
    ("从动大齿轮", "Driven Gear Wheel"),
    ("理想弹性地面", "Ideal Elastic Ground"),
    ("斜面滑块 m", "Incline Block m"),
    ("曲柄-连杆铰链", "Crank-Coupler Pin"),
    ("连杆-摇杆铰链", "Coupler-Rocker Pin"),
    ("曲柄杆", "Crank Link"),
    ("摇杆", "Rocker Link"),
    ("连杆", "Coupler Link"),
    ("曲柄支座", "Crank Ground Pivot"),
    ("摇杆支座", "Rocker Ground Pivot"),
    ("光滑无摩擦导轨", "Frictionless Slide Track"),
    ("纯滚动实心柱导轨", "Pure-Rolling Cylinder Track"),
    ("纯滚动空心环导轨", "Pure-Rolling Hoop Track"),
    ("理想质点_", "Particle_"),
    ("矩形刚体_", "Box_"),
    ("圆柱刚体_", "Circle_"),
    ("楔形斜面_", "Wedge_"),
    ("圆弧轨道_", "ArcTrack_"),
    ("传送带_", "Conveyor_"),
    ("电磁场区_", "EMField_"),
    ("光学光源_", "RaySource_"),
    ("外力 F", "Force F"),
    # Relativistic realm entity phrases
    ("史瓦西黑洞", "Schwarzschild Black Hole"),
    ("相对论进动恒星 S2", "GR Precessing Star S2"),
    ("牛顿闭合椭圆参照星", "Newtonian Reference Ellipse"),
    ("引力透镜黑洞 (视界 r_s=1, 光子球 1.5r_s, 阴影 b_c=2.598r_s)", "Lensing Black Hole (r_s=1, r_ph=1.5, b_c=2.598 r_s)"),
    ("被视界俘获光子", "Horizon-Captured Photon"),
    ("亚临界坠落光子", "Sub-Critical Plunging Photon"),
    ("光子球掠射光子", "Photon-Sphere Grazing Photon"),
    ("强场引力偏折光子", "Strong-Field Deflected Photon"),
    ("爱因斯坦透镜光子", "Einstein Lensed Photon"),
    ("弱场爱因斯坦偏折", "Weak-Field Einstein Deflection"),
    ("对称下侧光子球掠射", "Lower Photon-Sphere Grazing"),
    ("对称下侧强场偏折", "Lower Strong-Field Deflection"),
    ("对称下侧引力透镜", "Lower Einstein Lensed Photon"),
    ("对称下侧弱场偏折", "Lower Weak-Field Deflection"),
    ("超大质量黑洞", "Supermassive Black Hole"),
    ("外侧稳定圆轨探测器", "Outer Stable Circular Probe"),
    ("ISCO 最内稳定圆轨", "ISCO Circular Orbit"),
    ("亚 ISCO 坠落吸积体", "Sub-ISCO Plunging Accretor"),
    ("坠入视界!", "Plunges into Horizon!"),
    ("旋进主黑洞 M₁ (GW 2.5PN 辐射衰减)", "Inspiraling Primary BH M₁ (2.5PN GW)"),
    ("旋进伴黑洞 M₂ (引力波啁啾并合)", "Inspiraling Secondary BH M₂ (GW Chirp)"),
    ("致密相对论星体 / 黑洞", "Compact Relativistic Body / BH"),
    ("近视界原子钟 A", "Near-Horizon Clock A"),
    ("中场原子钟 B", "Mid-Field Clock B"),
    ("远场基准原子钟 C", "Far Reference Clock C"),
    ("引力红移光子束 1 (420nm → 红移至 680nm+)", "Redshift Photon Beam 1 (420nm → Redshifted)"),
    ("引力红移光子束 2 (420nm → 红移)", "Redshift Photon Beam 2 (420nm → Redshifted)"),
    ("地球留守双生子 A", "Earth Stationary Twin A"),
    ("星际飞船双生子 B (β=0.866c, γ=2.0, 尺缩 50%)", "Relativistic Starship Twin B (β=0.866c, γ=2.0, 50% L)"),
    ("目标恒星系 (距地球 D = 8.66 光年)", "Target Star System (D = 8.66 ly)"),
    ("相对论质子", "Relativistic Proton"),
    ("经典牛顿参照质子", "Newtonian Reference Proton"),
    ("上束：相对论入射质子", "Upper: Relativistic Incident Proton"),
    ("上束：静止等质量靶质子 (弹碰张角 θ₁+θ₂ < 90°!)", "Upper: Stationary Equal Target (θ₁+θ₂ < 90°!)"),
    ("下束：左对撞粒子", "Lower: Left Collider Particle"),
    ("下束：右对撞粒子 (β=-0.80c → 融合静质量 M=3.333)", "Lower: Right Particle (β=-0.80c → M_rest=3.333)"),
    ("林德勒事件视界参考桩", "Rindler Event Horizon Marker"),
    ("1g 恒固有加速光子星舰 (α=1.0 ly/yr², v→c 永不超光速)", "1g Proper-Accel Starship (α=1.0 ly/yr², v<c)"),
    ("基准光锥脉冲", "Reference Light-Cone Pulse"),
    ("观测者银河系 (共动原点, z=0)", "Observer Milky Way (Comoving Origin, z=0)"),
    ("近邻星系团_", "Nearby Cluster_"),
    ("中距星系_", "Mid-Range Galaxy_"),
    ("深空高红移星系_", "Deep Redshift Galaxy_"),
    ("致密太阳/黑洞引力阱 (夏皮罗延迟 r_s=1.0)", "Compact Mass Gravity Well (Shapiro Delay r_s=1.0)"),
    ("地球雷达发射站", "Earth Radar Transmitter"),
    ("金星/深空雷达接收站", "Venus / Deep-Space Radar Receiver"),
    ("平直时空基准光脉冲 (v ≡ c, 无夏皮罗延迟)", "Flat-Spacetime Reference Pulse (v ≡ c, Zero Delay)"),
    ("中场引力延迟雷达波", "Mid-Field Shapiro Radar Pulse"),
    ("强场掠射夏皮罗延迟波 (b = 3.2 r_s, 显著滞后!)", "Grazing Shapiro-Delayed Pulse (b = 3.2 r_s, Lagging!)"),
    ("潮汐撕裂黑洞 (r_s = 1.0, 洛希潮汐张量 ~ 2GM/r³)", "Tidal-Disruption Black Hole (r_s=1.0, Tidal ~ 2GM/r³)"),
    ("恒星核心质元 (径向拉伸 · 横向挤压面条化)", "Star Core Element (Radial Stretch & Transverse Squeeze)"),
    ("潮汐星体碎片_", "Tidal Star Fragment_"),
    ("克尔高速旋转黑洞 (a*=0.95, 视界 r₊=1.31M, 能层 2M)", "Kerr Fast-Spinning BH (a*=0.95, r₊=1.31M, Ergo 2M)"),
    ("零角动量 ZAMO 探测器 (L≡0 仍被参考系拖拽正向旋涡!)", "Zero-Angular-Momentum ZAMO Probe (L≡0 Frame-Dragged!)"),
    ("顺行近视界稳定轨 (L=+2.85, 自旋大幅缩小 ISCO!)", "Prograde Tight Orbit (L=+2.85, Spin Shrinks ISCO!)"),
    ("逆行入能层探测器 (L=-1.60 → 进入 2M 能层被迫反转顺行!)", "Retrograde Probe (L=-1.60 → Forced Prograde in 2M Ergo!)"),
    ("近极端克尔旋转黑洞 (a*=0.99, 视界 1.14M, 能层 2M)", "Near-Extremal Kerr BH (a*=0.99, r₊=1.14M, Ergo 2M)"),
    ("彭罗斯能层母探测器 (E₀=1.0 → 裂变逃逸获能 E_B > E₀!)", "Penrose Mother Probe (E₀=1.0 → Splits for E_B > E₀!)"),
    ("负能量抛弃碎片 A (E_A < 0 坠入黑洞!)", "Negative-Energy Fragment A (E_A < 0 Plunges into BH!)"),
    ("强场史瓦西黑洞 (r_s=1.0, 近视界 Zoom-Whirl 涡旋区)", "Strong-Field Schwarzschild BH (Zoom-Whirl Zone)"),
    ("强场 Zoom-Whirl 涡旋恒星 (急坠→多圈狂旋→弹出!)", "Strong-Field Zoom-Whirl Star (Zoom → Whirl → Zoom!)"),
    ("同初态牛顿对照星 (仅平淡闭合椭圆 r_p=5.0 r_s)", "Identical-IC Newtonian Star (Mild Ellipse r_p=5.0 r_s)"),
    ("高偏心双黑洞 M₁ (e₀≈0.37 → 引力波圆化旋进)", "Eccentric Binary BH M₁ (e₀≈0.37 → GW Circularization)"),
    ("高偏心双黑洞 M₂ (近心点引力波脉冲辐射)", "Eccentric Binary BH M₂ (Periapsis GW Bursts)"),
    ("相对论母舰", "Relativistic Flagship"),
    ("前射相对论探测艇 (0.8c ⊕ 0.8c = 0.9756c < c!)", "Forward SR Probe (0.8c ⊕ 0.8c = 0.9756c < c!)"),
    ("光速不可逾越基准脉冲", "Unbreakable Light-Speed Pulse"),
    ("伽利略叠加错误幽灵 (0.8+0.8 = 1.60c 违法超光速!)", "Galilean Ghost (0.8+0.8 = 1.60c Violates c!)"),
    ("相对论探照灯发射舰 (β=0.85c, 各向同性光束前向聚束!)", "Headlight Beaming Ship (β=0.85c, Forward Aberration!)"),
    ("光行差聚束光子_", "Aberrated Beam Photon_"),
    ("海平面 μ子探测器基准桩 (海拔 y = 0 km)", "Sea-Level Muon Detector (Altitude y = 0 km)"),
    ("牛顿无钟慢 μ子 (v=0.995c, γ≡1 → 仅飞 0.66km 衰变!)", "Newtonian Muon (v=0.995c, γ≡1 → Decays at 0.66km!)"),
    ("中能相对论 μ子 (β=0.990c, γ=7.1 → 存活 4.63km)", "Mid-Energy SR Muon (β=0.990c, γ=7.1 → 4.63km)"),
    ("高能相对论 μ子 (β=0.995c, γ=10.0 → 存活 6.57km)", "High-Energy SR Muon (β=0.995c, γ=10.0 → 6.57km)"),
    ("超高能宇宙线 μ子 (β=0.9985c, γ=18.3 → 穿透 10km 抵海面!)", "Ultra-SR Cosmic Muon (β=0.9985c, γ=18.3 → Reaches Ground!)"),
    ("上束：康普顿 60° 散射电子", "Upper: Compton 60° Recoil Electron"),
    ("上束：γ光子", "Upper: γ-Photon"),
    ("中束：康普顿 90° 散射电子", "Middle: Compton 90° Recoil Electron"),
    ("中束：γ光子", "Middle: γ-Photon"),
    ("下束：康普顿 150° 背散射电子", "Lower: Compton 150° Backscatter Electron"),
    ("下束：γ光子", "Lower: γ-Photon"),
    ("相对论胡克弹簧振子 (k=1.5, v_max=0.992c < c, T_rel > T_cl!)", "Relativistic Hookean Spring (k=1.5, v_max=0.992c < c)"),
    ("经典牛顿弹簧参照振子 (v_max=3.67c 违法超光速, T_cl=5.13)", "Newtonian Spring Reference (v_max=3.67c > c, T_cl=5.13)"),
    ("克尔旋转黑洞_", "KerrBH_"),
    ("双黑洞伴体_", "BinaryBH_"),
    ("引力原子钟_", "AtomicClock_"),
    ("光子星舰_", "Starship_"),
    ("高能对撞粒子_", "ColliderParticle_"),
    ("自由散射电子_", "TargetElectron_"),
    ("宇宙线μ子_", "CosmicMuon_"),
    ("相对论弹簧振子_", "RelSpringOsc_"),
    ("潮汐星团质元_", "TidalCluster_"),
    ("共动星系_", "ComovingGalaxy_"),
    ("透镜光束_", "LensRay_"),
    ("相对论天体_", "RelBody_"),
    ("光子_", "Photon_"),
]

# Sort descending by Chinese source phrase length so longer specific phrases match first
SCENE_NAME_PHRASES: list[tuple[str, str]] = sorted(
    _RAW_SCENE_NAME_PHRASES, key=lambda pair: len(pair[0]), reverse=True
)


def translate_entity_name_to_en(zh_name: str) -> str:
    out = zh_name
    for zh, en in SCENE_NAME_PHRASES:
        if zh in out:
            out = out.replace(zh, en)
    return out


def default_settings_path() -> Path:
    appdata = os.environ.get("APPDATA")
    if appdata:
        return Path(appdata) / "Physics Origin" / "settings.json"
    return Path.home() / ".physics_origin" / "settings.json"


class SettingsAndI18n:
    def __init__(self, settings_path: str | Path | None = None) -> None:
        self.path: Path = Path(settings_path) if settings_path else default_settings_path()
        self.settings: dict[str, Any] = dict(DEFAULT_SETTINGS)
        self.load()

    @property
    def lang(self) -> str:
        return str(self.settings.get("lang", "zh-CN"))

    def is_en(self) -> bool:
        return self.lang == "en-US"

    def L(self, zh: str, en: str) -> str:
        return en if self.is_en() else zh

    def material_name(self, mat_id: str, fallback_name: str) -> str:
        if self.is_en() and mat_id in MATERIAL_NAMES_EN:
            return MATERIAL_NAMES_EN[mat_id]
        return fallback_name

    def category_label(self, idx: int) -> str:
        zh, en = OPTGROUP_LABELS[idx]
        return en if self.is_en() else zh

    def rel_category_label(self, idx: int) -> str:
        zh, en = REL_OPTGROUP_LABELS[idx]
        return en if self.is_en() else zh

    def template_title(self, key: str) -> str:
        pair = TEMPLATE_TITLES.get(key) or REL_TEMPLATE_TITLES.get(key)
        if not pair:
            return key
        return pair[1] if self.is_en() else pair[0]

    @property
    def active_realm(self) -> str:
        return str(self.settings.get("realm", "classical"))

    @property
    def active_theme(self) -> str:
        if self.active_realm == "relativity":
            return str(self.settings.get("relativityTheme", "cosmos"))
        return str(self.settings.get("classicalTheme", "obsidian"))

    def set_active_theme(self, theme_name: str) -> None:
        if self.active_realm == "relativity":
            self.settings["relativityTheme"] = theme_name
        else:
            self.settings["classicalTheme"] = theme_name
        self.settings["theme"] = theme_name

    def tool_prompt(self, tool_id: str) -> str:
        pair = TOOL_PROMPTS.get(tool_id)
        if not pair:
            return ""
        return pair[1] if self.is_en() else pair[0]

    def fmt(self, value: float) -> str:
        p = int(self.settings.get("precision", 3))
        p = max(1, min(6, p))
        return f"{value:.{p}f}"

    def load(self) -> None:
        try:
            if self.path.exists():
                parsed = json.loads(self.path.read_text(encoding="utf-8"))
                if isinstance(parsed, dict):
                    merged = dict(DEFAULT_SETTINGS)
                    merged.update(parsed)
                    self.settings = merged
        except Exception:
            self.settings = dict(DEFAULT_SETTINGS)

    def save(self) -> None:
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            self.path.write_text(
                json.dumps(self.settings, ensure_ascii=False, indent=2),
                encoding="utf-8",
            )
        except Exception:
            pass

    def reset_defaults(self) -> None:
        # Preferences must not route the transport and theme to a hidden world.
        realm = self.active_realm
        self.settings = dict(DEFAULT_SETTINGS, realm=realm)
        self.settings["theme"] = self.active_theme
        self.save()

    def translate_world_entities(self, world: Any) -> None:
        if world is None:
            return
        to_en = self.is_en()

        def apply_obj(obj: Any) -> None:
            if obj is None or not isinstance(getattr(obj, "name", None), str):
                return
            if getattr(obj, "_zh_name", None) is None:
                obj._zh_name = obj.name
                obj._en_name = translate_entity_name_to_en(obj.name)
            elif not to_en and obj.name != obj._en_name:
                obj._zh_name = obj.name
                obj._en_name = translate_entity_name_to_en(obj.name)
            elif to_en and obj.name != obj._zh_name and obj.name != obj._en_name:
                obj._en_name = obj.name
                obj._zh_name = obj.name
            obj.name = obj._en_name if to_en else obj._zh_name

        for b in world.bodies:
            apply_obj(b)
            for f in getattr(b, "forces", ()):
                apply_obj(f)
        for fz in getattr(world, "fields", ()):
            apply_obj(fz)
        for rs in getattr(world, "ray_sources", ()):
            apply_obj(rs)
        for ph in getattr(world, "photons", ()):
            apply_obj(ph)
        for c in getattr(world, "constraints", ()):
            apply_obj(c)
