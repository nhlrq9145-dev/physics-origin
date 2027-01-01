//! 22 Electromagnetism, Geometrical Optics, Thermodynamics, Waves & Celestial Presets.

use super::{add_ext_force, make_body, with_mass};
use crate::body::{BodyType, ExternalForce, ShapeKind};
use crate::constraints::{Constraint, PrismaticJoint, SpringJoint};
use crate::fields::FieldZone;
use crate::optics::RaySource;
use crate::vec2::Vec2;
use crate::world::PhysicsWorld;
use std::f64::consts::{PI, TAU};

// ==================== ELECTROMAGNETISM & PLASMA ====================

pub fn velocity_selector(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let beam_y = 4.5;
    world.add_field(FieldZone {
        name: "速度选择器 (v=E/B=5m/s)".into(),
        shape: "rect".into(),
        x: -3.4,
        y: beam_y,
        width: 4.4,
        height: 3.0,
        bz: 1.5,
        ex: 0.0,
        ey: 7.5,
        ..Default::default()
    });

    let mut top_slit = make_body("准直狭缝上挡板", ShapeKind::Box, BodyType::Static, -0.7, beam_y + 1.45, "ideal");
    top_slit.width = 0.3;
    top_slit.height = 2.4;
    top_slit.restitution = 0.0;
    world.add_body(top_slit);

    let mut bot_slit = make_body("狭缝下挡板 + 感光底片 (e=0 离子落点记录)", ShapeKind::Box, BodyType::Static, -0.7, 0.95, "ideal");
    bot_slit.width = 0.3;
    bot_slit.height = 6.6;
    bot_slit.color = "#a78bfa".into();
    bot_slit.restitution = 0.0;
    bot_slit.mu_static = 0.8;
    bot_slit.mu_dynamic = 0.7;
    world.add_body(bot_slit);

    world.add_field(FieldZone {
        name: "质谱偏转磁场室".into(),
        shape: "rect".into(),
        x: 1.6,
        y: 1.5,
        width: 4.0,
        height: 7.4,
        bz: 2.5,
        ex: 0.0,
        ey: 0.0,
        ..Default::default()
    });

    let mut ion1 = with_mass(make_body("轻同位素离子 m₁=0.8kg (v=5.0)", ShapeKind::Particle, BodyType::Dynamic, -5.8, beam_y, "ideal"), 0.8);
    ion1.vx = 5.0;
    ion1.charge = 1.0;
    ion1.color = "#38d9f5".into();
    ion1.mu_static = 0.8;
    ion1.mu_dynamic = 0.7;
    let id1 = world.add_body(ion1);

    let mut ion2 = with_mass(make_body("重同位素离子 m₂=1.5kg (v=5.0)", ShapeKind::Particle, BodyType::Dynamic, -6.3, beam_y, "ideal"), 1.5);
    ion2.vx = 5.0;
    ion2.charge = 1.0;
    ion2.color = "#f5ae52".into();
    ion2.mu_static = 0.8;
    ion2.mu_dynamic = 0.7;
    world.add_body(ion2);

    let mut stray = with_mass(make_body("超速杂散粒子 (v=7.6 > E/B 被滤除)", ShapeKind::Particle, BodyType::Dynamic, -5.3, beam_y, "ideal"), 1.0);
    stray.vx = 7.6;
    stray.charge = 1.0;
    stray.color = "#fb7185".into();
    stray.restitution = 0.0;
    stray.mu_static = 0.8;
    stray.mu_dynamic = 0.7;
    world.add_body(stray);

    world.capture_authored_state();
    Some(id1)
}

pub fn cyclotron_accel(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let b_field = 3.0;
    let fc = b_field / TAU;
    let gap = 0.4;
    let dee_w = 4.0;
    let dee_h = 8.0;
    let cy = 2.4;

    world.add_field(FieldZone {
        name: "左 D 形盒磁场".into(),
        shape: "rect".into(),
        x: -(gap * 0.5 + dee_w * 0.5),
        y: cy,
        width: dee_w,
        height: dee_h,
        bz: b_field,
        ..Default::default()
    });
    world.add_field(FieldZone {
        name: "右 D 形盒磁场".into(),
        shape: "rect".into(),
        x: gap * 0.5 + dee_w * 0.5,
        y: cy,
        width: dee_w,
        height: dee_h,
        bz: b_field,
        ..Default::default()
    });
    world.add_field(FieldZone {
        name: "高频交变加速缝".into(),
        shape: "rect".into(),
        x: 0.0,
        y: cy,
        width: gap - 0.02,
        height: dee_h,
        ex: 16.0,
        ey: 0.0,
        bz: 0.0,
        waveform: "sine".into(),
        freq: (fc * 100000.0).round() / 100000.0,
        phase_deg: -40.0,
        ..Default::default()
    });

    let mut proton = with_mass(make_body("回旋加速质子 (+1C, 螺旋扩轨加速)", ShapeKind::Particle, BodyType::Dynamic, -gap * 0.5 + 0.02, 3.5, "ideal"), 1.0);
    proton.vx = 2.5;
    proton.charge = 1.0;
    proton.color = "#f5ae52".into();
    let pid = world.add_body(proton);

    world.capture_authored_state();
    Some(pid)
}

pub fn capacitor_railgun(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    world.add_field(FieldZone {
        name: "电磁炮导轨匀强磁场室".into(),
        shape: "rect".into(),
        x: 0.6,
        y: 2.4,
        width: 11.4,
        height: 3.2,
        bz: 2.0,
        ..Default::default()
    });

    let mut r_top = make_body("电磁炮上导电轨", ShapeKind::Box, BodyType::Static, 0.4, 3.4, "ideal");
    r_top.width = 12.2;
    r_top.height = 0.16;
    world.add_body(r_top);

    let mut r_bot = make_body("电磁炮下导电轨", ShapeKind::Box, BodyType::Static, 0.4, 1.4, "ideal");
    r_bot.width = 12.2;
    r_bot.height = 0.16;
    world.add_body(r_bot);

    let mut arm = with_mass(make_body("电枢弹丸 (C=0.4F, U₀=15V → vf=3.77m/s)", ShapeKind::Box, BodyType::Dynamic, -4.2, 2.4, "ideal"), 1.0);
    arm.width = 0.34;
    arm.height = 1.9;
    arm.color = "#38d9f5".into();
    arm.is_conductor = true;
    arm.conductor_length = 1.6;
    arm.resistance = 0.4;
    arm.circuit_group = 0;
    arm.capacitor_c = 0.4;
    arm.capacitor_voltage = 15.0;
    let arm_id = world.add_body(arm);

    world.add_constraint(Constraint::Prismatic(PrismaticJoint {
        name: "无摩擦发射导轨约束".into(),
        body_a_id: None,
        local_a: Vec2::new(0.0, 2.4),
        local_axis_a: Vec2::new(1.0, 0.0),
        body_b_id: Some(arm_id),
        local_b: Vec2::ZERO,
        lock_rotation: true,
        guide_length: 12.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(arm_id)
}

pub fn em_rail_single(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    world.add_field(FieldZone {
        name: "导轨匀强磁场区".into(),
        shape: "rect".into(),
        x: 0.5,
        y: 2.4,
        width: 13.0,
        height: 3.4,
        bz: 1.5,
        ..Default::default()
    });

    let mut r_top = make_body("上平行金属导轨", ShapeKind::Box, BodyType::Static, 0.0, 3.8, "ideal");
    r_top.width = 14.0;
    r_top.height = 0.16;
    world.add_body(r_top);

    let mut r_bot = make_body("下平行金属导轨", ShapeKind::Box, BodyType::Static, 0.0, 1.0, "ideal");
    r_bot.width = 14.0;
    r_bot.height = 0.16;
    world.add_body(r_bot);

    let mut rod = with_mass(make_body("切割磁感线导体棒 (vm=FR/B²L²=2m/s)", ShapeKind::Box, BodyType::Dynamic, -4.8, 2.4, "ideal_brass"), 2.0);
    rod.width = 0.28;
    rod.height = 2.55;
    rod.is_conductor = true;
    rod.conductor_length = 2.0;
    rod.resistance = 1.5;
    rod.circuit_group = 0;
    add_ext_force(&mut rod, ExternalForce {
        id: 1,
        name: "恒定外拉牵引力 F".into(),
        fx: 12.0,
        fy: 0.0,
        ..Default::default()
    });
    let rod_id = world.add_body(rod);

    world.add_constraint(Constraint::Prismatic(PrismaticJoint {
        name: "无摩擦导轨约束".into(),
        body_a_id: None,
        local_a: Vec2::new(0.0, 2.4),
        local_axis_a: Vec2::new(1.0, 0.0),
        body_b_id: Some(rod_id),
        local_b: Vec2::ZERO,
        guide_length: 13.5,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(rod_id)
}

pub fn em_rail_double(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    world.add_field(FieldZone {
        name: "双杆共用匀强磁场".into(),
        shape: "rect".into(),
        x: 0.0,
        y: 2.4,
        width: 14.5,
        height: 3.4,
        bz: 1.8,
        ..Default::default()
    });

    let mut r_top = make_body("光滑上导轨", ShapeKind::Box, BodyType::Static, 0.0, 3.8, "ideal");
    r_top.width = 15.0;
    r_top.height = 0.16;
    world.add_body(r_top);

    let mut r_bot = make_body("光滑下导轨", ShapeKind::Box, BodyType::Static, 0.0, 1.0, "ideal");
    r_bot.width = 15.0;
    r_bot.height = 0.16;
    world.add_body(r_bot);

    let mut rod1 = with_mass(make_body("入射导体棒 1 (m₁=2kg, v₀=6m/s)", ShapeKind::Box, BodyType::Dynamic, -5.2, 2.4, "ideal_brass"), 2.0);
    rod1.vx = 6.0;
    rod1.width = 0.28;
    rod1.height = 2.55;
    rod1.is_conductor = true;
    rod1.conductor_length = 2.0;
    rod1.resistance = 1.5;
    rod1.circuit_group = 1;
    let r1_id = world.add_body(rod1);

    let mut rod2 = with_mass(make_body("受感导体棒 2 (m₂=4kg, 初静止)", ShapeKind::Box, BodyType::Dynamic, -1.4, 2.4, "ideal"), 4.0);
    rod2.width = 0.32;
    rod2.height = 2.55;
    rod2.color = "#38d9f5".into();
    rod2.is_conductor = true;
    rod2.conductor_length = 2.0;
    rod2.resistance = 1.5;
    rod2.circuit_group = 1;
    let r2_id = world.add_body(rod2);

    for rid in [r1_id, r2_id] {
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: "平行导轨".into(),
            body_a_id: None,
            local_a: Vec2::new(0.0, 2.4),
            local_axis_a: Vec2::new(1.0, 0.0),
            body_b_id: Some(rid),
            local_b: Vec2::ZERO,
            guide_length: 14.5,
            ..Default::default()
        }));
    }

    world.capture_authored_state();
    Some(r1_id)
}

pub fn exb_trochoid_drift(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    world.add_field(FieldZone {
        name: "上室：正交电磁场 E×B 摆线漂移区".into(),
        shape: "rect".into(),
        x: 0.0,
        y: 4.1,
        width: 11.8,
        height: 2.6,
        bz: 2.0,
        ex: 0.0,
        ey: 3.6,
        ..Default::default()
    });

    let mut ion_c = with_mass(make_body("初静止正离子 (标准旋轮线/摆线漂移 vd=E/B)", ShapeKind::Particle, BodyType::Dynamic, -5.0, 3.3, "ideal"), 1.0);
    ion_c.charge = 1.0;
    ion_c.color = "#38d9f5".into();
    ion_c.max_trail = 600;
    let ic_id = world.add_body(ion_c);

    world.add_field(FieldZone {
        name: "下室：非均匀磁场 ∇B 导心梯度漂移区 (∂Bz/∂y=+0.9)".into(),
        shape: "rect".into(),
        x: 0.0,
        y: 1.0,
        width: 11.8,
        height: 2.6,
        bz: 2.1,
        grad_bx: 0.0,
        grad_by: 0.95,
        ..Default::default()
    });

    let mut ion_g = with_mass(make_body("回旋正离子 (强场曲率小·弱场曲率大 → ∇B漂移)", ShapeKind::Particle, BodyType::Dynamic, 3.2, 1.0, "ideal"), 1.0);
    ion_g.vy = 2.4;
    ion_g.charge = 1.0;
    ion_g.color = "#f5ae52".into();
    ion_g.max_trail = 600;
    world.add_body(ion_g);

    world.capture_authored_state();
    Some(ic_id)
}

pub fn rutherford_cyclotron(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.coulomb_enabled = true;
    world.k_coulomb = 24.0;

    let mut nuc = make_body("固定金原子核 +Q (+450 C)", ShapeKind::Circle, BodyType::Static, 0.0, 2.4, "ideal_brass");
    nuc.radius = 0.34;
    nuc.charge = 450.0;
    world.add_body(nuc);

    let impacts = [
        (0.28, "#fb7185", "小瞄准距 α粒子 b₁ (大角背散射)"),
        (0.95, "#f5ae52", "中瞄准距 α粒子 b₂"),
        (1.85, "#38d9f5", "大瞄准距 α粒子 b₃ (微偏转)"),
    ];
    let mut sel_id = None;
    for (idx, (b_imp, col, label)) in impacts.into_iter().enumerate() {
        let mut p = with_mass(make_body(label, ShapeKind::Particle, BodyType::Dynamic, -6.5, 2.4 + b_imp, "ideal"), 1.0);
        p.vx = 7.0;
        p.radius = 0.16;
        p.charge = 0.01;
        p.color = col.into();
        p.collision_group = -1;
        let id = world.add_body(p);
        if idx == 0 {
            sel_id = Some(id);
        }
    }

    world.capture_authored_state();
    sel_id
}

// ==================== CELESTIAL & NON-INERTIAL FRAMES ====================

pub fn kepler_orbit(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.n_body_gravity = true;
    world.g_const = 2.5;

    let mut sun = with_mass(make_body("中心恒星 M (80 kg)", ShapeKind::Circle, BodyType::Dynamic, 0.0, 2.2, "ideal_brass"), 80.0);
    sun.radius = 0.55;
    sun.vy = -(1.5 * 9.8 + 1.5 * -6.45) / 80.0;
    world.add_body(sun);

    let mut p1 = with_mass(make_body("椭圆轨道内行星 m₁", ShapeKind::Particle, BodyType::Dynamic, 2.6, 2.2, "ideal"), 1.5);
    p1.radius = 0.18;
    p1.vy = 9.8;
    p1.color = "#38d9f5".into();
    let p1_id = world.add_body(p1);

    let mut p2 = with_mass(make_body("近圆轨道外行星 m₂", ShapeKind::Particle, BodyType::Dynamic, -4.8, 2.2, "ideal"), 1.5);
    p2.radius = 0.2;
    p2.vy = -6.45;
    p2.color = "#fb7185".into();
    world.add_body(p2);

    world.capture_authored_state();
    Some(p1_id)
}

pub fn gravity_slingshot(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.n_body_gravity = true;
    world.g_const = 2.0;

    let mut jup = with_mass(make_body("巨行星木星 (M=45kg, 轨道速度 V=+3.8m/s)", ShapeKind::Circle, BodyType::Dynamic, -3.2, 2.4, "ideal"), 45.0);
    jup.vx = 3.8;
    jup.radius = 0.26;
    jup.color = "#f5ae52".into();
    world.add_body(jup);

    let mut probe = with_mass(make_body("旅行者号探测器 (v₀=3.28 → 弹弓加速至 vf≈7.5 m/s!)", ShapeKind::Particle, BodyType::Dynamic, 2.6, 0.3, "ideal"), 0.05);
    probe.vx = -2.0;
    probe.vy = 2.6;
    probe.radius = 0.12;
    probe.color = "#38d9f5".into();
    probe.max_trail = 700;
    let pid = world.add_body(probe);

    world.capture_authored_state();
    Some(pid)
}

pub fn lagrange_trojan(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.n_body_gravity = true;
    world.g_const = 8.0;

    let r = 4.2;
    let (m1, m2, m3) = (97.0, 2.8, 0.2);
    let m_tot = m1 + m2 + m3;
    let omega = ((world.g_const * m_tot) / (r * r * r)).sqrt();

    let p1 = (0.0, 0.0);
    let p2 = (r, 0.0);
    let p3 = (0.5 * r, 3.0_f64.sqrt() * 0.5 * r);

    let cm_x = (m1 * p1.0 + m2 * p2.0 + m3 * p3.0) / m_tot;
    let cm_y = (m1 * p1.1 + m2 * p2.1 + m3 * p3.1) / m_tot;
    let off_y = 2.4;

    let mut add_ast = |name: &str, p: (f64, f64), m: f64, rad: f64, col: &str, dv: f64| -> u64 {
        let rx = p.0 - cm_x;
        let ry = p.1 - cm_y;
        let shape = if rad > 0.25 { ShapeKind::Circle } else { ShapeKind::Particle };
        let mut b = with_mass(make_body(name, shape, BodyType::Dynamic, rx, ry + off_y, "ideal"), m);
        b.vx = -omega * ry + dv;
        b.vy = omega * rx;
        b.radius = rad;
        b.color = col.into();
        b.max_trail = 800;
        world.add_body(b)
    };

    add_ast("中心恒星 (m₁=97kg)", p1, m1, 0.52, "#f5ae52", 0.0);
    add_ast("主行星木星 (m₂=2.8kg, μ<0.0385)", p2, m2, 0.26, "#60a5fa", 0.0);
    let troj_id = add_ast("L4 特洛伊小行星 (等边三角稳定点伴行)", p3, m3, 0.15, "#34d399", 0.04);

    let mom = world.compute_momentum();
    world.bodies[0].vx -= mom.px / m1;
    world.bodies[0].vy -= mom.py / m1;

    world.capture_authored_state();
    Some(troj_id)
}

pub fn three_body_fig8(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.n_body_gravity = true;

    let s = 3.6;
    let m = 4.0;
    world.g_const = 9.0;
    let v_scale = ((world.g_const * m) / s).sqrt();
    let cy = 2.4;

    let x1 = 0.97000436 * s;
    let y1 = -0.24308753 * s;
    let vx3 = -0.93240737 * v_scale;
    let vy3 = -0.86473146 * v_scale;

    let mut s1 = with_mass(make_body("三体恒星 A", ShapeKind::Particle, BodyType::Dynamic, x1, cy + y1, "ideal"), m);
    s1.vx = -0.5 * vx3;
    s1.vy = -0.5 * vy3;
    s1.radius = 0.24;
    s1.color = "#f5ae52".into();
    let s1_id = world.add_body(s1);

    let mut s2 = with_mass(make_body("三体恒星 B", ShapeKind::Particle, BodyType::Dynamic, -x1, cy - y1, "ideal"), m);
    s2.vx = -0.5 * vx3;
    s2.vy = -0.5 * vy3;
    s2.radius = 0.24;
    s2.color = "#38d9f5".into();
    world.add_body(s2);

    let mut s3 = with_mass(make_body("三体恒星 C", ShapeKind::Particle, BodyType::Dynamic, 0.0, cy, "ideal"), m);
    s3.vx = vx3;
    s3.vy = vy3;
    s3.radius = 0.24;
    s3.color = "#fb7185".into();
    world.add_body(s3);

    world.capture_authored_state();
    Some(s1_id)
}

pub fn coriolis_frame(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.frame_omega = 1.15;

    let mut orig = make_body("旋转参考系原点盘", ShapeKind::Circle, BodyType::Static, 0.0, 0.0, "ideal");
    orig.radius = 0.25;
    world.add_body(orig);

    let mut pa = with_mass(make_body("径向发射质点 A (向右科里奥利偏转)", ShapeKind::Particle, BodyType::Dynamic, 0.0, 0.45, "ideal"), 2.0);
    pa.vy = 4.2;
    pa.radius = 0.17;
    pa.color = "#38d9f5".into();
    world.add_body(pa);

    let mut pb = with_mass(make_body("反向径向质点 B", ShapeKind::Particle, BodyType::Dynamic, 0.0, -0.45, "ideal"), 2.0);
    pb.vy = -4.2;
    pb.radius = 0.17;
    pb.color = "#f5ae52".into();
    world.add_body(pb);

    let mut foucault = with_mass(make_body("傅科摆进动振子 (花瓣玫瑰轨)", ShapeKind::Particle, BodyType::Dynamic, 3.2, 2.6, "ideal"), 2.0);
    foucault.radius = 0.2;
    foucault.color = "#fb7185".into();
    let f_id = world.add_body(foucault);

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "中心各向同性恢复力弹簧".into(),
        body_a_id: None,
        local_a: Vec2::new(0.0, 2.6),
        body_b_id: Some(f_id),
        local_b: Vec2::ZERO,
        rest_length: 0.05,
        stiffness: 26.0,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(f_id)
}

// ==================== GEOMETRICAL OPTICS ====================

pub fn prism_dispersion(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut prism = make_body("重火石玻璃等边三棱镜 (n₀=1.62, 强色散)", ShapeKind::Polygon, BodyType::Static, -1.35, 2.35, "ideal");
    prism.sides = 3;
    prism.radius = 2.45;
    prism.angle = PI;
    prism.optical_mode = "glass".into();
    prism.refractive_index = 1.62;
    prism.dispersion = 0.095;
    let pid = world.add_body(prism);

    let mut scr = make_body("光谱观测接收屏 (红680nm → 紫410nm)", ShapeKind::Box, BodyType::Static, 5.75, 0.75, "ideal");
    scr.width = 0.24;
    scr.height = 6.8;
    scr.angle = 0.12;
    scr.optical_mode = "absorber".into();
    scr.color = "#334155".into();
    world.add_body(scr);

    let mut mir = make_body("辅助镀银平面反射镜", ShapeKind::Box, BodyType::Static, -2.4, 5.15, "ideal");
    mir.width = 2.2;
    mir.height = 0.16;
    mir.angle = -0.22;
    mir.optical_mode = "mirror".into();
    world.add_body(mir);

    world.add_ray_source(RaySource {
        name: "准直太阳白光束 (7波长复合光)".into(),
        x: -6.0,
        y: 0.45,
        angle: 0.58,
        mode: "white".into(),
        max_bounces: 14,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(pid)
}

pub fn lens_mirror_optics(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut convex = make_body("上光路：双凸球面会聚透镜 (n=1.56, R=2.8m)", ShapeKind::Box, BodyType::Static, -1.8, 3.9, "ideal");
    convex.width = 0.68;
    convex.height = 2.5;
    convex.optical_mode = "glass".into();
    convex.refractive_index = 1.56;
    convex.dispersion = 0.0;
    convex.lens_type = "biconvex".into();
    convex.lens_radius = 2.8;
    let cid = world.add_body(convex);

    let mut scr = make_body("上光路焦后成像屏", ShapeKind::Box, BodyType::Static, 5.8, 3.9, "ideal");
    scr.width = 0.2;
    scr.height = 2.8;
    scr.optical_mode = "absorber".into();
    world.add_body(scr);

    world.add_ray_source(RaySource {
        name: "532nm 绿光平行准直光束".into(),
        x: -6.0,
        y: 3.9,
        angle: 0.0,
        mode: "parallel".into(),
        ray_count: 7,
        spread: 1.9,
        wavelength_nm: 532.0,
        ..Default::default()
    });

    let mut concave = make_body("下光路：双凹发散球面透镜 (n=1.56)", ShapeKind::Box, BodyType::Static, -2.4, 0.9, "ideal");
    concave.width = 0.5;
    concave.height = 2.1;
    concave.optical_mode = "glass".into();
    concave.refractive_index = 1.56;
    concave.dispersion = 0.0;
    concave.lens_type = "biconcave".into();
    concave.lens_radius = 2.6;
    world.add_body(concave);

    let mut mir = make_body("右侧凹面球面反射镜 (R=4.2m)", ShapeKind::Arc, BodyType::Static, 1.6, 0.9, "ideal");
    mir.radius = 4.2;
    mir.wall_thickness = 0.18;
    mir.arc_start = -0.36;
    mir.arc_sweep = 0.72;
    mir.optical_mode = "mirror".into();
    world.add_body(mir);

    world.add_ray_source(RaySource {
        name: "465nm 蓝光平行准直光束".into(),
        x: -6.0,
        y: 0.9,
        angle: 0.0,
        mode: "parallel".into(),
        ray_count: 5,
        spread: 1.1,
        wavelength_nm: 465.0,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(cid)
}

pub fn total_internal_reflection(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut guide = make_body("高折射率光导波导芯层 (n=1.68, 全反射传光)", ShapeKind::Box, BodyType::Static, 0.2, 4.15, "ideal");
    guide.width = 9.2;
    guide.height = 0.95;
    guide.angle = -0.05;
    guide.optical_mode = "glass".into();
    guide.refractive_index = 1.68;
    guide.dispersion = 0.0;
    let gid = world.add_body(guide);

    world.add_ray_source(RaySource {
        name: "光纤耦合红光激光器 (650nm)".into(),
        x: -5.8,
        y: 4.72,
        angle: -0.36,
        mode: "single".into(),
        wavelength_nm: 650.0,
        max_bounces: 24,
        ..Default::default()
    });

    let mut slab = make_body("半厚玻璃砖 (n=1.60, 临界角 θc=38.7°)", ShapeKind::Box, BodyType::Static, 0.0, 1.15, "ideal");
    slab.width = 7.4;
    slab.height = 1.8;
    slab.optical_mode = "glass".into();
    slab.refractive_index = 1.6;
    slab.dispersion = 0.0;
    world.add_body(slab);

    world.add_ray_source(RaySource {
        name: "扇形激光束 (展示折射→掠射临界→全反射)".into(),
        x: -2.2,
        y: 0.55,
        angle: 0.90,
        mode: "fan".into(),
        ray_count: 9,
        spread: 0.96,
        wavelength_nm: 490.0,
        max_bounces: 12,
        ..Default::default()
    });

    world.capture_authored_state();
    Some(gid)
}

// ==================== THERMODYNAMICS & MOLECULAR DYNAMICS ====================

pub fn adiabatic_piston_gas(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut bot = make_body("绝热气缸底壁", ShapeKind::Box, BodyType::Static, 0.0, -0.25, "ideal");
    bot.width = 5.6;
    bot.height = 0.5;
    world.add_body(bot);

    let mut lw = make_body("绝热气缸左壁", ShapeKind::Box, BodyType::Static, -2.55, 3.1, "ideal");
    lw.width = 0.5;
    lw.height = 6.8;
    world.add_body(lw);

    let mut rw = make_body("绝热气缸右壁", ShapeKind::Box, BodyType::Static, 2.55, 3.1, "ideal");
    rw.width = 0.5;
    rw.height = 6.8;
    world.add_body(rw);

    let mut pist = with_mass(make_body("绝热重活塞 (M=11kg, 重力压缩气体升温)", ShapeKind::Box, BodyType::Dynamic, 0.0, 5.1, "ideal"), 11.0);
    pist.width = 4.56;
    pist.height = 0.46;
    pist.color = "#f5ae52".into();
    let pid = world.add_body(pist);

    world.add_constraint(Constraint::Prismatic(PrismaticJoint {
        name: "无摩擦竖直气缸导轨".into(),
        body_a_id: None,
        local_a: Vec2::new(0.0, 3.0),
        local_axis_a: Vec2::new(0.0, 1.0),
        body_b_id: Some(pid),
        local_b: Vec2::ZERO,
        lock_rotation: true,
        guide_length: 6.4,
        ..Default::default()
    }));

    for r in 0..6 {
        for c in 0..6 {
            let idx = r * 6 + c;
            let ang = idx as f64 * 2.39996 + 0.4;
            let spd = 4.4 + (idx % 3) as f64 * 0.5;
            let mut mol = with_mass(
                make_body(
                    &format!("气体分子_{}", idx + 1),
                    ShapeKind::Particle,
                    BodyType::Dynamic,
                    -1.85 + c as f64 * 0.74 + (r % 2) as f64 * 0.12,
                    0.55 + r as f64 * 0.72,
                    "ideal",
                ),
                0.35,
            );
            mol.vx = ang.cos() * spd;
            mol.vy = ang.sin() * spd;
            mol.radius = 0.11;
            mol.color = if idx % 2 == 0 { "#38d9f5" } else { "#60a5fa" }.into();
            mol.max_trail = 0;
            world.add_body(mol);
        }
    }

    world.capture_authored_state();
    Some(pid)
}

pub fn brownian_equipartition(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let (cx, cy) = (0.0, 2.4);
    let (w, h) = (10.4, 6.4);
    for (name, x, y, bw, bh) in [
        ("绝热容器下壁", cx, cy - h * 0.5 - 0.2, w + 0.8, 0.4),
        ("绝热容器上壁", cx, cy + h * 0.5 + 0.2, w + 0.8, 0.4),
        ("绝热容器左壁", cx - w * 0.5 - 0.2, cy, 0.4, h),
        ("绝热容器右壁", cx + w * 0.5 + 0.2, cy, 0.4, h),
    ] {
        let mut wall = make_body(name, ShapeKind::Box, BodyType::Static, x, y, "ideal");
        wall.width = bw;
        wall.height = bh;
        world.add_body(wall);
    }

    let mut pollen = with_mass(make_body("悬浮布朗花粉微粒 (M=7.5kg, 初静止→随机游走)", ShapeKind::Circle, BodyType::Dynamic, 0.0, cy, "ideal"), 7.5);
    pollen.radius = 0.52;
    pollen.color = "#f5ae52".into();
    pollen.max_trail = 900;
    let pid = world.add_body(pollen);

    let mut idx = 0usize;
    for r in 0..5 {
        for c in 0..8 {
            let px = -4.3 + c as f64 * 1.23;
            let py = cy - 2.3 + r as f64 * 1.15;
            if px.hypot(py - cy) < 1.05 {
                continue;
            }
            idx += 1;
            let is_heavy = idx % 2 == 0;
            let ang = idx as f64 * 2.39996;
            let spd = if is_heavy { 3.8 } else { 2.2 };
            let label = if is_heavy {
                format!("重气体分子 Ar_{idx} (1.5kg)")
            } else {
                format!("轻气体分子 He_{idx} (0.3kg)")
            };
            let mut m = with_mass(make_body(&label, ShapeKind::Particle, BodyType::Dynamic, px, py, "ideal"), if is_heavy { 1.5 } else { 0.3 });
            m.vx = ang.cos() * spd;
            m.vy = ang.sin() * spd;
            m.radius = if is_heavy { 0.14 } else { 0.1 };
            m.color = if is_heavy { "#fb7185" } else { "#38d9f5" }.into();
            m.max_trail = 0;
            world.add_body(m);
        }
    }

    world.capture_authored_state();
    Some(pid)
}

pub fn lennard_jones_crystal(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;
    world.lj_enabled = true;
    world.lj_epsilon = 2.4;
    world.lj_sigma = 0.46;

    let cy = 2.4;
    for (name, x, y, bw, bh) in [
        ("腔体下壁", 0.0, cy - 3.4, 12.4, 0.4),
        ("腔体上壁", 0.0, cy + 3.4, 12.4, 0.4),
        ("腔体左壁", -6.0, cy, 0.4, 6.4),
        ("腔体右壁", 6.0, cy, 0.4, 6.4),
    ] {
        let mut wall = make_body(name, ShapeKind::Box, BodyType::Static, x, y, "ideal");
        wall.width = bw;
        wall.height = bh;
        world.add_body(wall);
    }

    let a = 2.0_f64.powf(1.0 / 6.0) * world.lj_sigma;
    let dy_row = (a * 3.0_f64.sqrt()) * 0.5;
    let mut center_id = None;
    let mut count = 0usize;

    for q in -2..=2_i32 {
        for p in -2..=2_i32 {
            if (p + q).abs() > 2 {
                continue;
            }
            count += 1;
            let x = 1.2 + (p as f64 + q as f64 * 0.5) * a;
            let y = cy + q as f64 * dy_row;
            let mut atom = with_mass(make_body(&format!("晶格原子_{count}"), ShapeKind::Particle, BodyType::Dynamic, x, y, "ideal"), 1.0);
            atom.radius = 0.14;
            atom.color = "#38d9f5".into();
            atom.max_trail = 45;
            let aid = world.add_body(atom);
            if p == 0 && q == 0 {
                center_id = Some(aid);
            }
        }
    }

    let imp_coords = [(0.0, 0.0), (-a * 0.866, a * 0.5), (-a * 0.866, -a * 0.5)];
    for (k, (dx, dy)) in imp_coords.into_iter().enumerate() {
        let mut imp = with_mass(
            make_body(&format!("高能撞击团簇_{}", k + 1), ShapeKind::Particle, BodyType::Dynamic, -3.6 + dx, cy + 0.08 + dy, "ideal"),
            1.0,
        );
        imp.vx = 3.6;
        imp.radius = 0.15;
        imp.color = "#f5ae52".into();
        imp.max_trail = 80;
        world.add_body(imp);
    }

    world.capture_authored_state();
    center_id
}

// ==================== MECHANICAL WAVES & INTERFERENCE ====================

pub fn string_standing_wave(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let n = 18usize;
    let x_start = -5.4;
    let dx = 0.6;
    let y_top = 3.6;
    let mut top_ids = Vec::with_capacity(n);

    for i in 0..n {
        let bx = x_start + i as f64 * dx;
        let mut b = with_mass(make_body(&format!("驻波弦质点_{}", i + 1), ShapeKind::Particle, BodyType::Dynamic, bx, y_top, "ideal"), 0.3);
        b.radius = 0.12;
        b.color = if i % 2 == 0 { "#38d9f5" } else { "#60a5fa" }.into();
        b.max_trail = 0;
        if i == 0 {
            add_ext_force(&mut b, ExternalForce {
                id: 1,
                name: "n=3 驻波本征谐振激励".into(),
                fx: 0.0,
                fy: 4.5,
                waveform: "sine".into(),
                freq: 0.8736,
                ..Default::default()
            });
        }
        let bid = world.add_body(b);
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: format!("横波导引_{}", i + 1),
            body_a_id: None,
            local_a: Vec2::new(bx, y_top),
            local_axis_a: Vec2::new(0.0, 1.0),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            lock_rotation: true,
            guide_length: 3.0,
            ..Default::default()
        }));
        top_ids.push(bid);
    }

    let k_str = 45.0;
    let r_len = 0.1;
    for i in 0..(n - 1) {
        world.add_constraint(Constraint::Spring(SpringJoint {
            name: format!("弦张力段_{}", i + 1),
            body_a_id: Some(top_ids[i]),
            body_b_id: Some(top_ids[i + 1]),
            rest_length: r_len,
            stiffness: k_str,
            damping: 0.0,
            ..Default::default()
        }));
    }
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "右固定端锚点".into(),
        body_a_id: Some(top_ids[n - 1]),
        body_b_id: None,
        local_b: Vec2::new(x_start + n as f64 * dx, y_top),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "左边界弹性端".into(),
        body_a_id: None,
        local_a: Vec2::new(x_start - dx, y_top),
        body_b_id: Some(top_ids[0]),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));

    let y_bot = 0.9;
    let mut bot_ids = Vec::with_capacity(n);
    for i in 0..n {
        let bx = x_start + i as f64 * dx;
        let u = (i as f64 - 3.5) / 1.8;
        let y_pulse = 1.05 * (-u * u).exp();
        let mut b = with_mass(make_body(&format!("脉冲弦质点_{}", i + 1), ShapeKind::Particle, BodyType::Dynamic, bx, y_bot + y_pulse, "ideal"), 0.3);
        b.radius = 0.12;
        b.color = "#f5ae52".into();
        b.max_trail = 0;
        let bid = world.add_body(b);
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: format!("脉冲横波导引_{}", i + 1),
            body_a_id: None,
            local_a: Vec2::new(bx, y_bot),
            local_axis_a: Vec2::new(0.0, 1.0),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            lock_rotation: true,
            guide_length: 3.0,
            ..Default::default()
        }));
        bot_ids.push(bid);
    }

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "脉冲左固定端".into(),
        body_a_id: None,
        local_a: Vec2::new(x_start - dx, y_bot),
        body_b_id: Some(bot_ids[0]),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));
    for i in 0..(n - 1) {
        world.add_constraint(Constraint::Spring(SpringJoint {
            name: format!("脉冲张力段_{}", i + 1),
            body_a_id: Some(bot_ids[i]),
            body_b_id: Some(bot_ids[i + 1]),
            rest_length: r_len,
            stiffness: k_str,
            damping: 0.0,
            ..Default::default()
        }));
    }
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "脉冲右固定端".into(),
        body_a_id: Some(bot_ids[n - 1]),
        body_b_id: None,
        local_b: Vec2::new(x_start + n as f64 * dx, y_bot),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(top_ids[4])
}

pub fn wave_impedance_chain(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let n = 22usize;
    let x_start = -5.75;
    let dx = 0.55;
    let cy = 2.4;
    let k_str = 55.0;
    let r_len = 0.08;
    let mut ids = Vec::with_capacity(n);

    for i in 0..n {
        let is_dense = i >= 11;
        let u = (i as f64 - 2.5) / 1.5;
        let vy_init = if i <= 6 { 4.8 * (-u * u).exp() } else { 0.0 };
        let bx = x_start + i as f64 * dx;
        let label = if is_dense {
            format!("重介质质点_{} (m₂=1.32kg)", i + 1)
        } else {
            format!("轻介质质点_{} (m₁=0.22kg)", i + 1)
        };
        let mut b = with_mass(make_body(&label, ShapeKind::Particle, BodyType::Dynamic, bx, cy, "ideal"), if is_dense { 1.32 } else { 0.22 });
        b.vy = vy_init;
        b.radius = if is_dense { 0.17 } else { 0.11 };
        b.color = if is_dense { "#f5ae52" } else { "#38d9f5" }.into();
        b.max_trail = 0;
        let bid = world.add_body(b);
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: format!("介质横波导引_{}", i + 1),
            body_a_id: None,
            local_a: Vec2::new(bx, cy),
            local_axis_a: Vec2::new(0.0, 1.0),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            lock_rotation: true,
            guide_length: 4.0,
            ..Default::default()
        }));
        ids.push(bid);
    }

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "左端锚点".into(),
        body_a_id: None,
        local_a: Vec2::new(x_start - dx, cy),
        body_b_id: Some(ids[0]),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));
    for i in 0..(n - 1) {
        world.add_constraint(Constraint::Spring(SpringJoint {
            name: format!("耦合张力_{}", i + 1),
            body_a_id: Some(ids[i]),
            body_b_id: Some(ids[i + 1]),
            rest_length: r_len,
            stiffness: k_str,
            damping: 0.0,
            ..Default::default()
        }));
    }
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "右端锚点".into(),
        body_a_id: Some(ids[n - 1]),
        body_b_id: None,
        local_b: Vec2::new(x_start + n as f64 * dx, cy),
        rest_length: r_len,
        stiffness: k_str,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(ids[10])
}

pub fn doppler_mach_cone(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut sub = with_mass(make_body("亚音速多普勒波源 (M=0.56, 前密后疏)", ShapeKind::Particle, BodyType::Dynamic, -4.8, 4.1, "ideal"), 1.0);
    sub.vx = 1.45;
    sub.radius = 0.18;
    sub.color = "#38d9f5".into();
    sub.wave_emitter = true;
    sub.wave_speed = 2.6;
    sub.wave_freq = 3.0;
    world.add_body(sub);

    let mut jet = with_mass(make_body("超音速飞行波源 (Mach 1.60, 马赫锥 μ=38.7°)", ShapeKind::Particle, BodyType::Dynamic, -6.0, 1.15, "ideal"), 1.0);
    jet.vx = 4.16;
    jet.radius = 0.2;
    jet.color = "#fb7185".into();
    jet.wave_emitter = true;
    jet.wave_speed = 2.6;
    jet.wave_freq = 4.2;
    let jid = world.add_body(jet);

    world.capture_authored_state();
    Some(jid)
}

pub fn double_slit_interference(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut s1 = make_body("相干波源 S₁ (f=2.2Hz, φ=0°)", ShapeKind::Particle, BodyType::Static, -2.8, 3.9, "ideal");
    s1.radius = 0.18;
    s1.color = "#38d9f5".into();
    s1.wave_emitter = true;
    s1.wave_speed = 2.8;
    s1.wave_freq = 2.2;
    s1.wave_phase_deg = 0.0;
    let s1_id = world.add_body(s1);

    let mut s2 = make_body("相干波源 S₂ (f=2.2Hz, φ=0°)", ShapeKind::Particle, BodyType::Static, -2.8, 0.9, "ideal");
    s2.radius = 0.18;
    s2.color = "#38d9f5".into();
    s2.wave_emitter = true;
    s2.wave_speed = 2.8;
    s2.wave_freq = 2.2;
    s2.wave_phase_deg = 0.0;
    world.add_body(s2);

    world.capture_authored_state();
    Some(s1_id)
}
