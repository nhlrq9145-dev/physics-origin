//! All 48 Canonical Classical Physics Model Templates across 8 Disciplines.

pub mod em_optics_thermo_astro;
pub mod mechanics;

use crate::body::{find_material, BodyType, ExternalForce, RigidBody, ShapeKind};
use crate::world::PhysicsWorld;

#[derive(Debug, Clone, Copy)]
pub struct ClassicalTemplateMeta {
    pub key: &'static str,
    pub category_idx: usize,
    pub zh_name: &'static str,
    pub en_name: &'static str,
}

pub const CATEGORY_NAMES: &[(&str, &str)] = &[
    ("几何光学与折射色散", "Geometrical Optics & Dispersion"),
    ("热力学与统计分子动力学", "Thermodynamics & Kinetic Theory"),
    ("机械波、驻波与干涉", "Waves, Acoustics & Interference"),
    ("有界电磁场与等离子体", "EM Fields, Induction & Plasma"),
    ("传送带、摩擦与流体力学", "Conveyors, Friction & Fluids"),
    ("动量守恒、推进与碰撞", "Momentum, Propulsion & Collisions"),
    ("曲面轨道、机构与共振", "Tracks, Mechanisms & Oscillations"),
    ("天体轨道与非惯性参考系", "Celestial & Non-Inertial Frames"),
];

pub const ALL_CLASSICAL_TEMPLATES: &[ClassicalTemplateMeta] = &[
    // 0: Optics (3)
    ClassicalTemplateMeta { key: "prism_dispersion", category_idx: 0, zh_name: "三棱镜白光色散 · 7波长柯西折射", en_name: "Prism White-Light Dispersion (7λ Cauchy)" },
    ClassicalTemplateMeta { key: "lens_mirror_optics", category_idx: 0, zh_name: "凸凹球面透镜聚焦与凹面镜反射", en_name: "Convex/Concave Lenses & Concave Mirror" },
    ClassicalTemplateMeta { key: "total_internal_reflection", category_idx: 0, zh_name: "光纤全反射波导与临界角扇形光束", en_name: "Fiber TIR Waveguide & Critical Angle Fan" },
    // 1: Thermo (3)
    ClassicalTemplateMeta { key: "adiabatic_piston_gas", category_idx: 1, zh_name: "绝热重活塞气体压缩升温 (PV^γ)", en_name: "Adiabatic Piston Gas Compression" },
    ClassicalTemplateMeta { key: "brownian_equipartition", category_idx: 1, zh_name: "布朗运动与双组分能均分定理", en_name: "Brownian Motion & Equipartition" },
    ClassicalTemplateMeta { key: "lennard_jones_crystal", category_idx: 1, zh_name: "兰纳-琼斯 12-6 分子晶体撞击", en_name: "Lennard-Jones 12-6 Crystal Impact" },
    // 2: Waves (4)
    ClassicalTemplateMeta { key: "string_standing_wave", category_idx: 2, zh_name: "弦线 n=3 驻波本征模与固定端倒相", en_name: "String n=3 Standing Wave & Pulse Flip" },
    ClassicalTemplateMeta { key: "wave_impedance_chain", category_idx: 2, zh_name: "异质弦波阻抗界面反射与透射", en_name: "Wave Impedance Reflection & Transmission" },
    ClassicalTemplateMeta { key: "doppler_mach_cone", category_idx: 2, zh_name: "亚音速多普勒效应与马赫 1.60 激波锥", en_name: "Doppler Effect & Mach 1.60 Shock Cone" },
    ClassicalTemplateMeta { key: "double_slit_interference", category_idx: 2, zh_name: "杨氏双缝相干波源干涉条纹场", en_name: "Young's Double-Slit Wave Interference" },
    // 3: EM (7)
    ClassicalTemplateMeta { key: "velocity_selector", category_idx: 3, zh_name: "速度选择器与质谱仪同位素分离", en_name: "Velocity Selector & Mass Spectrometer" },
    ClassicalTemplateMeta { key: "cyclotron_accel", category_idx: 3, zh_name: "劳伦斯回旋加速器 · 双D高频加速", en_name: "Lawrence Cyclotron RF Accelerator" },
    ClassicalTemplateMeta { key: "capacitor_railgun", category_idx: 3, zh_name: "电容储能电磁炮导轨加速", en_name: "Capacitor-Driven EM Railgun" },
    ClassicalTemplateMeta { key: "em_rail_single", category_idx: 3, zh_name: "单导体棒切割磁感线与收尾速度", en_name: "Single EM Rail & Terminal Velocity" },
    ClassicalTemplateMeta { key: "em_rail_double", category_idx: 3, zh_name: "双导体棒安培力耦合与动量守恒", en_name: "Double EM Rails Coupling & Momentum" },
    ClassicalTemplateMeta { key: "exb_trochoid_drift", category_idx: 3, zh_name: "正交 E×B 摆线漂移与 ∇B 梯度漂移", en_name: "E×B Cycloid & ∇B Plasma Drift" },
    ClassicalTemplateMeta { key: "rutherford_cyclotron", category_idx: 3, zh_name: "卢瑟福 α 粒子库仑背散射实验", en_name: "Rutherford Coulomb α-Scattering" },
    // 4: Conveyors & Fluids (5)
    ClassicalTemplateMeta { key: "conveyor_horiz", category_idx: 4, zh_name: "水平恒速传送带 · 共速划痕与折返", en_name: "Horizontal Conveyor Belt & Slip Trace" },
    ClassicalTemplateMeta { key: "conveyor_incline", category_idx: 4, zh_name: "24° 倾斜传送带上行加速共速", en_name: "24° Inclined Uphill Conveyor Belt" },
    ClassicalTemplateMeta { key: "plank_block", category_idx: 4, zh_name: "经典滑块-长木板动量守恒与生热", en_name: "Block-on-Plank Momentum & Friction Heat" },
    ClassicalTemplateMeta { key: "magnus_aerodynamics", category_idx: 4, zh_name: "马格努斯香蕉球 · 上下旋流体升力", en_name: "Magnus Aerodynamic Spin Lift" },
    ClassicalTemplateMeta { key: "buoyancy_osc", category_idx: 4, zh_name: "阿基米德简谐浮沉与稳心恢复力矩", en_name: "Archimedes Buoyancy & Metacentric Righting" },
    // 5: Momentum & Collisions (7)
    ClassicalTemplateMeta { key: "workbench", category_idx: 5, zh_name: "理想综合实验台 · 抛体弹性斜面振子", en_name: "Ideal Lossless Comprehensive Workbench" },
    ClassicalTemplateMeta { key: "empty", category_idx: 5, zh_name: "空白理想工程台 (自由搭建)", en_name: "Empty Ideal Workbench" },
    ClassicalTemplateMeta { key: "elastic_momentum", category_idx: 5, zh_name: "一维等质量正碰与二维偏心刚体碰撞", en_name: "1D Velocity Swap & 2D Eccentric Collision" },
    ClassicalTemplateMeta { key: "newtons_cradle", category_idx: 5, zh_name: "五球牛顿摆 · 一维弹性动量波传递", en_name: "5-Ball Newton's Cradle Momentum Wave" },
    ClassicalTemplateMeta { key: "ballistic_pendulum", category_idx: 5, zh_name: "子弹打木块冲击摆 · 完全非弹性俘获", en_name: "Ballistic Pendulum Inelastic Capture" },
    ClassicalTemplateMeta { key: "center_of_percussion", category_idx: 5, zh_name: "打击中心 (2L/3) 零反冲对照实验", en_name: "Center of Percussion (2L/3 Zero Recoil)" },
    ClassicalTemplateMeta { key: "rocket_propulsion", category_idx: 5, zh_name: "二级齐奥尔科夫斯基反冲火箭推进", en_name: "Two-Stage Tsiolkovsky Rocket Recoil" },
    // 6: Curved Tracks, Mechanisms & Oscillations (14)
    ClassicalTemplateMeta { key: "loop_coaster", category_idx: 6, zh_name: "竖直圆环过山车 · 临界速度 √5gR", en_name: "Vertical Loop Coaster (v₀ > √5gR)" },
    ClassicalTemplateMeta { key: "rope_vs_rod", category_idx: 6, zh_name: "竖直圆周对比 · 轻绳脱轨 vs 轻杆支撑", en_name: "Vertical Circle: Rope Slack vs Rod Support" },
    ClassicalTemplateMeta { key: "movable_bowl", category_idx: 6, zh_name: "自由可动光滑半圆槽水平动量守恒", en_name: "Movable Frictionless Hemispherical Bowl" },
    ClassicalTemplateMeta { key: "dome_detach", category_idx: 6, zh_name: "光滑半球面滑落 · cosθ=2/3 临界脱离", en_name: "Hemisphere Dome Detachment (cosθ=2/3)" },
    ClassicalTemplateMeta { key: "incline_wedge", category_idx: 6, zh_name: "自由可动斜面劈块反冲与动量守恒", en_name: "Movable Frictionless Wedge Recoil" },
    ClassicalTemplateMeta { key: "projectile", category_idx: 6, zh_name: "30°/45°/60° 理想抛体弹道与最大射程", en_name: "30°/45°/60° Ideal Projectile Trajectories" },
    ClassicalTemplateMeta { key: "coupled_modes", category_idx: 6, zh_name: "双振子弱耦合简正模与拍频能量传递", en_name: "Coupled Oscillators Normal Modes & Beats" },
    ClassicalTemplateMeta { key: "forced_resonance", category_idx: 6, zh_name: "受迫简谐共振线性增长 vs 非共振对照", en_name: "Forced Resonance Growth vs Off-Resonance" },
    ClassicalTemplateMeta { key: "double_pendulum", category_idx: 6, zh_name: "混沌双摆能量守恒与扭转弹簧谐振梁", en_name: "Chaotic Double Pendulum & Torsion Beam" },
    ClassicalTemplateMeta { key: "slider_crank", category_idx: 6, zh_name: "齿轮传动曲柄连杆往复活塞机构", en_name: "Geared Slider-Crank Piston Mechanism" },
    ClassicalTemplateMeta { key: "atwood", category_idx: 6, zh_name: "理想阿特伍德定滑轮组与胡克弹簧", en_name: "Ideal Atwood Pulley & Hookean Spring" },
    ClassicalTemplateMeta { key: "incline_pulley", category_idx: 6, zh_name: "30° 斜面定滑轮双物块连接体系统", en_name: "30° Incline Pulley Connected System" },
    ClassicalTemplateMeta { key: "linkage", category_idx: 6, zh_name: "四连杆曲柄摇杆闭环机构", en_name: "Four-Bar Crank-Rocker Linkage" },
    ClassicalTemplateMeta { key: "rolling_race", category_idx: 6, zh_name: "斜面竞速 · 滑块 vs 实心柱 vs 空心环", en_name: "Rolling Race: Block vs Cylinder vs Hoop" },
    // 7: Celestial & Non-Inertial (5)
    ClassicalTemplateMeta { key: "kepler_orbit", category_idx: 7, zh_name: "开普勒双行星 1/r² 万有引力轨道", en_name: "Kepler Two-Planet 1/r² Gravity Orbits" },
    ClassicalTemplateMeta { key: "gravity_slingshot", category_idx: 7, zh_name: "双曲线木星引力弹弓深空加速", en_name: "Hyperbolic Jupiter Gravity Slingshot" },
    ClassicalTemplateMeta { key: "lagrange_trojan", category_idx: 7, zh_name: "拉格朗日 L4 特洛伊小行星稳定伴行", en_name: "Lagrange L4 Trojan Routh Stability" },
    ClassicalTemplateMeta { key: "three_body_fig8", category_idx: 7, zh_name: "陈-蒙哥马利三体 8 字形周期编舞", en_name: "Chenciner-Montgomery Figure-8 3-Body" },
    ClassicalTemplateMeta { key: "coriolis_frame", category_idx: 7, zh_name: "旋转参考系科里奥利偏转与傅科摆", en_name: "Rotating Frame Coriolis & Foucault Pendulum" },
];

pub fn project_initial_manifold(world: &mut PhysicsWorld) {
    let holonomic: Vec<usize> = world
        .constraints
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_holonomic())
        .map(|(i, _)| i)
        .collect();
    let h = 1.0 / 14400.0;
    for &ci in &holonomic {
        world.constraints[ci].pre_step(&world.bodies, &world.body_index, h);
    }
    for _ in 0..80 {
        let mut md = 0.0_f64;
        for &ci in &holonomic {
            md = md.max(world.constraints[ci].solve_velocity(&mut world.bodies));
        }
        if md < 1e-14 {
            break;
        }
    }
}

pub(crate) fn make_body(
    name: &str,
    shape: ShapeKind,
    body_type: BodyType,
    x: f64,
    y: f64,
    mat: &str,
) -> RigidBody {
    let m = find_material(mat);
    let mut b = RigidBody {
        name: name.to_string(),
        shape,
        body_type,
        x,
        y,
        material: m.id.to_string(),
        density: m.density,
        mu_static: m.mu_static,
        mu_dynamic: m.mu_dynamic,
        restitution: m.restitution,
        color: m.color.to_string(),
        ..Default::default()
    };
    if shape == ShapeKind::Particle {
        b.radius = 0.16;
        b.lock_rotation = true;
    }
    b
}

pub(crate) fn with_mass(mut b: RigidBody, mass: f64) -> RigidBody {
    b.custom_mass = true;
    b.mass = mass;
    b
}

pub(crate) fn add_ext_force(b: &mut RigidBody, f: ExternalForce) {
    b.forces.push(f);
}

pub fn build_template(key: &str, world: &mut PhysicsWorld) -> Option<u64> {
    match key {
        // Mechanics, Conveyors, Fluids, Momentum, Tracks, Mechanisms
        "conveyor_horiz" => mechanics::conveyor_horiz(world),
        "conveyor_incline" => mechanics::conveyor_incline(world),
        "plank_block" => mechanics::plank_block(world),
        "workbench" => mechanics::workbench(world),
        "empty" => mechanics::empty(world),
        "elastic_momentum" => mechanics::elastic_momentum(world),
        "newtons_cradle" => mechanics::newtons_cradle(world),
        "ballistic_pendulum" => mechanics::ballistic_pendulum(world),
        "loop_coaster" => mechanics::loop_coaster(world),
        "rope_vs_rod" => mechanics::rope_vs_rod(world),
        "movable_bowl" => mechanics::movable_bowl(world),
        "dome_detach" => mechanics::dome_detach(world),
        "incline_wedge" => mechanics::incline_wedge(world),
        "projectile" => mechanics::projectile(world),
        "coupled_modes" => mechanics::coupled_modes(world),
        "forced_resonance" => mechanics::forced_resonance(world),
        "double_pendulum" => mechanics::double_pendulum(world),
        "slider_crank" => mechanics::slider_crank(world),
        "atwood" => mechanics::atwood(world),
        "incline_pulley" => mechanics::incline_pulley(world),
        "linkage" => mechanics::linkage(world),
        "rolling_race" => mechanics::rolling_race(world),
        "buoyancy_osc" => mechanics::buoyancy_osc(world),
        "magnus_aerodynamics" => mechanics::magnus_aerodynamics(world),
        "center_of_percussion" => mechanics::center_of_percussion(world),
        "rocket_propulsion" => mechanics::rocket_propulsion(world),
        // EM, Optics, Thermo, Waves, Celestial
        "velocity_selector" => em_optics_thermo_astro::velocity_selector(world),
        "cyclotron_accel" => em_optics_thermo_astro::cyclotron_accel(world),
        "capacitor_railgun" => em_optics_thermo_astro::capacitor_railgun(world),
        "em_rail_single" => em_optics_thermo_astro::em_rail_single(world),
        "em_rail_double" => em_optics_thermo_astro::em_rail_double(world),
        "exb_trochoid_drift" => em_optics_thermo_astro::exb_trochoid_drift(world),
        "rutherford_cyclotron" => em_optics_thermo_astro::rutherford_cyclotron(world),
        "kepler_orbit" => em_optics_thermo_astro::kepler_orbit(world),
        "gravity_slingshot" => em_optics_thermo_astro::gravity_slingshot(world),
        "lagrange_trojan" => em_optics_thermo_astro::lagrange_trojan(world),
        "three_body_fig8" => em_optics_thermo_astro::three_body_fig8(world),
        "coriolis_frame" => em_optics_thermo_astro::coriolis_frame(world),
        "prism_dispersion" => em_optics_thermo_astro::prism_dispersion(world),
        "lens_mirror_optics" => em_optics_thermo_astro::lens_mirror_optics(world),
        "total_internal_reflection" => em_optics_thermo_astro::total_internal_reflection(world),
        "adiabatic_piston_gas" => em_optics_thermo_astro::adiabatic_piston_gas(world),
        "brownian_equipartition" => em_optics_thermo_astro::brownian_equipartition(world),
        "lennard_jones_crystal" => em_optics_thermo_astro::lennard_jones_crystal(world),
        "string_standing_wave" => em_optics_thermo_astro::string_standing_wave(world),
        "wave_impedance_chain" => em_optics_thermo_astro::wave_impedance_chain(world),
        "doppler_mach_cone" => em_optics_thermo_astro::doppler_mach_cone(world),
        "double_slit_interference" => em_optics_thermo_astro::double_slit_interference(world),
        _ => mechanics::empty(world),
    }
}
