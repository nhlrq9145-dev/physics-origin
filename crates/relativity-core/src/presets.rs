//! All 23 Relativistic Templates (1 Blank Auto-Regime Sandbox + 22 Canonical SR, GR, Kerr, GW & FLRW Models).

use crate::body::{RelativisticBody, RelativisticPhoton};
use crate::world::RelativisticWorld;
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy)]
pub struct RelTemplateMeta {
    pub key: &'static str,
    pub category_idx: usize,
    pub zh_name: &'static str,
    pub en_name: &'static str,
}

pub const REL_CATEGORY_NAMES: &[(&str, &str)] = &[
    ("史瓦西广义相对论与黑洞时空", "Schwarzschild GR & Black Holes"),
    ("克尔旋转黑洞、引力波与极端强场", "Kerr Spin, Gravitational Waves & Extreme GR"),
    ("狭义相对论、光行差与高能物理", "Special Relativity, Aberration & High-Energy"),
    ("大尺度宇宙学、暴胀与终极命运", "Large-Scale FLRW Cosmology & Inflation"),
];

pub const ALL_REL_TEMPLATES: &[RelTemplateMeta] = &[
    // 0: Schwarzschild GR & Blank Sandbox (7)
    RelTemplateMeta { key: "rel_empty", category_idx: 0, zh_name: "空白相对论时空沙盒 (自由搭建 · 自动识别机制)", en_name: "Empty Relativity Sandbox (Auto-Regime)" },
    RelTemplateMeta { key: "schwarzschild_precession", category_idx: 0, zh_name: "史瓦西近日点进动玫瑰线 vs 牛顿椭圆", en_name: "Schwarzschild Perihelion Precession vs Newton" },
    RelTemplateMeta { key: "gravitational_lensing", category_idx: 0, zh_name: "黑洞引力透镜、光子球 1.5r_s 与阴影临界距", en_name: "Black Hole Lensing, Photon Sphere & Shadow" },
    RelTemplateMeta { key: "isco_black_hole", category_idx: 0, zh_name: "最内稳定圆轨 ISCO (3r_s) 与亚 ISCO 坠落", en_name: "ISCO (3r_s) Stability vs Sub-ISCO Plunge" },
    RelTemplateMeta { key: "gravitational_redshift", category_idx: 0, zh_name: "引力时间膨胀原子钟与引力红移光谱", en_name: "Gravitational Time Dilation & Redshift" },
    RelTemplateMeta { key: "shapiro_time_delay", category_idx: 0, zh_name: "夏皮罗引力时间延迟 · 坐标光速滞后检验", en_name: "Shapiro Time Delay (Fourth Test of GR)" },
    RelTemplateMeta { key: "tidal_spaghettification", category_idx: 0, zh_name: "黑洞洛希潮汐撕裂与恒星面条化", en_name: "Black Hole Tidal Spaghettification" },
    // 1: Kerr Spin & GW (5)
    RelTemplateMeta { key: "kerr_frame_dragging", category_idx: 1, zh_name: "克尔旋转黑洞 (a*=0.95) · 能层参考系拖拽", en_name: "Kerr Frame Dragging (a*=0.95) & Ergosphere" },
    RelTemplateMeta { key: "penrose_energy_extraction", category_idx: 1, zh_name: "彭罗斯能层能量提取 · 负能坠落与正能逃逸", en_name: "Penrose Ergosphere Energy Extraction" },
    RelTemplateMeta { key: "black_hole_slingshot_zoom_whirl", category_idx: 1, zh_name: "强场黑洞 Zoom-Whirl 同宿多圈涡旋轨道", en_name: "Strong-Field Homoclinic Zoom-Whirl Orbit" },
    RelTemplateMeta { key: "binary_inspiral_gw", category_idx: 1, zh_name: "双黑洞 2.5PN 引力波辐射旋进与啁啾并合", en_name: "Binary BH 2.5PN GW Inspiral & Chirp Merger" },
    RelTemplateMeta { key: "eccentric_gw_circularization", category_idx: 1, zh_name: "高偏心双黑洞 2.5PN 引力波轨道圆化", en_name: "Eccentric Binary BH 2.5PN GW Circularization" },
    // 2: Special Relativity (8)
    RelTemplateMeta { key: "twin_paradox_dilation", category_idx: 2, zh_name: "双生子佯谬 · β=0.866c 钟慢尺缩往返重逢", en_name: "Twin Paradox (β=0.866c, γ=2) Round-Trip" },
    RelTemplateMeta { key: "velocity_addition_beaming", category_idx: 2, zh_name: "爱因斯坦速度叠加 (0.8⊕0.8c) 与相对论聚束", en_name: "Velocity Addition & Relativistic Beaming" },
    RelTemplateMeta { key: "muon_atmospheric_decay", category_idx: 2, zh_name: "宇宙线 μ 子穿透大气层 · 固有时寿命延展", en_name: "Cosmic-Ray Muon Atmospheric Survival" },
    RelTemplateMeta { key: "relativistic_synchrotron", category_idx: 2, zh_name: "相对论同步加速器回旋半径 R=γmv/qB", en_name: "Relativistic Synchrotron (R_rel = γ R_cl)" },
    RelTemplateMeta { key: "relativistic_collider", category_idx: 2, zh_name: "相对论对撞机 · 张角<90° 与质能融合创生", en_name: "Relativistic Collider (<90° & Mass Creation)" },
    RelTemplateMeta { key: "compton_photon_scattering", category_idx: 2, zh_name: "康普顿 γ 光子-电子散射 (60°/90°/150°)", en_name: "Compton Photon-Electron Scattering" },
    RelTemplateMeta { key: "relativistic_harmonic_osc", category_idx: 2, zh_name: "相对论胡克弹簧振子 (|v|<c 锯齿速度)", en_name: "Relativistic Hookean Spring Oscillator" },
    RelTemplateMeta { key: "thomas_hyperbolic_rocket", category_idx: 2, zh_name: "1g 恒固有加速光子星舰 · 林德勒双曲线", en_name: "1g Constant Proper-Acceleration Rindler Ship" },
    // 3: FLRW Cosmology (3)
    RelTemplateMeta { key: "friedmann_cosmology", category_idx: 3, zh_name: "ΛCDM 平坦宇宙膨胀 · 哈勃定律与减速→加速", en_name: "Flat ΛCDM Expanding Universe (Hubble Law)" },
    RelTemplateMeta { key: "cosmology_big_crunch", category_idx: 3, zh_name: "闭合宇宙 (k=+1, Ωm=2.4) 折返与大挤压蓝移", en_name: "Closed Universe Turnaround & Big Crunch" },
    RelTemplateMeta { key: "cosmic_inflation_desitter", category_idx: 3, zh_name: "德西特真空暴胀指数膨胀 (q≡-1)", en_name: "de Sitter Exponential Vacuum Inflation" },
];

fn kerr_ur_mag(r: f64, m: f64, a: f64, e_spec: f64, l_spec: f64) -> f64 {
    let val = e_spec * e_spec
        - 1.0
        + 2.0 * m / r
        + (a * a * (e_spec * e_spec - 1.0) - l_spec * l_spec) / (r * r)
        + 2.0 * m * (l_spec - a * e_spec).powi(2) / (r * r * r);
    val.max(0.0).sqrt()
}

pub fn rel_empty(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "auto".into();
    world.c = 1.0;
    world.g_const = 1.0;
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 4.0;
    world.substeps = 36;
    world.scale_factor_a = 0.40;
    world.hubble_h0 = 0.070;
    world.omega_m = 0.30;
    world.omega_lambda = 0.70;
    world.omega_k = 0.0;
    world.hubble_h = world.hubble_h0 * (world.omega_m / 0.40_f64.powi(3) + world.omega_lambda).sqrt();
    world.a_dot = world.hubble_h * 0.40;
    world.capture_authored_state();
    None
}

// ==================== I. SCHWARZSCHILD GR ====================

pub fn schwarzschild_precession(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 38.0;
    world.substeps = 40;

    let r_s = 1.0;
    let gm = 0.5 * r_s;
    world.add_body(RelativisticBody {
        name: "史瓦西黑洞 (r_s = 2GM/c² = 1.0)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s,
        radius: r_s,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let r_p = 8.0_f64;
    let a_orb = 13.0_f64;
    let e_orb = (a_orb - r_p) / a_orb;
    let p_slr = a_orb * (1.0 - e_orb * e_orb);
    let l_orb = (gm * p_slr).sqrt();
    let u_phi0 = l_orb / r_p;

    let sid = world.add_body(RelativisticBody {
        name: "相对论进动恒星 S2 (Δφ = 6πGM / [c²a(1-e²)])".into(),
        role: "star".into(),
        x: r_p,
        y: 0.0,
        ux: 0.0,
        uy: u_phi0,
        rest_mass: 1.0,
        radius: 0.42,
        color: "#f5a623".into(),
        max_trail: 1200,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "牛顿闭合椭圆参照星 (Δφ = 0°)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        x: r_p,
        y: 0.0,
        vx: 0.0,
        vy: u_phi0,
        rest_mass: 1.0,
        radius: 0.30,
        color: "#38d9f5".into(),
        max_trail: 1200,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(sid)
}

pub fn gravitational_lensing(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 8.0;
    world.substeps = 36;

    let bh_id = world.add_body(RelativisticBody {
        name: "引力透镜黑洞 (视界 r_s=1, 光子球 1.5r_s, 阴影 b_c=2.598r_s)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s: 1.0,
        radius: 1.0,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let impacts = [
        (1.6, "#fb7185", "被视界俘获光子 (b=1.6 < 2.60 r_s)"),
        (2.45, "#fb7185", "亚临界坠落光子 (b=2.45 < 2.60 r_s)"),
        (2.62, "#fde047", "光子球掠射光子 (b=2.62 ≈ b_c)"),
        (3.4, "#f5a623", "强场引力偏折光子 (b=3.4 r_s)"),
        (5.0, "#38d9f5", "爱因斯坦透镜光子 (b=5.0 r_s)"),
        (8.0, "#60a5fa", "弱场爱因斯坦偏折 (b=8.0 r_s, α≈2r_s/b)"),
        (-2.62, "#fde047", "对称下侧光子球掠射 (b=-2.62 r_s)"),
        (-3.4, "#f5a623", "对称下侧强场偏折 (b=-3.4 r_s)"),
        (-5.0, "#38d9f5", "对称下侧引力透镜 (b=-5.0 r_s)"),
        (-8.0, "#60a5fa", "对称下侧弱场偏折 (b=-8.0 r_s)"),
    ];
    for (b_val, col, label) in impacts {
        world.add_photon(RelativisticPhoton {
            name: label.into(),
            x: -18.0,
            y: b_val,
            kx: 1.0,
            ky: 0.0,
            b_impact: b_val.abs(),
            wavelength_nm: 530.0,
            obs_wavelength_nm: 530.0,
            color: col.into(),
            max_trail: 1200,
            ..Default::default()
        });
    }

    world.capture_authored_state();
    Some(bh_id)
}

pub fn isco_black_hole(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 14.0;
    world.substeps = 40;

    let r_s = 1.0;
    let gm = 0.5 * r_s;
    world.add_body(RelativisticBody {
        name: "超大质量黑洞 (r_s=1, r_ph=1.5, ISCO=3.0 r_s)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s,
        radius: r_s,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let u_circ = |r: f64| (gm / (r - 1.5 * r_s)).sqrt();

    world.add_body(RelativisticBody {
        name: "外侧稳定圆轨探测器 (r=5.5 r_s > ISCO)".into(),
        role: "star".into(),
        x: 5.5,
        y: 0.0,
        ux: 0.0,
        uy: u_circ(5.5),
        rest_mass: 1.0,
        radius: 0.24,
        color: "#34d399".into(),
        max_trail: 900,
        ..Default::default()
    });

    let isco_id = world.add_body(RelativisticBody {
        name: "ISCO 最内稳定圆轨 (r = 3 r_s = 6M)".into(),
        role: "star".into(),
        x: 0.0,
        y: 3.0,
        ux: -u_circ(3.0),
        uy: 0.0,
        rest_mass: 1.0,
        radius: 0.24,
        color: "#f5a623".into(),
        max_trail: 900,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "亚 ISCO 坠落吸积体 (r=2.6 r_s < 3r_s → 坠入视界!)".into(),
        role: "particle".into(),
        x: -2.6,
        y: 0.0,
        ux: 0.0,
        uy: -u_circ(2.6) * 0.96,
        rest_mass: 1.0,
        radius: 0.22,
        color: "#fb7185".into(),
        max_trail: 900,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(isco_id)
}

pub fn gravitational_redshift(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 2.2;
    world.substeps = 24;

    world.add_body(RelativisticBody {
        name: "致密相对论星体 / 黑洞 (r_s = 1.0)".into(),
        role: "black_hole".into(),
        fixed: true,
        x: -4.5,
        y: 0.0,
        r_s: 1.0,
        radius: 1.0,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let c1_id = world.add_body(RelativisticBody {
        name: "近视界原子钟 A (r=1.35 r_s, dτ/dt=0.509)".into(),
        role: "clock".into(),
        fixed: true,
        x: -4.5 + 1.35,
        y: 0.0,
        radius: 0.28,
        color: "#fb7185".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "中场原子钟 B (r=2.50 r_s, dτ/dt=0.775)".into(),
        role: "clock".into(),
        fixed: true,
        x: -4.5 + 2.50,
        y: 0.0,
        radius: 0.28,
        color: "#f5a623".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "远场基准原子钟 C (r=8.50 r_s, dτ/dt=0.939)".into(),
        role: "clock".into(),
        fixed: true,
        x: -4.5 + 8.50,
        y: 0.0,
        radius: 0.28,
        color: "#38d9f5".into(),
        ..Default::default()
    });

    for (dy, label) in [
        (0.5_f64, "引力红移光子束 1 (420nm → 红移至 680nm+)"),
        (-0.5_f64, "引力红移光子束 2 (420nm → 红移)"),
    ] {
        let r_e = 1.35_f64.hypot(dy);
        world.add_photon(RelativisticPhoton {
            name: label.into(),
            x: -4.5 + 1.35,
            y: dy,
            kx: 1.0,
            ky: 0.0,
            emit_r: r_e,
            wavelength_nm: 420.0,
            obs_wavelength_nm: 420.0,
            color: "#60a5fa".into(),
            max_trail: 900,
            ..Default::default()
        });
    }

    world.capture_authored_state();
    Some(c1_id)
}

pub fn shapiro_time_delay(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 5.0;
    world.substeps = 36;

    let bh_id = world.add_body(RelativisticBody {
        name: "致密太阳/黑洞引力阱 (夏皮罗延迟 r_s=1.0)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s: 1.0,
        radius: 1.0,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "地球雷达发射站 (x = -16 r_s)".into(),
        role: "clock".into(),
        fixed: true,
        x: -16.0,
        y: 0.0,
        radius: 0.42,
        color: "#38d9f5".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "金星/深空雷达接收站 (x = +16 r_s)".into(),
        role: "star".into(),
        fixed: true,
        x: 16.0,
        y: 0.0,
        radius: 0.42,
        color: "#a855f7".into(),
        ..Default::default()
    });

    world.add_photon(RelativisticPhoton {
        name: "平直时空基准光脉冲 (v ≡ c, 无夏皮罗延迟)".into(),
        x: -16.0,
        y: 7.8,
        kx: 1.0,
        ky: 0.0,
        flat_reference: true,
        wavelength_nm: 470.0,
        obs_wavelength_nm: 470.0,
        color: "#38d9f5".into(),
        max_trail: 1000,
        ..Default::default()
    });
    world.add_photon(RelativisticPhoton {
        name: "中场引力延迟雷达波 (b = 5.5 r_s)".into(),
        x: -16.0,
        y: 5.5,
        kx: 1.0,
        ky: 0.0,
        shapiro_delay_active: true,
        b_impact: 5.5,
        wavelength_nm: 530.0,
        obs_wavelength_nm: 530.0,
        color: "#a855f7".into(),
        max_trail: 1000,
        ..Default::default()
    });
    world.add_photon(RelativisticPhoton {
        name: "强场掠射夏皮罗延迟波 (b = 3.2 r_s, 显著滞后!)".into(),
        x: -16.0,
        y: 3.2,
        kx: 1.0,
        ky: 0.0,
        shapiro_delay_active: true,
        b_impact: 3.2,
        wavelength_nm: 585.0,
        obs_wavelength_nm: 585.0,
        color: "#f5a623".into(),
        max_trail: 1000,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(bh_id)
}

pub fn tidal_spaghettification(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 12.0;
    world.substeps = 44;

    world.add_body(RelativisticBody {
        name: "潮汐撕裂黑洞 (r_s = 1.0, 洛希潮汐张量 ~ 2GM/r³)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s: 1.0,
        radius: 1.0,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let (cx, cy, r_star, ux0, uy0) = (9.0, 0.0, 0.65, -0.12, 0.24);
    let core_id = world.add_body(RelativisticBody {
        name: "恒星核心质元 (径向拉伸 · 横向挤压面条化)".into(),
        role: "star".into(),
        x: cx,
        y: cy,
        ux: ux0,
        uy: uy0,
        rest_mass: 1.0,
        radius: 0.16,
        color: "#fde047".into(),
        max_trail: 600,
        ..Default::default()
    });

    let n_ring = 16usize;
    for k in 0..n_ring {
        let ang = (k as f64 * TAU) / n_ring as f64;
        let col = if ang.cos() < -0.2 {
            "#fb7185"
        } else if ang.cos() > 0.2 {
            "#38d9f5"
        } else {
            "#f5a623"
        };
        world.add_body(RelativisticBody {
            name: format!("潮汐星体碎片_{}", k + 1),
            role: "particle".into(),
            x: cx + r_star * ang.cos(),
            y: cy + r_star * ang.sin(),
            ux: ux0,
            uy: uy0,
            rest_mass: 0.1,
            radius: 0.13,
            color: col.into(),
            max_trail: 450,
            ..Default::default()
        });
    }

    world.capture_authored_state();
    Some(core_id)
}

// ==================== II. KERR SPIN, GW & EXTREME GR ====================

pub fn kerr_frame_dragging(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_kerr".into();
    world.length_unit = "M".into();
    world.time_unit = "M/c".into();
    world.time_scale = 8.5;
    world.substeps = 40;

    let m = 1.0;
    let spin_a = 0.95;
    let a = spin_a * m;

    world.add_body(RelativisticBody {
        name: "克尔高速旋转黑洞 (a*=0.95, 视界 r₊=1.31M, 能层 2M)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s: 2.0 * m,
        spin_a,
        radius: 2.0 * m,
        rest_mass: m,
        color: "#a855f7".into(),
        ..Default::default()
    });

    let r_z = 4.6;
    let e_z = 0.98;
    let zamo_id = world.add_body(RelativisticBody {
        name: "零角动量 ZAMO 探测器 (L≡0 仍被参考系拖拽正向旋涡!)".into(),
        role: "star".into(),
        x: r_z,
        y: 0.0,
        rest_mass: 1.0,
        gr_energy: e_z,
        gr_ang_mom: 0.0,
        kerr_r: r_z,
        kerr_phi: 0.0,
        kerr_ur: -kerr_ur_mag(r_z, m, a, e_z, 0.0),
        radius: 0.24,
        color: "#38d9f5".into(),
        max_trail: 900,
        ..Default::default()
    });

    let r_pro = 5.2;
    let (e_pro, l_pro) = (0.940, 2.85);
    world.add_body(RelativisticBody {
        name: "顺行近视界稳定轨 (L=+2.85, 自旋大幅缩小 ISCO!)".into(),
        role: "star".into(),
        x: 0.0,
        y: r_pro,
        rest_mass: 1.0,
        gr_energy: e_pro,
        gr_ang_mom: l_pro,
        kerr_r: r_pro,
        kerr_phi: 0.5 * PI,
        kerr_ur: -kerr_ur_mag(r_pro, m, a, e_pro, l_pro),
        radius: 0.24,
        color: "#34d399".into(),
        max_trail: 1100,
        ..Default::default()
    });

    let r_ret = 5.2;
    let (e_ret, l_ret) = (1.00, -1.60);
    world.add_body(RelativisticBody {
        name: "逆行入能层探测器 (L=-1.60 → 进入 2M 能层被迫反转顺行!)".into(),
        role: "particle".into(),
        x: -r_ret,
        y: 0.0,
        rest_mass: 1.0,
        gr_energy: e_ret,
        gr_ang_mom: l_ret,
        kerr_r: r_ret,
        kerr_phi: PI,
        kerr_ur: -kerr_ur_mag(r_ret, m, a, e_ret, l_ret),
        radius: 0.22,
        color: "#fb7185".into(),
        max_trail: 900,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(zamo_id)
}

pub fn penrose_energy_extraction(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_kerr".into();
    world.length_unit = "M".into();
    world.time_unit = "M/c".into();
    world.time_scale = 12.5;
    world.substeps = 48;

    let m = 1.0;
    let spin_a = 0.99;
    let a = spin_a * m;

    world.add_body(RelativisticBody {
        name: "近极端克尔旋转黑洞 (a*=0.99, 视界 1.14M, 能层 2M)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s: 2.0 * m,
        spin_a,
        radius: 2.0 * m,
        rest_mass: m,
        color: "#a855f7".into(),
        ..Default::default()
    });

    let r0 = 6.0;
    let phi0 = -0.45_f64;
    let (e0, l0) = (1.0, 2.185);
    let pid = world.add_body(RelativisticBody {
        name: "彭罗斯能层母探测器 (E₀=1.0 → 裂变逃逸获能 E_B > E₀!)".into(),
        role: "starship".into(),
        x: r0 * phi0.cos(),
        y: r0 * phi0.sin(),
        rest_mass: 1.0,
        gr_energy: e0,
        gr_ang_mom: l0,
        kerr_r: r0,
        kerr_phi: phi0,
        kerr_ur: -kerr_ur_mag(r0, m, a, e0, l0),
        penrose_split_r: 1.30,
        radius: 0.28,
        color: "#f5a623".into(),
        max_trail: 1000,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(pid)
}

pub fn black_hole_slingshot_zoom_whirl(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_schwarzschild".into();
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 34.0;
    world.substeps = 48;

    let r_s = 1.0;
    let gm = 0.5 * r_s;
    world.add_body(RelativisticBody {
        name: "强场史瓦西黑洞 (r_s=1.0, 近视界 Zoom-Whirl 涡旋区)".into(),
        role: "black_hole".into(),
        fixed: true,
        r_s,
        radius: r_s,
        rest_mass: 0.5,
        color: "#f5a623".into(),
        ..Default::default()
    });

    let r_a = 11.5_f64;
    let r_u = 2.0 / (1.0 - 1.0 / r_a);
    let l_hom = ((gm * r_u * r_u) / (r_u - 1.5 * r_s)).sqrt();
    let u_phi0 = (l_hom * 1.0018) / r_a;

    let zw_id = world.add_body(RelativisticBody {
        name: "强场 Zoom-Whirl 涡旋恒星 (急坠→多圈狂旋→弹出!)".into(),
        role: "star".into(),
        x: r_a,
        y: 0.0,
        ux: 0.0,
        uy: u_phi0,
        rest_mass: 1.0,
        radius: 0.34,
        color: "#f5a623".into(),
        max_trail: 1600,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "同初态牛顿对照星 (仅平淡闭合椭圆 r_p=5.0 r_s)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        x: r_a,
        y: 0.0,
        vx: 0.0,
        vy: u_phi0,
        rest_mass: 1.0,
        radius: 0.24,
        color: "#38d9f5".into(),
        max_trail: 1200,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(zw_id)
}

pub fn binary_inspiral_gw(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_binary_gw".into();
    world.gw_strength = 1.0;
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 26.0;
    world.substeps = 36;

    let (m1, m2) = (0.5, 0.5);
    let big_m = m1 + m2;
    let r0 = 7.0;
    let v_rel = ((world.g_const * big_m) / (r0 - 3.0 * world.g_const * big_m / (world.c * world.c))).sqrt();

    let id1 = world.add_body(RelativisticBody {
        name: "旋进主黑洞 M₁ (GW 2.5PN 辐射衰减)".into(),
        role: "black_hole".into(),
        fixed: false,
        x: 0.5 * r0,
        y: 0.0,
        vx: 0.0,
        vy: 0.5 * v_rel,
        rest_mass: m1,
        r_s: 1.0,
        radius: 1.0,
        color: "#f5a623".into(),
        max_trail: 900,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "旋进伴黑洞 M₂ (引力波啁啾并合)".into(),
        role: "black_hole".into(),
        fixed: false,
        x: -0.5 * r0,
        y: 0.0,
        vx: 0.0,
        vy: -0.5 * v_rel,
        rest_mass: m2,
        r_s: 1.0,
        radius: 1.0,
        color: "#a855f7".into(),
        max_trail: 900,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(id1)
}

pub fn eccentric_gw_circularization(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "gr_binary_gw".into();
    world.gw_strength = 1.0;
    world.length_unit = "r_s".into();
    world.time_unit = "r_s/c".into();
    world.time_scale = 110.0;
    world.substeps = 64;

    let (m1, m2) = (0.5, 0.5);
    let big_m = m1 + m2;
    let r_a = 26.0;
    let v_rel = 0.77 * ((world.g_const * big_m) / r_a).sqrt();

    let id1 = world.add_body(RelativisticBody {
        name: "高偏心双黑洞 M₁ (e₀≈0.37 → 引力波圆化旋进)".into(),
        role: "black_hole".into(),
        fixed: false,
        x: 0.5 * r_a,
        y: 0.0,
        vx: 0.0,
        vy: 0.5 * v_rel,
        rest_mass: m1,
        r_s: 1.0,
        radius: 1.0,
        color: "#f5a623".into(),
        max_trail: 1400,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "高偏心双黑洞 M₂ (近心点引力波脉冲辐射)".into(),
        role: "black_hole".into(),
        fixed: false,
        x: -0.5 * r_a,
        y: 0.0,
        vx: 0.0,
        vy: -0.5 * v_rel,
        rest_mass: m2,
        r_s: 1.0,
        radius: 1.0,
        color: "#38d9f5".into(),
        max_trail: 1400,
        ..Default::default()
    });

    let l0 = r_a * v_rel;
    let e_orb0 = 0.5 * v_rel * v_rel - (world.g_const * big_m) / r_a - (world.g_const * big_m * l0 * l0) / r_a.powi(3);
    world.gw_eccentricity = (1.0 + (2.0 * e_orb0 * l0 * l0) / (world.g_const * big_m).powi(2)).max(0.0).sqrt();
    world.capture_authored_state();
    Some(id1)
}

// ==================== III. SPECIAL RELATIVITY ====================

pub fn twin_paradox_dilation(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "ly".into();
    world.time_unit = "yr".into();
    world.time_scale = 2.0;
    world.substeps = 24;

    let beta = 3.0_f64.sqrt() * 0.5;
    let dist_star = 10.0 * beta;

    world.add_body(RelativisticBody {
        name: "地球留守双生子 A (v = 0, τ_A = t)".into(),
        role: "clock".into(),
        fixed: true,
        x: 0.0,
        y: 1.6,
        radius: 0.42,
        color: "#38d9f5".into(),
        ..Default::default()
    });

    let ship_id = world.add_body(RelativisticBody {
        name: "星际飞船双生子 B (β=0.866c, γ=2.0, 尺缩 50%)".into(),
        role: "starship".into(),
        x: 0.0,
        y: -0.6,
        vx: beta,
        vy: 0.0,
        rest_mass: 1.0,
        radius: 0.55,
        turnaround_dist: dist_star,
        turnaround_origin: [0.0, -0.6],
        cruise_beta: beta,
        color: "#f5a623".into(),
        max_trail: 800,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "目标恒星系 (距地球 D = 8.66 光年)".into(),
        role: "star".into(),
        fixed: true,
        x: dist_star,
        y: -0.6,
        radius: 0.45,
        color: "#a855f7".into(),
        ..Default::default()
    });

    world.capture_authored_state();
    Some(ship_id)
}

pub fn velocity_addition_beaming(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "ly".into();
    world.time_unit = "yr".into();
    world.time_scale = 2.0;
    world.substeps = 24;

    let u_ship = 0.80;
    let v_rel_prime = 0.80;
    let v_einstein = (u_ship + v_rel_prime) / (1.0 + u_ship * v_rel_prime);

    world.add_body(RelativisticBody {
        name: "相对论母舰 (u = 0.80c)".into(),
        role: "starship".into(),
        x: -8.0,
        y: 3.8,
        vx: u_ship,
        rest_mass: 2.0,
        radius: 0.48,
        color: "#38d9f5".into(),
        max_trail: 600,
        ..Default::default()
    });

    let probe_id = world.add_body(RelativisticBody {
        name: "前射相对论探测艇 (0.8c ⊕ 0.8c = 0.9756c < c!)".into(),
        role: "starship".into(),
        x: -8.0,
        y: 2.4,
        vx: v_einstein,
        rest_mass: 0.5,
        radius: 0.42,
        color: "#f5a623".into(),
        max_trail: 600,
        ..Default::default()
    });

    world.add_photon(RelativisticPhoton {
        name: "光速不可逾越基准脉冲 (v ≡ 1.000c)".into(),
        x: -8.0,
        y: 1.1,
        kx: 1.0,
        ky: 0.0,
        wavelength_nm: 575.0,
        obs_wavelength_nm: 575.0,
        color: "#fde047".into(),
        max_trail: 600,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "伽利略叠加错误幽灵 (0.8+0.8 = 1.60c 违法超光速!)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        x: -8.0,
        y: -0.2,
        vx: u_ship + v_rel_prime,
        rest_mass: 0.5,
        radius: 0.26,
        color: "#fb7185".into(),
        max_trail: 600,
        ..Default::default()
    });

    let beta_b = 0.85_f64;
    let gamma_b = 1.0 / (1.0 - beta_b * beta_b).sqrt();
    world.add_body(RelativisticBody {
        name: "相对论探照灯发射舰 (β=0.85c, 各向同性光束前向聚束!)".into(),
        role: "starship".into(),
        x: -7.5,
        y: -3.8,
        vx: beta_b,
        rest_mass: 1.0,
        radius: 0.44,
        color: "#a855f7".into(),
        max_trail: 600,
        ..Default::default()
    });

    let n_rays = 12usize;
    for k in 0..n_rays {
        let th_p = (k as f64 * TAU) / n_rays as f64;
        let (sp, cp) = th_p.sin_cos();
        let denom = 1.0 + beta_b * cp;
        let cos_th = (cp + beta_b) / denom;
        let sin_th = sp / (gamma_b * denom);
        let doppler = gamma_b * denom;
        let wl = 540.0 / doppler;
        let col = if doppler > 1.25 {
            "#60a5fa"
        } else if doppler > 0.85 {
            "#fde047"
        } else {
            "#fb7185"
        };
        world.add_photon(RelativisticPhoton {
            name: format!("光行差聚束光子_{}", k + 1),
            x: -7.5,
            y: -3.8,
            kx: cos_th,
            ky: sin_th,
            energy: doppler,
            wavelength_nm: wl,
            obs_wavelength_nm: wl,
            color: col.into(),
            max_trail: 700,
            ..Default::default()
        });
    }

    world.capture_authored_state();
    Some(probe_id)
}

pub fn muon_atmospheric_decay(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "km".into();
    world.time_unit = "km/c".into();
    world.time_scale = 2.4;
    world.substeps = 30;

    let tau0 = 0.66;
    world.add_body(RelativisticBody {
        name: "海平面 μ子探测器基准桩 (海拔 y = 0 km)".into(),
        role: "clock".into(),
        fixed: true,
        radius: 0.30,
        color: "#34d399".into(),
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "牛顿无钟慢 μ子 (v=0.995c, γ≡1 → 仅飞 0.66km 衰变!)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        x: -4.5,
        y: 10.0,
        vy: -0.995,
        rest_mass: 0.1057,
        decay_tau0: tau0,
        radius: 0.24,
        color: "#fb7185".into(),
        max_trail: 600,
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "中能相对论 μ子 (β=0.990c, γ=7.1 → 存活 4.63km)".into(),
        role: "particle".into(),
        x: -1.5,
        y: 10.0,
        vy: -0.990,
        rest_mass: 0.1057,
        decay_tau0: tau0,
        radius: 0.26,
        color: "#f5a623".into(),
        max_trail: 600,
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "高能相对论 μ子 (β=0.995c, γ=10.0 → 存活 6.57km)".into(),
        role: "particle".into(),
        x: 1.5,
        y: 10.0,
        vy: -0.995,
        rest_mass: 0.1057,
        decay_tau0: tau0,
        radius: 0.28,
        color: "#38d9f5".into(),
        max_trail: 600,
        ..Default::default()
    });
    let uid = world.add_body(RelativisticBody {
        name: "超高能宇宙线 μ子 (β=0.9985c, γ=18.3 → 穿透 10km 抵海面!)".into(),
        role: "particle".into(),
        x: 4.5,
        y: 10.0,
        vy: -0.9985,
        rest_mass: 0.1057,
        decay_tau0: tau0,
        radius: 0.30,
        color: "#34d399".into(),
        max_trail: 600,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(uid)
}

pub fn relativistic_synchrotron(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.magnetic_bz = 0.35;
    world.length_unit = "km".into();
    world.time_unit = "km/c".into();
    world.time_scale = 8.0;
    world.substeps = 36;

    let beta = 3.0_f64.sqrt() * 0.5;
    let pid = world.add_body(RelativisticBody {
        name: "相对论质子 (β=0.866c, γ=2.0 → R_rel = 2·R_cl)".into(),
        role: "particle".into(),
        vx: beta,
        charge: 1.0,
        rest_mass: 1.0,
        radius: 0.28,
        color: "#f5a623".into(),
        max_trail: 1000,
        ..Default::default()
    });

    world.add_body(RelativisticBody {
        name: "经典牛顿参照质子 (γ≡1 → R_cl = mv/qB)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        vx: beta,
        charge: 1.0,
        rest_mass: 1.0,
        radius: 0.22,
        color: "#38d9f5".into(),
        max_trail: 1000,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(pid)
}

pub fn relativistic_collider(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "km".into();
    world.time_unit = "km/c".into();
    world.time_scale = 4.0;
    world.substeps = 40;

    let p_id = world.add_body(RelativisticBody {
        name: "上束：相对论入射质子 (β=0.80c, γ=5/3)".into(),
        role: "particle".into(),
        x: -5.5,
        y: 2.95,
        vx: 0.80,
        rest_mass: 1.0,
        radius: 0.40,
        collision_mode: "elastic".into(),
        color: "#f5a623".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "上束：静止等质量靶质子 (弹碰张角 θ₁+θ₂ < 90°!)".into(),
        role: "particle".into(),
        x: 0.0,
        y: 2.55,
        rest_mass: 1.0,
        radius: 0.40,
        collision_mode: "elastic".into(),
        color: "#38d9f5".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "下束：左对撞粒子 (β=+0.80c, m₀=1)".into(),
        role: "particle".into(),
        x: -5.5,
        y: -2.2,
        vx: 0.80,
        rest_mass: 1.0,
        radius: 0.40,
        collision_mode: "inelastic".into(),
        color: "#fb7185".into(),
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "下束：右对撞粒子 (β=-0.80c → 融合静质量 M=3.333)".into(),
        role: "particle".into(),
        x: 5.5,
        y: -2.2,
        vx: -0.80,
        rest_mass: 1.0,
        radius: 0.40,
        collision_mode: "inelastic".into(),
        color: "#a855f7".into(),
        ..Default::default()
    });

    world.capture_authored_state();
    Some(p_id)
}

pub fn compton_photon_scattering(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "pm".into();
    world.time_unit = "pm/c".into();
    world.time_scale = 2.6;
    world.substeps = 40;

    let lanes = [
        (3.8, 60.0, "#38d9f5", "上束：康普顿 60° 散射电子 (Eγ'=0.667mₑc²)", "上束：γ光子 (Eγ=1.0mₑc², θ=60°)"),
        (0.0, 90.0, "#f5a623", "中束：康普顿 90° 散射电子 (Eγ'=0.500mₑc²)", "中束：γ光子 (Eγ=1.0mₑc², θ=90°)"),
        (-3.8, 150.0, "#fb7185", "下束：康普顿 150° 背散射电子 (Eγ'=0.349mₑc²)", "下束：γ光子 (Eγ=1.0mₑc², θ=150°)"),
    ];
    let mut mid_id = None;
    for (y_lane, deg, col, el_name, ph_name) in lanes {
        let eid = world.add_body(RelativisticBody {
            name: el_name.into(),
            role: "electron".into(),
            x: 0.0,
            y: y_lane,
            rest_mass: 1.0,
            radius: 0.32,
            color: col.into(),
            max_trail: 700,
            ..Default::default()
        });
        if (deg - 90.0_f64).abs() < 0.1 {
            mid_id = Some(eid);
        }
        world.add_photon(RelativisticPhoton {
            name: ph_name.into(),
            x: -6.0,
            y: y_lane,
            kx: 1.0,
            ky: 0.0,
            energy: 1.0,
            wavelength_nm: 420.0,
            obs_wavelength_nm: 420.0,
            compton_scatter_deg: deg,
            color: "#60a5fa".into(),
            max_trail: 800,
            ..Default::default()
        });
    }

    world.capture_authored_state();
    mid_id
}

pub fn relativistic_harmonic_osc(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "km".into();
    world.time_unit = "km/c".into();
    world.time_scale = 2.6;
    world.substeps = 44;

    let k_sp = 1.5;
    let x0 = 3.0;
    let rid = world.add_body(RelativisticBody {
        name: "相对论胡克弹簧振子 (k=1.5, v_max=0.992c < c, T_rel > T_cl!)".into(),
        role: "particle".into(),
        x: x0,
        y: 2.2,
        rest_mass: 1.0,
        spring_k: k_sp,
        spring_ax: 0.0,
        spring_ay: 2.2,
        radius: 0.36,
        color: "#f5a623".into(),
        max_trail: 700,
        ..Default::default()
    });
    world.add_body(RelativisticBody {
        name: "经典牛顿弹簧参照振子 (v_max=3.67c 违法超光速, T_cl=5.13)".into(),
        role: "newton_ref".into(),
        newtonian_only: true,
        x: x0,
        y: -2.2,
        rest_mass: 1.0,
        spring_k: k_sp,
        spring_ax: 0.0,
        spring_ay: -2.2,
        radius: 0.30,
        color: "#38d9f5".into(),
        max_trail: 700,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(rid)
}

pub fn thomas_hyperbolic_rocket(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "sr_kinematics".into();
    world.length_unit = "ly".into();
    world.time_unit = "yr".into();
    world.time_scale = 1.6;
    world.substeps = 36;

    world.add_body(RelativisticBody {
        name: "林德勒事件视界参考桩 (x = -c²/α = -1.0 ly)".into(),
        role: "clock".into(),
        fixed: true,
        x: -1.0,
        y: 0.0,
        radius: 0.25,
        color: "#64748b".into(),
        ..Default::default()
    });

    let rid = world.add_body(RelativisticBody {
        name: "1g 恒固有加速光子星舰 (α=1.0 ly/yr², v→c 永不超光速)".into(),
        role: "starship".into(),
        x: 0.0,
        y: 0.8,
        proper_accel: 1.0,
        proper_accel_dir: [1.0, 0.0],
        rest_mass: 1.0,
        radius: 0.55,
        color: "#f5a623".into(),
        max_trail: 800,
        ..Default::default()
    });

    world.add_photon(RelativisticPhoton {
        name: "基准光锥脉冲 (v ≡ 1.000c)".into(),
        x: 0.0,
        y: -1.1,
        kx: 1.0,
        ky: 0.0,
        wavelength_nm: 575.0,
        obs_wavelength_nm: 575.0,
        color: "#fde047".into(),
        max_trail: 800,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(rid)
}

// ==================== IV. FLRW COSMOLOGY ====================

fn populate_flrw_galaxies(world: &mut RelativisticWorld) -> u64 {
    let a0 = world.scale_factor_a;
    let mw_id = world.add_body(RelativisticBody {
        name: "观测者银河系 (共动原点, z=0)".into(),
        role: "galaxy".into(),
        radius: 0.34,
        color: "#38d9f5".into(),
        ..Default::default()
    });

    let rings = [
        (5.0_f64, 6usize, "#60a5fa", "近邻星系团"),
        (11.0_f64, 10usize, "#f5a623", "中距星系"),
        (18.0_f64, 14usize, "#fb7185", "深空高红移星系"),
    ];
    let mut idx = 0usize;
    for (r_com, count, col, prefix) in rings {
        for k in 0..count {
            idx += 1;
            let ang = (k as f64 * TAU) / count as f64 + r_com * 0.17;
            let cx = r_com * ang.cos();
            let cy = r_com * ang.sin();
            world.add_body(RelativisticBody {
                name: format!("{prefix}_{idx}"),
                role: "galaxy".into(),
                x: a0 * cx,
                y: a0 * cy,
                comoving_x: cx,
                comoving_y: cy,
                radius: 0.24,
                color: col.into(),
                ..Default::default()
            });
        }
    }
    world.sync_cosmology(Some(false));
    mw_id
}

pub fn friedmann_cosmology(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "cosmology_flrw".into();
    world.length_unit = "Gpc".into();
    world.time_unit = "Gyr".into();
    world.scale_factor_a = 0.30;
    world.hubble_h0 = 0.070;
    world.omega_m = 0.30;
    world.omega_lambda = 0.70;
    world.time_scale = 2.0;
    world.substeps = 20;

    let mw = populate_flrw_galaxies(world);
    world.capture_authored_state();
    Some(mw)
}

pub fn cosmology_big_crunch(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "cosmology_flrw".into();
    world.length_unit = "Gpc".into();
    world.time_unit = "Gyr".into();
    world.scale_factor_a = 0.45;
    world.hubble_h0 = 0.140;
    world.omega_m = 2.40;
    world.omega_lambda = 0.0;
    world.time_scale = 3.0;
    world.substeps = 24;

    let mw = populate_flrw_galaxies(world);
    world.capture_authored_state();
    Some(mw)
}

pub fn cosmic_inflation_desitter(world: &mut RelativisticWorld) -> Option<u64> {
    world.clear();
    world.physics_mode = "cosmology_flrw".into();
    world.length_unit = "Gpc".into();
    world.time_unit = "Gyr".into();
    world.scale_factor_a = 0.18;
    world.hubble_h0 = 0.160;
    world.omega_m = 0.0;
    world.omega_lambda = 1.0;
    world.time_scale = 1.8;
    world.substeps = 24;

    let mw = populate_flrw_galaxies(world);
    world.capture_authored_state();
    Some(mw)
}

pub fn build_relativistic_template(key: &str, world: &mut RelativisticWorld) -> Option<u64> {
    match key {
        "rel_empty" => rel_empty(world),
        "schwarzschild_precession" => schwarzschild_precession(world),
        "gravitational_lensing" => gravitational_lensing(world),
        "isco_black_hole" => isco_black_hole(world),
        "gravitational_redshift" => gravitational_redshift(world),
        "shapiro_time_delay" => shapiro_time_delay(world),
        "tidal_spaghettification" => tidal_spaghettification(world),
        "kerr_frame_dragging" => kerr_frame_dragging(world),
        "penrose_energy_extraction" => penrose_energy_extraction(world),
        "black_hole_slingshot_zoom_whirl" => black_hole_slingshot_zoom_whirl(world),
        "binary_inspiral_gw" => binary_inspiral_gw(world),
        "eccentric_gw_circularization" => eccentric_gw_circularization(world),
        "twin_paradox_dilation" => twin_paradox_dilation(world),
        "velocity_addition_beaming" => velocity_addition_beaming(world),
        "muon_atmospheric_decay" => muon_atmospheric_decay(world),
        "relativistic_synchrotron" => relativistic_synchrotron(world),
        "relativistic_collider" => relativistic_collider(world),
        "compton_photon_scattering" => compton_photon_scattering(world),
        "relativistic_harmonic_osc" => relativistic_harmonic_osc(world),
        "thomas_hyperbolic_rocket" => thomas_hyperbolic_rocket(world),
        "friedmann_cosmology" => friedmann_cosmology(world),
        "cosmology_big_crunch" => cosmology_big_crunch(world),
        "cosmic_inflation_desitter" => cosmic_inflation_desitter(world),
        _ => rel_empty(world),
    }
}
