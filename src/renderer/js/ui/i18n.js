(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});

  const STORAGE_KEY = "physics_origin_settings_v1";

  const DEFAULT_SETTINGS = {
    lang: "zh-CN", // 'zh-CN' | 'en-US'
    theme: "obsidian", // 'obsidian' | 'blueprint'
    uiScale: "standard", // 'compact' | 'standard' | 'comfortable'
    maxHistoryFrames: 1800, // 600 | 1800 | 3600
    maxTrailLength: 320, // 120 | 320 | 720
    velScale: 0.22,
    forceScale: 0.045,
    precision: 3, // 2 | 3 | 4
    showGrid: true,
    snapToGrid: true,
    showVelocity: true,
    showForces: true,
    showTrails: true,
    showOscilloscope: true,
  };

  // All 8 Classical Physics Category Optgroups (exact order in index.html)
  const OPTGROUP_LABELS = [
    {
      zh: "一 · 几何光学、折射全反射与色散专题",
      en: "I · Geometrical Optics, Refraction & Dispersion",
    },
    {
      zh: "二 · 热学、气体动理论与统计物理专题",
      en: "II · Thermodynamics & Kinetic Theory of Gases",
    },
    {
      zh: "三 · 机械波、声学多普勒与相干干涉专题",
      en: "III · Mechanical Waves, Acoustics & Interference",
    },
    {
      zh: "四 · 有界电磁场、电磁感应与等离子体漂移",
      en: "IV · Bounded EM Fields, Induction & Plasma Drift",
    },
    {
      zh: "五 · 传送带、板块摩擦与流体空气动力学",
      en: "V · Conveyor Belts, Friction & Fluid Aerodynamics",
    },
    {
      zh: "六 · 动量守恒、变质量反冲、打击中心与碰撞",
      en: "VI · Momentum, Propulsion, Percussion & Collisions",
    },
    {
      zh: "七 · 曲线轨道、刚体机构、简正模与混沌振动",
      en: "VII · Curved Tracks, Mechanisms & Nonlinear Oscillations",
    },
    {
      zh: "八 · 天体万有引力、引力弹弓与非惯性参考系",
      en: "VIII · Celestial Gravitation, Slingshot & Rotating Frames",
    },
  ];

  // All 48 Canonical Preset Models
  const TEMPLATE_TITLES = {
    prism_dispersion: {
      zh: "牛顿三棱镜白光色散 · 柯西定律彩虹光谱分离",
      en: "Newton Prism White-Light Dispersion · Cauchy Spectrum",
    },
    lens_mirror_optics: {
      zh: "球面凹凸透镜组与凹面镜 · 平行光束聚焦成像",
      en: "Spherical Lenses & Concave Mirror · Beam Focusing",
    },
    total_internal_reflection: {
      zh: "斯涅尔全反射临界角与光导纤维波导传光",
      en: "Snell Critical Angle & Optical Fiber Waveguide (TIR)",
    },
    adiabatic_piston_gas: {
      zh: "绝热气缸活塞压缩气体 · 做功升温与能量守恒",
      en: "Adiabatic Piston Gas Compression · Work & Heating",
    },
    brownian_equipartition: {
      zh: "布朗运动随机游走 · 双组分气体能量均分定理",
      en: "Brownian Random Walk · Binary Gas Equipartition",
    },
    lennard_jones_crystal: {
      zh: "伦纳德-琼斯分子动力学 · 晶格热振动与撞击熔化",
      en: "Lennard-Jones Molecular Dynamics · Lattice & Melting",
    },
    string_standing_wave: {
      zh: "张紧弦横波传播 · 固定端反相反射与驻波本征模",
      en: "Tensioned String Transverse Wave · Standing Eigenmode",
    },
    wave_impedance_chain: {
      zh: "一维双介质声子链 · 波阻抗突变界面反射与透射",
      en: "Two-Medium Phonon Chain · Wave Impedance Junction",
    },
    doppler_mach_cone: {
      zh: "声学多普勒效应与超音速马赫锥激波包络",
      en: "Acoustic Doppler Shift & Supersonic Mach Cone (M=1.6)",
    },
    double_slit_interference: {
      zh: "双波源相干叠加 · 二维干涉条纹与节线双曲线",
      en: "Two-Source Coherent Wave Interference & Nodal Lines",
    },
    velocity_selector: {
      zh: "速度选择器与质谱仪 · 正交场选速与同位素分离",
      en: "Velocity Selector & Mass Spectrometer (Crossed E⊥B)",
    },
    cyclotron_accel: {
      zh: "劳伦斯回旋加速器 · 双D磁场与交变电场加速",
      en: "Lawrence Cyclotron · Dual Dees & RF Accelerating Gap",
    },
    capacitor_railgun: {
      zh: "电容器放电电磁轨道炮 · 静电能转化与收尾速度",
      en: "Capacitor-Discharge EM Railgun · Energy Conversion",
    },
    em_rail_single: {
      zh: "单导体棒切割磁感线 · 恒力牵引与收尾速度",
      en: "Single Conducting Rod on Rails · Terminal Velocity",
    },
    em_rail_double: {
      zh: "双导体棒切割磁感线 · 安培力耦合与动量守恒",
      en: "Double Conducting Rods · Ampere Coupling & Momentum",
    },
    exb_trochoid_drift: {
      zh: "正交电磁场摆线漂移与非均匀磁场梯度漂移 (∇B)",
      en: "Crossed E×B Cycloid Drift & ∇B Guiding-Center Drift",
    },
    rutherford_cyclotron: {
      zh: "卢瑟福库仑散射与有心静电场",
      en: "Rutherford Coulomb α-Scattering",
    },
    conveyor_horiz: {
      zh: "水平传送带模型 · 无初速滑上加速至共速与划痕",
      en: "Horizontal Conveyor Belt · Co-Speed & Slip Scratch Δs",
    },
    conveyor_incline: {
      zh: "倾斜传送带模型 · 斜向上输送与反向往复临界",
      en: "Inclined Conveyor Belt · Uphill Transport & Friction",
    },
    plank_block: {
      zh: "经典滑块-木板模型 · 相对滑行共速与动量守恒",
      en: "Block-on-Plank Slip · Momentum & Frictional Heat",
    },
    magnus_aerodynamics: {
      zh: "马格努斯效应弧线球 · 伯努利旋转升力对照",
      en: "Magnus Spin Lift · Backspin vs Neutral vs Topspin",
    },
    buoyancy_osc: {
      zh: "阿基米德静浮力 · 理想无损浮体简谐沉浮",
      en: "Archimedes Buoyancy · SHM Bobbing & Metacentric Stability",
    },
    workbench: {
      zh: "理想综合实验台 · 弹性碰撞与简谐弹簧",
      en: "Ideal Mechanics Workbench · Collisions & Harmonic Spring",
    },
    empty: {
      zh: "空白理想工程台 (自由建模 · 默认无损耗)",
      en: "Blank Ideal Workbench (Free Authoring · Lossless Default)",
    },
    elastic_momentum: {
      zh: "二维完全弹性斜碰与等质量正碰",
      en: "2D Elastic Oblique & Equal-Mass Head-On Collisions",
    },
    newtons_cradle: {
      zh: "五球牛顿摆 · 一维弹性动量波传递",
      en: "Five-Ball Newton's Cradle · Momentum Wave Transfer",
    },
    ballistic_pendulum: {
      zh: "子弹打木块冲击摆 · 完全非弹性俘获与摆升",
      en: "Ballistic Pendulum · Inelastic Capture & Swing Height",
    },
    center_of_percussion: {
      zh: "刚体复摆与打击中心 · 2/3L处零支反力冲击对照",
      en: "Center of Percussion · Zero Pivot Reaction at 2L/3",
    },
    rocket_propulsion: {
      zh: "齐奥尔科夫斯基反冲推进 · 多级喷射动量守恒",
      en: "Tsiolkovsky Multi-Stage Reaction Propulsion (P = 0)",
    },
    loop_coaster: {
      zh: "竖直圆环过山车 · 最高点临界速度 v=√(5gR)",
      en: "Vertical Loop Coaster · Critical Speed v = √(5gR)",
    },
    rope_vs_rod: {
      zh: "竖直圆周对比 · 轻绳最高点脱轨 vs 轻杆支撑",
      en: "Vertical Circle · Flexible Slack Rope vs Rigid Rod",
    },
    movable_bowl: {
      zh: "自由可动光滑半圆槽 · 水平动量与能量双守恒",
      en: "Freely Sliding Semicircular Bowl · Recoil & Energy",
    },
    dome_detach: {
      zh: "光滑凸半球面滑落 · cosθ=2/3 脱离临界角",
      en: "Frictionless Hemisphere Slide · Detachment at cosθ = 2/3",
    },
    incline_wedge: {
      zh: "自由可动光滑楔形劈 · 斜面反冲动量守恒",
      en: "Movable Frictionless Wedge · Horizontal Recoil",
    },
    projectile: {
      zh: "理想斜抛弹道 · 30°/45°/60° 等速率发射",
      en: "Ideal Projectile Trajectories · 30° / 45° / 60° Range",
    },
    coupled_modes: {
      zh: "双振子耦合振动 · 简正模拍频能量交替",
      en: "Coupled Oscillators · Normal Modes & Beat Exchange",
    },
    forced_resonance: {
      zh: "受迫简谐振动 · 正弦激励力共振放大",
      en: "Forced Harmonic Oscillation · Resonance Amplification",
    },
    double_pendulum: {
      zh: "拉格朗日双摆 · 非线性混沌与扭簧摆",
      en: "Lagrangian Double Pendulum · Chaos & Torsion Pendulum",
    },
    slider_crank: {
      zh: "曲柄滑块与齿轮啮合传动机构",
      en: "Slider-Crank & Meshing Gear Train Mechanism",
    },
    atwood: {
      zh: "阿特伍德定滑轮机与胡克弹簧振子",
      en: "Atwood Pulley Machine & Hookean Spring Oscillator",
    },
    incline_pulley: {
      zh: "斜面-定滑轮连接体系统",
      en: "Inclined Plane & Summit Pulley Coupled System",
    },
    linkage: {
      zh: "曲柄摇杆四连杆机构",
      en: "Crank-Rocker Four-Bar Linkage",
    },
    rolling_race: {
      zh: "转动惯量对照 · 滑块 vs 实心柱 vs 空心环",
      en: "Rotational Inertia Race · Block vs Cylinder vs Hoop",
    },
    kepler_orbit: {
      zh: "开普勒有心引力 · 椭圆轨道与角动量守恒",
      en: "Keplerian Central Gravity · Elliptical Orbit & Lz",
    },
    gravity_slingshot: {
      zh: "行星引力弹弓效应 · 木星借力加速飞掠",
      en: "Planetary Gravity Assist · Jupiter Slingshot Flyby",
    },
    lagrange_trojan: {
      zh: "限制性三体拉格朗日点 · L4等边三角特洛伊伴星",
      en: "Restricted 3-Body Lagrange L4 · Trojan Asteroid",
    },
    three_body_fig8: {
      zh: "三体问题 · 陈氏无穷八字周期编舞轨道",
      en: "Three-Body Problem · Chenciner-Montgomery Figure-8",
    },
    coriolis_frame: {
      zh: "旋转非惯性参考系 · 科里奥利偏转与傅科玫瑰",
      en: "Rotating Reference Frame · Coriolis & Foucault Rose",
    },
  };

  const MATERIAL_NAMES_EN = {
    ideal: "Ideal Lossless (e=1, μ=0)",
    ideal_brass: "Ideal Brass Weight (e=1, μ=0)",
    aluminum: "Anodized Aluminum",
    steel: "Precision Steel",
    brass: "Damped Brass",
    wood: "Hardwood Oak",
    rubber: "High-Bounce Rubber",
    ice: "Frictionless Ice",
    stone: "Granite Base",
  };

  // Phrase replacement dictionary for translating preset object/field/constraint names cleanly into English
  const SCENE_NAME_PHRASES = [
    ["重火石玻璃等边三棱镜", "Flint-Glass Equilateral Prism"],
    ["强色散", "High Dispersion"],
    ["光谱观测接收屏", "Spectrum Observation Screen"],
    ["红680nm → 紫410nm", "Red 680nm → Violet 410nm"],
    ["辅助镀银平面反射镜", "Silvered Flat Mirror"],
    ["准直太阳白光束 (7波长复合光)", "Collimated White Sunbeam (7λ)"],
    ["上光路：双凸球面会聚透镜", "Upper Path: Biconvex Converging Lens"],
    ["上光路焦后成像屏", "Upper Imaging Screen"],
    ["532nm 绿光平行准直光束", "532nm Green Collimated Beam"],
    ["下光路：双凹发散球面透镜", "Lower Path: Biconcave Diverging Lens"],
    ["右侧凹面球面反射镜", "Concave Spherical Mirror"],
    ["465nm 蓝光平行准直光束", "465nm Blue Collimated Beam"],
    ["高折射率光导波导芯层", "High-Index Optical Waveguide Core"],
    ["全反射传光", "TIR Guiding"],
    ["光纤耦合红光激光器", "Fiber-Coupled Red Laser"],
    ["半厚玻璃砖", "Glass Slab"],
    ["临界角", "Critical Angle"],
    ["扇形激光束 (展示折射→掠射临界→全反射)", "Laser Fan (Refraction → Grazing → TIR)"],
    ["绝热气缸底壁", "Adiabatic Cylinder Base"],
    ["绝热气缸左壁", "Adiabatic Left Wall"],
    ["绝热气缸右壁", "Adiabatic Right Wall"],
    ["绝热重活塞", "Heavy Adiabatic Piston"],
    ["重力压缩气体升温", "Adiabatic Compression"],
    ["无摩擦竖直气缸导轨", "Frictionless Vertical Guide"],
    ["气体分子_", "Gas Molecule_"],
    ["绝热容器下壁", "Adiabatic Bottom Wall"],
    ["绝热容器上壁", "Adiabatic Top Wall"],
    ["绝热容器左壁", "Adiabatic Left Wall"],
    ["绝热容器右壁", "Adiabatic Right Wall"],
    ["悬浮布朗花粉微粒", "Brownian Pollen Grain"],
    ["初静止→随机游走", "Rest → Random Walk"],
    ["重气体分子", "Heavy Gas"],
    ["轻气体分子", "Light Gas"],
    ["腔体下壁", "Chamber Bottom"],
    ["腔体上壁", "Chamber Top"],
    ["腔体左壁", "Chamber Left"],
    ["腔体右壁", "Chamber Right"],
    ["晶格原子_", "Crystal Atom_"],
    ["高能撞击团簇_", "Impactor Atom_"],
    ["驻波弦质点_", "Standing String Bead_"],
    ["驻波本征谐振激励", "Standing-Wave Eigenmode Driver"],
    ["横波导引_", "Transverse Guide_"],
    ["弦张力段_", "String Tension_"],
    ["右固定端锚点", "Right Fixed Anchor"],
    ["左边界弹性端", "Left Boundary Spring"],
    ["脉冲弦质点_", "Pulse String Bead_"],
    ["脉冲横波导引_", "Pulse Guide_"],
    ["脉冲左固定端", "Pulse Left Anchor"],
    ["脉冲右固定端", "Pulse Right Anchor"],
    ["脉冲张力段_", "Pulse Tension_"],
    ["重介质质点_", "Dense Medium Bead_"],
    ["轻介质质点_", "Light Medium Bead_"],
    ["介质横波导引_", "Medium Guide_"],
    ["耦合张力_", "Coupling Spring_"],
    ["左端锚点", "Left Anchor"],
    ["右端锚点", "Right Anchor"],
    ["亚音速多普勒波源", "Subsonic Doppler Source"],
    ["前密后疏", "Compressed Ahead"],
    ["超音速飞行波源", "Supersonic Source"],
    ["马赫锥", "Mach Cone"],
    ["相干波源", "Coherent Source"],
    ["电磁炮导轨匀强磁场室", "Railgun Magnetic Chamber"],
    ["电磁炮上导电轨", "Upper Conducting Rail"],
    ["电磁炮下导电轨", "Lower Conducting Rail"],
    ["电枢弹丸", "Armature Projectile"],
    ["无摩擦发射导轨约束", "Frictionless Launch Rail"],
    ["上室：正交电磁场 E×B 摆线漂移区", "Upper: Crossed E×B Cycloid Drift Zone"],
    ["初静止正离子 (标准旋轮线/摆线漂移", "Positive Ion from Rest (Cycloid Drift"],
    ["下室：非均匀磁场 ∇B 导心梯度漂移区", "Lower: Inhomogeneous ∇B Drift Zone"],
    ["回旋正离子 (强场曲率小·弱场曲率大 → ∇B漂移)", "Gyrating Ion (∇B Guiding-Center Drift)"],
    ["绿茵球场地面", "Pitch Ground"],
    ["下旋飘升球", "Backspin Lift Ball"],
    ["向上马格努斯升力", "Upward Magnus Lift"],
    ["无旋标准抛体球", "Non-Spinning Ball"],
    ["伽利略抛物线基准", "Galileo Parabola"],
    ["上旋急坠弧线球", "Topspin Diving Ball"],
    ["向下伯努利压降", "Downward Magnus Dip"],
    ["左自由刚杆：正中打击中心 (顶端瞬心零反冲!)", "Left Free Rod: Struck at 2L/3 (Zero Top Recoil!)"],
    ["左顶端瞬心见证球 (纹丝不动 v=0!)", "Left Witness Sphere (Remains Motionless v=0!)"],
    ["左撞击球 (精确击中打击中心 d≈2L/3)", "Left Striker (Hits Center of Percussion 2L/3)"],
    ["右自由刚杆：偏离打击中心 (顶端剧烈后坐反冲!)", "Right Free Rod: Off-Center Hit (Top Kicks Back!)"],
    ["右顶端反冲见证球 (被剧烈弹飞!)", "Right Witness Sphere (Kicked Violently!)"],
    ["右撞击球 (偏离打击中心击中底端)", "Right Striker (Off-Center Bottom Hit)"],
    ["主箭体载荷舱", "Main Rocket Payload"],
    ["反冲加速", "Reaction Thrust"],
    ["一级推进工质质量块", "Stage-1 Propellant Mass"],
    ["二级高速喷射工质", "Stage-2 High-Isp Propellant"],
    ["一级发动机推力", "Stage-1 Engine Thrust"],
    ["一级尾喷口反作用力", "Stage-1 Exhaust Reaction"],
    ["二级离子推力", "Stage-2 Ion Thrust"],
    ["二级高速羽流反冲", "Stage-2 Plume Reaction"],
    ["巨行星木星", "Planet Jupiter"],
    ["轨道速度", "Orbital Speed"],
    ["旅行者号探测器", "Voyager Spacecraft"],
    ["弹弓加速至", "Slingshot Boost to"],
    ["中心恒星", "Central Star"],
    ["主行星木星", "Primary Planet Jupiter"],
    ["L4 特洛伊小行星 (等边三角稳定点伴行)", "L4 Trojan Asteroid (Equilateral Libration)"],
    ["水平恒速传送带", "Horizontal Conveyor Belt"],
    ["右侧光滑接收台", "Smooth Receiving Platform"],
    ["无初速工件 A", "Workpiece A from Rest"],
    ["加速至共速", "Accelerates to Co-Speed"],
    ["反向滑入物块 B", "Reverse-Entry Block B"],
    ["折返", "Reversal"],
    ["倾斜上行传送带", "Inclined Uphill Conveyor"],
    ["底端轻放输送工件", "Bottom-Placed Workpiece"],
    ["理想无摩擦水平地面", "Frictionless Horizontal Floor"],
    ["理想光滑弹性地面", "Ideal Smooth Elastic Ground"],
    ["长木板 M", "Long Plank M"],
    ["初静止", "Initially at Rest"],
    ["滑块 m", "Slider Block m"],
    ["速度选择器", "Velocity Selector"],
    ["准直狭缝上挡板", "Upper Collimator Baffle"],
    ["狭缝下挡板 + 感光底片 (e=0 离子落点记录)", "Lower Baffle & Detector Plate (e=0)"],
    ["质谱偏转磁场室", "Mass Spectrometer Chamber"],
    ["轻同位素离子", "Light Isotope Ion"],
    ["重同位素离子", "Heavy Isotope Ion"],
    ["超速杂散粒子", "Fast Stray Ion"],
    ["被滤除", "Filtered Out"],
    ["左 D 形盒磁场", "Left Dee Magnetic Zone"],
    ["右 D 形盒磁场", "Right Dee Magnetic Zone"],
    ["高频交变加速缝", "RF AC Accelerating Gap"],
    ["回旋加速质子", "Cyclotron Proton"],
    ["螺旋扩轨加速", "Outward Spiral"],
    ["导轨匀强磁场区", "Rail Magnetic Field Zone"],
    ["平行金属上导轨", "Upper Parallel Rail"],
    ["平行金属下导轨", "Lower Parallel Rail"],
    ["切割磁感线导体棒", "Flux-Cutting Conducting Rod"],
    ["光滑导轨线性约束", "Frictionless Rail Guide"],
    ["宽域匀强磁场区", "Wide Uniform Magnetic Zone"],
    ["入射导体棒 1", "Incident Conducting Rod 1"],
    ["受感导体棒 2", "Induced Conducting Rod 2"],
    ["平行导轨", "Parallel Rail"],
    ["固定金原子核", "Fixed Gold Nucleus"],
    ["小瞄准距 α粒子", "Small-b α-Particle"],
    ["大角背散射", "Backscatter"],
    ["中瞄准距 α粒子", "Medium-b α-Particle"],
    ["大瞄准距 α粒子", "Large-b α-Particle"],
    ["微偏转", "Small Deflection"],
    ["左侧理想发射台", "Left Launch Platform"],
    ["右侧弹性挡墙", "Right Elastic Wall"],
    ["理想弹性发射球", "Elastic Launch Sphere"],
    ["理想光滑滑块", "Ideal Smooth Block"],
    ["理想光滑斜面", "Ideal Smooth Ramp"],
    ["斜面底端固定座", "Ramp Base Stopper"],
    ["斜面无阻尼弹簧振子", "Undamped Ramp Oscillator"],
    ["理想无损弹簧", "Ideal Lossless Spring"],
    ["正碰入射球", "Head-On Incident Sphere"],
    ["正碰静止球", "Head-On Target Sphere"],
    ["二维偏心入射球", "2D Off-Center Sphere"],
    ["自由刚性长梁", "Free Rigid Beam"],
    ["牛顿摆球", "Cradle Sphere"],
    ["悬索", "Suspension Cord"],
    ["冲击摆靶木块", "Ballistic Pendulum Block"],
    ["前悬绳", "Front Suspension"],
    ["后悬绳", "Rear Suspension"],
    ["高速弹丸", "High-Speed Bullet"],
    ["嵌入木块!", "Embeds on Hit!"],
    ["碰撞俘获固接", "Inelastic Impact Weld"],
    ["助跑水平光滑轨道", "Smooth Approach Track"],
    ["竖直圆环轨道", "Vertical Circular Loop"],
    ["过山车质点", "Coaster Particle"],
    ["左：轻绳小球", "Left: Flexible Rope Ball"],
    ["高处松弛脱轨!", "Goes Slack Near Top!"],
    ["单向柔索轻绳 (松弛不承压)", "Unilateral Rope (No Compression)"],
    ["右：轻杆小球", "Right: Rigid Rod Ball"],
    ["杆支撑整周圆周!", "Full 360° Support!"],
    ["双向刚性轻杆 (最高点可提供支持力)", "Rigid Massless Rod"],
    ["自由可动光滑半圆槽", "Movable Semicircular Bowl"],
    ["光滑水平桌面导轨", "Frictionless Table Guide"],
    ["槽内滑落小球", "Sliding Sphere in Bowl"],
    ["水平接收地面", "Horizontal Ground"],
    ["光滑固定凸半球面", "Fixed Smooth Hemisphere"],
    ["顶端静止释放质点 (在 cosθ=⅔ 处精确脱离!)", "Apex Particle (Detaches at cosθ = 2/3!)"],
    ["理想光滑水平导轨", "Smooth Horizontal Guide"],
    ["自由可动光滑劈块", "Movable Smooth Wedge"],
    ["下滑理想刚球", "Sliding Rigid Sphere"],
    ["理想发射质点", "Ideal Projectile"],
    ["最大射程", "Max Range"],
    ["左振子", "Left Oscillator"],
    ["初始激发", "Initially Displaced"],
    ["右振子", "Right Oscillator"],
    ["拍频共振接收", "Beat Receiver"],
    ["水平无损导轨", "Horizontal Lossless Guide"],
    ["左端主弹簧", "Left Main Spring"],
    ["弱耦合弹簧", "Weak Coupling Spring"],
    ["右端主弹簧", "Right Main Spring"],
    ["水平导轨", "Horizontal Guide"],
    ["固有弹簧", "Natural Spring"],
    ["共振受迫振子", "Resonant Driven Block"],
    ["离振对照振子", "Off-Resonance Block"],
    ["小齿轮轴", "Pinion Axle"],
    ["大齿轮轴", "Gear Wheel Axle"],
    ["啮合齿轮副", "Meshing Gear Pair"],
    ["往复活塞滑块", "Reciprocating Piston"],
    ["气缸直线导轨副", "Cylinder Slider Guide"],
    ["活塞连杆", "Connecting Rod"],
    ["重配重块", "Heavy Weight"],
    ["轻配重块", "Light Weight"],
    ["理想阿特伍德定滑轮组", "Ideal Atwood Pulley"],
    ["独立无损弹簧振子", "Independent Spring Oscillator"],
    ["理想胡克弹簧", "Ideal Hookean Spring"],
    ["光滑固定斜面", "Smooth Fixed Incline"],
    ["斜面滑块", "Incline Block"],
    ["竖直悬挂重物", "Hanging Weight"],
    ["斜面顶端定滑轮绳组", "Summit Pulley Rope"],
    ["光滑滑块", "Frictionless Block"],
    ["实心圆柱", "Solid Cylinder"],
    ["空心薄环", "Hollow Hoop"],
    ["水池底部基座", "Tank Floor"],
    ["轻质浮块 A (无损简谐沉浮)", "Light Float A (Lossless SHM)"],
    ["宽体浮船 B (演示浮心稳心恢复力矩扶正!)", "Wide Barge B (Metacentric Righting!)"],
    ["椭圆轨道内行星", "Elliptical Inner Planet"],
    ["近圆轨道外行星", "Near-Circular Outer Planet"],
    ["三体恒星", "Three-Body Star"],
    ["旋转参考系原点盘", "Rotating Frame Origin"],
    ["径向发射质点 A (向右科里奥利偏转)", "Radial Particle A (Coriolis Deflection)"],
    ["反向径向质点 B", "Opposite Radial Particle B"],
    ["傅科摆进动振子 (花瓣玫瑰轨)", "Foucault Precessing Oscillator"],
    ["中心各向同性恢复力弹簧", "Central Isotropic Spring"],
    ["铰链_", "Pin_"],
    ["刚杆_", "Rod_"],
    ["弹簧_", "Spring_"],
    ["定滑轮组_", "Pulley_"],
    ["滑轮组_", "Pulley_"],
    ["导轨副_", "Slider_"],
    ["固接焊缝_", "Weld_"],
    ["齿轮副_", "Gear_"],
    ["底端无初速货箱 (μk>tanθ 加速上送)", "Bottom Crate from Rest (μk > tanθ Uphill)"],
    ["理想光滑地面 (μ₁=0, 系统动量守恒)", "Frictionless Floor (μ₁=0, Momentum Conserved)"],
    ["上平行金属导轨", "Upper Parallel Metal Rail"],
    ["下平行金属导轨", "Lower Parallel Metal Rail"],
    ["无摩擦导轨约束", "Frictionless Rail Guide"],
    ["光滑上导轨", "Smooth Upper Rail"],
    ["光滑下导轨", "Smooth Lower Rail"],
    ["双杆共用匀强磁场", "Shared Uniform Magnetic Field"],
    ["理想光滑滑块", "Ideal Smooth Block"],
    ["摆球 #", "Pendulum Sphere #"],
    ["悬线 #", "Suspension Line #"],
    ["冲击摆沙箱木块 M", "Ballistic Sandbox Block M"],
    ["左悬绳", "Left Suspension Cord"],
    ["右悬绳", "Right Suspension Cord"],
    ["共振振子", "Resonant Oscillator"],
    ["非共振对照振子", "Off-Resonance Oscillator"],
    ["上摆锤", "Upper Bob"],
    ["下摆锤", "Lower Bob"],
    ["扭转弹簧谐振梁", "Torsion-Spring Beam"],
    ["第一刚杆", "Upper Rigid Rod"],
    ["第二刚杆", "Lower Rigid Rod"],
    ["中心扭簧轴承", "Center Torsion Pivot"],
    ["主动小齿轮", "Driving Pinion"],
    ["从动大齿轮", "Driven Gear Wheel"],
    ["理想弹性地面", "Ideal Elastic Ground"],
    ["斜面滑块 m", "Incline Block m"],
    ["斜面滑块", "Incline Slider Block"],
    ["曲柄-连杆铰链", "Crank-Coupler Pin"],
    ["连杆-摇杆铰链", "Coupler-Rocker Pin"],
    ["曲柄杆", "Crank Link"],
    ["摇杆", "Rocker Link"],
    ["连杆", "Coupler Link"],
    ["曲柄支座", "Crank Ground Pivot"],
    ["摇杆支座", "Rocker Ground Pivot"],
    ["光滑无摩擦导轨", "Frictionless Slide Track"],
    ["纯滚动实心柱导轨", "Pure-Rolling Cylinder Track"],
    ["纯滚动空心环导轨", "Pure-Rolling Hoop Track"],
  ].sort((a, b) => b[0].length - a[0].length);

  function translateEntityNameToEn(zhName) {
    let out = zhName;
    for (let i = 0; i < SCENE_NAME_PHRASES.length; i++) {
      const [zh, en] = SCENE_NAME_PHRASES[i];
      if (out.includes(zh)) {
        out = out.split(zh).join(en);
      }
    }
    return out;
  }

  class SettingsAndI18n {
    constructor() {
      this.settings = { ...DEFAULT_SETTINGS };
      this.load();
    }

    get lang() {
      return this.settings.lang;
    }

    isEn() {
      return this.settings.lang === "en-US";
    }

    L(zh, en) {
      return this.settings.lang === "en-US" ? en : zh;
    }

    materialName(matId, fallbackName) {
      if (this.isEn() && MATERIAL_NAMES_EN[matId]) {
        return MATERIAL_NAMES_EN[matId];
      }
      return fallbackName;
    }

    load() {
      try {
        const raw = localStorage.getItem(STORAGE_KEY);
        if (raw) {
          const parsed = JSON.parse(raw);
          this.settings = { ...DEFAULT_SETTINGS, ...parsed };
        }
      } catch (_) {
        this.settings = { ...DEFAULT_SETTINGS };
      }
    }

    save() {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(this.settings));
      } catch (_) {
        // ignore storage quota errors
      }
    }

    resetDefaults() {
      this.settings = { ...DEFAULT_SETTINGS };
      this.save();
    }

    translateWorldEntities(world) {
      if (!world) return;
      const toEn = this.isEn();
      const applyObj = (obj) => {
        if (!obj || typeof obj.name !== "string") return;
        if (obj._zhName === undefined) {
          obj._zhName = obj.name;
          obj._enName = translateEntityNameToEn(obj.name);
        } else if (!toEn && obj.name !== obj._enName) {
          // User edited name while in Chinese
          obj._zhName = obj.name;
          obj._enName = translateEntityNameToEn(obj.name);
        } else if (toEn && obj.name !== obj._zhName && obj.name !== obj._enName) {
          // User edited name while in English
          obj._enName = obj.name;
          obj._zhName = obj.name;
        }
        obj.name = toEn ? obj._enName : obj._zhName;
      };

      for (const b of world.bodies) {
        applyObj(b);
        if (b.forces) {
          for (const f of b.forces) applyObj(f);
        }
      }
      for (const fz of world.fields) applyObj(fz);
      for (const rs of world.raySources || []) applyObj(rs);
      for (const c of world.constraints) applyObj(c);
    }

    applyStaticDOM() {
      const en = this.isEn();
      document.documentElement.lang = en ? "en" : "zh-CN";

      // 1. UI Font scale density (drives CSS custom properties across all panels)
      const scale = ["compact", "standard", "comfortable"].includes(this.settings.uiScale)
        ? this.settings.uiScale
        : "standard";
      document.documentElement.setAttribute("data-ui-scale", scale);

      // 2. Translate all [data-i18n-zh] elements
      document.querySelectorAll("[data-i18n-zh]").forEach((el) => {
        el.textContent = en
          ? el.getAttribute("data-i18n-en")
          : el.getAttribute("data-i18n-zh");
      });

      // 3. Translate all [data-title-zh] tooltips
      document.querySelectorAll("[data-title-zh]").forEach((el) => {
        el.title = en
          ? el.getAttribute("data-title-en")
          : el.getAttribute("data-title-zh");
      });

      // 4. Translate 8 <optgroup> categories & 48 <option> items in #template-select
      const sel = document.getElementById("template-select");
      if (sel) {
        const groups = sel.querySelectorAll("optgroup");
        groups.forEach((grp, idx) => {
          if (OPTGROUP_LABELS[idx]) {
            grp.label = en ? OPTGROUP_LABELS[idx].en : OPTGROUP_LABELS[idx].zh;
          }
        });
        sel.querySelectorAll("option").forEach((opt) => {
          const entry = TEMPLATE_TITLES[opt.value];
          if (entry) {
            opt.textContent = en ? entry.en : entry.zh;
          }
        });
      }
    }
  }

  Physika.DEFAULT_SETTINGS = DEFAULT_SETTINGS;
  Physika.I18n = new SettingsAndI18n();
})();
