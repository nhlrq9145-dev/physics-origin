//! 26 Classical Mechanics, Conveyors, Fluids, Momentum, Curved Tracks & Mechanism Presets.

use super::{add_ext_force, make_body, project_initial_manifold, with_mass};
use crate::body::{BodyType, ExternalForce, ShapeKind};
use crate::constraints::{
    Constraint, DistanceJoint, GearJoint, PinJoint, PrismaticJoint, PulleyJoint, SpringJoint,
};
use crate::vec2::Vec2;
use crate::world::PhysicsWorld;
use std::f64::consts::{PI, TAU};

// ==================== CONVEYORS & BLOCK-ON-PLANK ====================

pub fn conveyor_horiz(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut conv = make_body("水平恒速传送带 (v=+4.0 m/s)", ShapeKind::Conveyor, BodyType::Static, -0.6, 1.4, "ideal");
    conv.width = 11.2;
    conv.height = 0.72;
    conv.belt_speed = 4.0;
    conv.mu_static = 0.50;
    conv.mu_dynamic = 0.40;
    conv.restitution = 0.0;
    world.add_body(conv);

    let mut recv = make_body("右侧光滑接收台 (μ=0)", ShapeKind::Box, BodyType::Static, 6.9, 1.56, "ideal");
    recv.width = 3.6;
    recv.height = 0.4;
    world.add_body(recv);

    let mut blk1 = with_mass(make_body("无初速工件 A (m=2kg, 加速至共速)", ShapeKind::Box, BodyType::Dynamic, -5.2, 2.08, "wood"), 2.0);
    blk1.width = 0.85;
    blk1.height = 0.64;
    blk1.color = "#38d9f5".into();
    blk1.mu_static = 0.50;
    blk1.mu_dynamic = 0.40;
    blk1.restitution = 0.0;
    let id1 = world.add_body(blk1);

    let mut blk2 = with_mass(make_body("反向滑入物块 B (vx=-3.2m/s 折返)", ShapeKind::Box, BodyType::Dynamic, 3.8, 2.08, "ideal_brass"), 2.0);
    blk2.width = 0.8;
    blk2.height = 0.64;
    blk2.vx = -3.2;
    blk2.mu_static = 0.50;
    blk2.mu_dynamic = 0.40;
    blk2.restitution = 0.0;
    world.add_body(blk2);

    world.capture_authored_state();
    Some(id1)
}

pub fn conveyor_incline(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let th = 24.0_f64.to_radians();
    let (uy, ux) = th.sin_cos();
    let (nx, ny) = (-uy, ux);

    let mut conv = make_body("24° 倾斜上行传送带 (v=+3.5 m/s)", ShapeKind::Conveyor, BodyType::Static, 0.0, 2.3, "ideal");
    conv.angle = th;
    conv.width = 11.5;
    conv.height = 0.72;
    conv.belt_speed = 3.5;
    conv.mu_static = 0.70;
    conv.mu_dynamic = 0.60;
    conv.restitution = 0.0;
    world.add_body(conv);

    let s_pos = -4.2;
    let surf = 0.36 + 0.32;
    let mut cargo = with_mass(
        make_body("底端无初速货箱 (μk>tanθ 加速上送)", ShapeKind::Box, BodyType::Dynamic, ux * s_pos + nx * surf, 2.3 + uy * s_pos + ny * surf, "ideal"),
        3.0,
    );
    cargo.angle = th;
    cargo.width = 0.9;
    cargo.height = 0.64;
    cargo.color = "#34d399".into();
    cargo.mu_static = 0.70;
    cargo.mu_dynamic = 0.60;
    cargo.restitution = 0.0;
    let cid = world.add_body(cargo);

    world.capture_authored_state();
    Some(cid)
}

pub fn plank_block(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("理想光滑地面 (μ₁=0, 系统动量守恒)", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 24.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let mut plank = with_mass(make_body("长木板 M (4.0 kg, 初静止)", ShapeKind::Box, BodyType::Dynamic, -1.5, 0.25, "ideal"), 4.0);
    plank.width = 7.6;
    plank.height = 0.5;
    plank.color = "#c98b5b".into();
    plank.mu_static = 0.45;
    plank.mu_dynamic = 0.35;
    plank.restitution = 0.0;
    world.add_body(plank);

    let mut slider = with_mass(make_body("滑块 m (2.0 kg, v₀=6.0 m/s)", ShapeKind::Box, BodyType::Dynamic, -4.6, 0.8, "ideal"), 2.0);
    slider.width = 0.8;
    slider.height = 0.6;
    slider.vx = 6.0;
    slider.color = "#38d9f5".into();
    slider.mu_static = 0.45;
    slider.mu_dynamic = 0.35;
    slider.restitution = 0.0;
    let sid = world.add_body(slider);

    world.capture_authored_state();
    Some(sid)
}

// ==================== CONSERVATION, CRADLE, BALLISTIC, PERCUSSION, ROCKET ====================

pub fn workbench(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("理想光滑弹性地面", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 18.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let mut plat = make_body("左侧理想发射台", ShapeKind::Box, BodyType::Static, -6.4, 0.9, "ideal");
    plat.width = 2.0;
    plat.height = 1.8;
    world.add_body(plat);

    let mut wall = make_body("右侧弹性挡墙", ShapeKind::Box, BodyType::Static, 8.8, 2.0, "ideal");
    wall.width = 0.4;
    wall.height = 4.8;
    world.add_body(wall);

    let mut proj = with_mass(make_body("理想弹性发射球 m₁", ShapeKind::Circle, BodyType::Dynamic, -6.4, 2.25, "ideal_brass"), 4.0);
    proj.radius = 0.36;
    proj.vx = 5.6;
    proj.vy = 4.8;
    let pid = world.add_body(proj);

    let mut m2 = with_mass(make_body("理想光滑滑块 m₂", ShapeKind::Box, BodyType::Dynamic, -1.4, 0.45, "ideal"), 4.0);
    m2.width = 1.0;
    m2.height = 0.9;
    m2.color = "#34d399".into();
    world.add_body(m2);

    let ramp_angle = 24.0_f64.to_radians();
    let (uy, ux) = ramp_angle.sin_cos();
    let (nx, ny) = (-uy, ux);
    let surf_offset = 0.22 + 0.32;

    let mut ramp = make_body("24° 理想光滑斜面", ShapeKind::Box, BodyType::Static, 4.2, 1.75, "ideal");
    ramp.angle = ramp_angle;
    ramp.width = 6.4;
    ramp.height = 0.44;
    world.add_body(ramp);

    let mut stopper = make_body(
        "斜面底端固定座",
        ShapeKind::Box,
        BodyType::Static,
        4.2 - ux * 2.75 + nx * surf_offset,
        1.75 - uy * 2.75 + ny * surf_offset,
        "ideal",
    );
    stopper.angle = ramp_angle;
    stopper.width = 0.36;
    stopper.height = 0.64;
    let stop_id = world.add_body(stopper);

    let mut slider = with_mass(
        make_body(
            "斜面无阻尼弹簧振子 m₃",
            ShapeKind::Box,
            BodyType::Dynamic,
            4.2 + ux * 1.65 + nx * surf_offset,
            1.75 + uy * 1.65 + ny * surf_offset,
            "ideal",
        ),
        3.5,
    );
    slider.angle = ramp_angle;
    slider.width = 0.95;
    slider.height = 0.64;
    let slider_id = world.add_body(slider);

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "理想无损弹簧 (c=0)".into(),
        body_a_id: Some(stop_id),
        local_a: Vec2::new(0.18, 0.0),
        body_b_id: Some(slider_id),
        local_b: Vec2::new(-0.475, 0.0),
        rest_length: 2.3,
        stiffness: 48.0,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(pid)
}

pub fn empty(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;
    let mut gnd = make_body("理想光滑弹性地面 (e=1, μ=0)", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 20.0;
    gnd.height = 0.8;
    world.add_body(gnd);
    world.capture_authored_state();
    None
}

pub fn elastic_momentum(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut a1 = with_mass(make_body("正碰入射球 A₁ (4kg, vx=5)", ShapeKind::Circle, BodyType::Dynamic, -4.5, 3.8, "ideal_brass"), 4.0);
    a1.radius = 0.42;
    a1.vx = 5.0;
    let a1_id = world.add_body(a1);

    let mut a2 = with_mass(make_body("正碰静止球 A₂ (4kg, v=0)", ShapeKind::Circle, BodyType::Dynamic, -0.5, 3.8, "ideal"), 4.0);
    a2.radius = 0.42;
    world.add_body(a2);

    let mut b1 = with_mass(make_body("二维偏心入射球 B₁ (3kg)", ShapeKind::Circle, BodyType::Dynamic, -4.5, 1.35, "ideal_brass"), 3.0);
    b1.radius = 0.4;
    b1.vx = 5.5;
    b1.vy = -0.4;
    b1.color = "#fb7185".into();
    world.add_body(b1);

    let mut b2 = with_mass(make_body("自由刚性长梁 B₂ (6kg)", ShapeKind::Box, BodyType::Dynamic, 0.2, 0.6, "ideal"), 6.0);
    b2.width = 0.7;
    b2.height = 2.4;
    b2.vx = -1.2;
    b2.vy = 0.2;
    b2.color = "#34d399".into();
    world.add_body(b2);

    world.capture_authored_state();
    Some(a1_id)
}

pub fn newtons_cradle(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let count = 5usize;
    let r = 0.42;
    let gap = 0.002;
    let len = 3.6;
    let top_y = 5.4;
    let mut first_id = None;

    for i in 0..count {
        let ax = (i as f64 - (count - 1) as f64 * 0.5) * (2.0 * r + gap);
        let (bx, by) = if i == 0 {
            let th = -0.68_f64;
            (ax + len * th.sin(), top_y - len * th.cos())
        } else {
            (ax, top_y - len)
        };
        let mat = if i == 0 || i == count - 1 { "ideal_brass" } else { "ideal" };
        let mut b = with_mass(make_body(&format!("摆球 #{}", i + 1), ShapeKind::Particle, BodyType::Dynamic, bx, by, mat), 2.0);
        b.radius = r;
        b.color = if i == 0 { "#e6b85c" } else if i == count - 1 { "#38d9f5" } else { "#8ab4f8" }.into();
        let bid = world.add_body(b);
        if i == 0 {
            first_id = Some(bid);
        }
        world.add_constraint(Constraint::Rod(DistanceJoint {
            name: format!("悬线 #{}", i + 1),
            body_a_id: None,
            local_a: Vec2::new(ax, top_y),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            length: len,
            ..Default::default()
        }));
    }

    world.capture_authored_state();
    first_id
}

pub fn ballistic_pendulum(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut blk = with_mass(make_body("冲击摆沙箱木块 M (4.5 kg)", ShapeKind::Box, BodyType::Dynamic, 0.0, 1.6, "ideal"), 4.5);
    blk.width = 1.2;
    blk.height = 0.9;
    blk.color = "#c98b5b".into();
    let blk_id = world.add_body(blk);

    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "左悬绳 L=3.6m".into(),
        body_a_id: None,
        local_a: Vec2::new(-0.45, 5.2),
        body_b_id: Some(blk_id),
        local_b: Vec2::new(-0.45, 0.45),
        length: 3.15,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "右悬绳 L=3.6m".into(),
        body_a_id: None,
        local_a: Vec2::new(0.45, 5.2),
        body_b_id: Some(blk_id),
        local_b: Vec2::new(0.45, 0.45),
        length: 3.15,
        ..Default::default()
    }));

    let mut bullet = with_mass(make_body("高速弹丸 m=0.5kg (嵌入木块!)", ShapeKind::Particle, BodyType::Dynamic, -5.5, 1.6, "ideal"), 0.5);
    bullet.vx = 26.0;
    bullet.vy = 0.95;
    bullet.radius = 0.14;
    bullet.color = "#f5ae52".into();
    bullet.stick_on_hit = true;
    let bid = world.add_body(bullet);

    world.capture_authored_state();
    Some(bid)
}

pub fn center_of_percussion(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let l = 3.6;
    let w_rod = 0.28;
    let d_cp = (l * l / 3.0 + (w_rod * w_rod) / 12.0) / (l * 0.5);

    let mut rl = with_mass(make_body("左自由刚杆：正中打击中心 (顶端瞬心零反冲!)", ShapeKind::Box, BodyType::Dynamic, -2.5, 2.4, "ideal"), 3.0);
    rl.width = w_rod;
    rl.height = l;
    rl.color = "#34d399".into();
    let rl_id = world.add_body(rl);

    let mut wl = with_mass(make_body("左顶端瞬心见证球 (纹丝不动 v=0!)", ShapeKind::Particle, BodyType::Dynamic, -2.5 - w_rod * 0.5 - 0.165, 2.4 + l * 0.5 - 0.05, "ideal"), 0.5);
    wl.radius = 0.16;
    wl.color = "#34d399".into();
    world.add_body(wl);

    let mut bl = with_mass(make_body("左撞击球 (精确击中打击中心 d≈2L/3)", ShapeKind::Circle, BodyType::Dynamic, -4.2, 2.4 + l * 0.5 - d_cp, "ideal"), 1.0);
    bl.radius = 0.22;
    bl.vx = 5.5;
    bl.color = "#38d9f5".into();
    world.add_body(bl);

    let mut rr = with_mass(make_body("右自由刚杆：偏离打击中心 (顶端剧烈后坐反冲!)", ShapeKind::Box, BodyType::Dynamic, 2.7, 2.4, "ideal"), 3.0);
    rr.width = w_rod;
    rr.height = l;
    rr.color = "#f5ae52".into();
    world.add_body(rr);

    let mut wr = with_mass(make_body("右顶端反冲见证球 (被剧烈弹飞!)", ShapeKind::Particle, BodyType::Dynamic, 2.7 - w_rod * 0.5 - 0.165, 2.4 + l * 0.5 - 0.05, "ideal"), 0.5);
    wr.radius = 0.16;
    wr.color = "#fb7185".into();
    world.add_body(wr);

    let mut br = with_mass(make_body("右撞击球 (偏离打击中心击中底端)", ShapeKind::Circle, BodyType::Dynamic, 1.0, 0.85, "ideal"), 1.0);
    br.radius = 0.22;
    br.vx = 5.5;
    br.color = "#fb7185".into();
    world.add_body(br);

    world.capture_authored_state();
    Some(rl_id)
}

pub fn rocket_propulsion(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut rocket = with_mass(make_body("主箭体载荷舱 (M=3.0kg, 反冲加速)", ShapeKind::Box, BodyType::Dynamic, 0.8, 2.4, "ideal"), 3.0);
    rocket.width = 1.8;
    rocket.height = 0.85;
    rocket.color = "#38d9f5".into();
    rocket.lock_rotation = true;
    add_ext_force(&mut rocket, ExternalForce {
        id: 901,
        name: "一级发动机推力 (+F)".into(),
        fx: 16.0,
        fy: 0.0,
        local_anchor: Vec2::new(-0.9, 0.0),
        duration: 1.2,
        ..Default::default()
    });
    add_ext_force(&mut rocket, ExternalForce {
        id: 903,
        name: "二级离子推力 (+F₂)".into(),
        fx: 9.0,
        fy: 0.0,
        local_anchor: Vec2::new(-0.9, 0.0),
        duration: 2.6,
        ..Default::default()
    });
    let rid = world.add_body(rocket);

    let mut stage1 = with_mass(make_body("一级推进工质质量块 (m₁=1.5kg)", ShapeKind::Box, BodyType::Dynamic, -0.5, 2.4, "ideal"), 1.5);
    stage1.width = 0.65;
    stage1.height = 0.72;
    stage1.color = "#f5ae52".into();
    stage1.lock_rotation = true;
    add_ext_force(&mut stage1, ExternalForce {
        id: 902,
        name: "一级尾喷口反作用力 (-F)".into(),
        fx: -16.0,
        fy: 0.0,
        local_anchor: Vec2::new(0.3, 0.0),
        duration: 1.2,
        ..Default::default()
    });
    world.add_body(stage1);

    let mut stage2 = with_mass(make_body("二级高速喷射工质 (m₂=1.0kg)", ShapeKind::Box, BodyType::Dynamic, -1.25, 2.4, "ideal"), 1.0);
    stage2.width = 0.55;
    stage2.height = 0.62;
    stage2.color = "#fb7185".into();
    stage2.lock_rotation = true;
    add_ext_force(&mut stage2, ExternalForce {
        id: 904,
        name: "二级高速羽流反冲 (-F₂)".into(),
        fx: -9.0,
        fy: 0.0,
        local_anchor: Vec2::new(0.25, 0.0),
        duration: 2.6,
        ..Default::default()
    });
    world.add_body(stage2);

    world.capture_authored_state();
    Some(rid)
}

// ==================== CURVED TRACKS & CRITICALITY ====================

pub fn loop_coaster(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let r = 2.1;
    let hw = 0.1;

    let mut track = make_body("助跑水平光滑轨道", ShapeKind::Box, BodyType::Static, -3.2, -0.1, "ideal");
    track.width = 9.6;
    track.height = 0.4;
    world.add_body(track);

    let mut arc = make_body("竖直圆环轨道 (R=2.1m)", ShapeKind::Arc, BodyType::Static, 1.6, r, "ideal");
    arc.radius = r;
    arc.wall_thickness = hw * 2.0;
    arc.arc_start = -PI * 0.5;
    arc.arc_sweep = PI * 1.68;
    world.add_body(arc);

    let mut car = with_mass(make_body("过山车质点 (v₀=10.2 > √5gR)", ShapeKind::Particle, BodyType::Dynamic, -5.5, 0.26, "ideal"), 2.0);
    car.radius = 0.16;
    car.vx = 10.2;
    car.color = "#f5ae52".into();
    let cid = world.add_body(car);

    world.capture_authored_state();
    Some(cid)
}

pub fn rope_vs_rod(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let l = 2.0;
    let cy = 2.6;
    let v0 = 9.25;

    let mut b_rope = with_mass(make_body("左：轻绳小球 (v₀<√5gL 高处松弛脱轨!)", ShapeKind::Particle, BodyType::Dynamic, -3.0, cy - l, "ideal"), 2.0);
    b_rope.vx = v0;
    b_rope.radius = 0.2;
    b_rope.color = "#fb7185".into();
    let rope_id = world.add_body(b_rope);

    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "单向柔索轻绳 (松弛不承压)".into(),
        body_a_id: None,
        local_a: Vec2::new(-3.0, cy),
        body_b_id: Some(rope_id),
        local_b: Vec2::ZERO,
        length: l,
        rope_only: true,
        ..Default::default()
    }));

    let mut b_rod = with_mass(make_body("右：轻杆小球 (v₀>√4gL 杆支撑整周圆周!)", ShapeKind::Particle, BodyType::Dynamic, 3.0, cy - l, "ideal"), 2.0);
    b_rod.vx = v0;
    b_rod.radius = 0.2;
    b_rod.color = "#34d399".into();
    let rod_id = world.add_body(b_rod);

    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "双向刚性轻杆 (最高点可提供支持力)".into(),
        body_a_id: None,
        local_a: Vec2::new(3.0, cy),
        body_b_id: Some(rod_id),
        local_b: Vec2::ZERO,
        length: l,
        rope_only: false,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(rod_id)
}

pub fn movable_bowl(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut bowl = with_mass(make_body("自由可动光滑半圆槽 (M=6kg)", ShapeKind::Arc, BodyType::Dynamic, 0.0, 2.6, "ideal"), 6.0);
    bowl.radius = 2.3;
    bowl.wall_thickness = 0.22;
    bowl.arc_start = PI;
    bowl.arc_sweep = PI;
    let bowl_id = world.add_body(bowl);

    let (bowl_y, wcx, wcy, r_eff) = {
        let b = world.get_body_by_id(bowl_id).unwrap();
        let wc = b.get_world_arc_center();
        (b.y, wc.x, wc.y, b.radius - b.wall_thickness * 0.5 - 0.18)
    };

    world.add_constraint(Constraint::Prismatic(PrismaticJoint {
        name: "光滑水平桌面导轨".into(),
        body_a_id: None,
        local_a: Vec2::new(0.0, bowl_y),
        local_axis_a: Vec2::new(1.0, 0.0),
        body_b_id: Some(bowl_id),
        local_b: Vec2::ZERO,
        lock_rotation: true,
        guide_length: 12.0,
        ..Default::default()
    }));

    let phi0 = PI + 0.22;
    let mut ball = with_mass(
        make_body("槽内滑落小球 (m=2kg)", ShapeKind::Particle, BodyType::Dynamic, wcx + r_eff * phi0.cos(), wcy + r_eff * phi0.sin(), "ideal"),
        2.0,
    );
    ball.radius = 0.18;
    ball.color = "#e6b85c".into();
    let ball_id = world.add_body(ball);

    world.capture_authored_state();
    Some(ball_id)
}

pub fn dome_detach(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("水平接收地面", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 20.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let r = 3.2;
    let mut dome = make_body("光滑固定凸半球面 (R=3.2m)", ShapeKind::Arc, BodyType::Static, 0.0, 0.0, "ideal");
    dome.radius = r;
    dome.wall_thickness = 0.2;
    dome.arc_start = 0.0;
    dome.arc_sweep = PI;
    world.add_body(dome);

    let r_ball = 0.15;
    let r_eff = r + 0.1 + r_ball;
    let th0 = 0.04_f64;
    let mut p = with_mass(
        make_body("顶端静止释放质点 (在 cosθ=⅔ 处精确脱离!)", ShapeKind::Particle, BodyType::Dynamic, r_eff * th0.sin(), r_eff * th0.cos(), "ideal"),
        1.5,
    );
    p.radius = r_ball;
    p.color = "#fb7185".into();
    let pid = world.add_body(p);

    world.capture_authored_state();
    Some(pid)
}

pub fn incline_wedge(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("理想光滑水平导轨", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 24.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let mut wedge = with_mass(make_body("自由可动光滑劈块 (M=8kg)", ShapeKind::Wedge, BodyType::Dynamic, 0.4, 1.0, "ideal"), 8.0);
    wedge.width = 4.6;
    wedge.height = 2.8;
    let wid = world.add_body(wedge);

    let (sx, sy) = {
        let w = world.get_body_mut_by_id(wid).unwrap();
        w.y = -w.local_verts[0].y;
        w.update_world_transform();
        let top_v = w.world_verts[2];
        let bot_v = w.world_verts[1];
        let mx = top_v.x * 0.76 + bot_v.x * 0.24;
        let my = top_v.y * 0.76 + bot_v.y * 0.24;
        let n_hyp = w.world_normals[1];
        (mx + n_hyp.x * 0.36, my + n_hyp.y * 0.36)
    };

    let mut sph = with_mass(make_body("下滑理想刚球 (m=2.5kg)", ShapeKind::Circle, BodyType::Dynamic, sx, sy, "ideal_brass"), 2.5);
    sph.radius = 0.36;
    world.add_body(sph);

    world.capture_authored_state();
    Some(wid)
}

pub fn projectile(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("理想光滑弹性地面", ShapeKind::Box, BodyType::Static, 1.0, -0.4, "ideal");
    gnd.width = 24.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let v0 = 11.0;
    let configs = [
        (30.0_f64, "#38d9f5", "30° 理想发射质点"),
        (45.0_f64, "#f5ae52", "45° 理想发射质点 (最大射程)"),
        (60.0_f64, "#fb7185", "60° 理想发射质点"),
    ];
    let mut mid_id = None;
    for (deg, col, label) in configs {
        let rad = deg.to_radians();
        let mut b = with_mass(make_body(label, ShapeKind::Particle, BodyType::Dynamic, -6.0, 0.2, "ideal"), 2.0);
        b.radius = 0.18;
        b.vx = v0 * rad.cos();
        b.vy = v0 * rad.sin();
        b.color = col.into();
        b.collision_group = -1;
        let id = world.add_body(b);
        if (deg - 45.0).abs() < 0.1 {
            mid_id = Some(id);
        }
    }

    world.capture_authored_state();
    mid_id
}

// ==================== OSCILLATIONS, MODES, RESONANCE, DOUBLE PENDULUM ====================

pub fn coupled_modes(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let y_rail = 2.4;
    let mut m1 = with_mass(make_body("左振子 m₁ (初始激发)", ShapeKind::Box, BodyType::Dynamic, -2.0 + 1.15, y_rail, "ideal_brass"), 3.0);
    m1.width = 0.9;
    m1.height = 0.75;
    let m1_id = world.add_body(m1);

    let mut m2 = with_mass(make_body("右振子 m₂ (拍频共振接收)", ShapeKind::Box, BodyType::Dynamic, 2.0, y_rail, "ideal"), 3.0);
    m2.width = 0.9;
    m2.height = 0.75;
    let m2_id = world.add_body(m2);

    for bid in [m1_id, m2_id] {
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: "水平无损导轨".into(),
            body_a_id: None,
            local_a: Vec2::new(0.0, y_rail),
            local_axis_a: Vec2::new(1.0, 0.0),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            guide_length: 12.0,
            ..Default::default()
        }));
    }

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "左端主弹簧 k=36".into(),
        body_a_id: None,
        local_a: Vec2::new(-5.8, y_rail),
        body_b_id: Some(m1_id),
        local_b: Vec2::new(-0.45, 0.0),
        rest_length: 3.35,
        stiffness: 36.0,
        damping: 0.0,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "弱耦合弹簧 kc=7.5".into(),
        body_a_id: Some(m1_id),
        local_a: Vec2::new(0.45, 0.0),
        body_b_id: Some(m2_id),
        local_b: Vec2::new(-0.45, 0.0),
        rest_length: 3.1,
        stiffness: 7.5,
        damping: 0.0,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "右端主弹簧 k=36".into(),
        body_a_id: Some(m2_id),
        local_a: Vec2::new(0.45, 0.0),
        body_b_id: None,
        local_b: Vec2::new(5.8, y_rail),
        rest_length: 3.35,
        stiffness: 36.0,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(m1_id)
}

pub fn forced_resonance(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let f_nat = 4.0 / TAU;
    let mut make_driven = |y: f64, freq: f64, label: &str, col: &str| -> u64 {
        let mut blk = with_mass(make_body(label, ShapeKind::Box, BodyType::Dynamic, 0.0, y, "ideal"), 2.5);
        blk.width = 0.9;
        blk.height = 0.7;
        blk.color = col.into();
        add_ext_force(&mut blk, ExternalForce {
            id: 1,
            name: "简谐激励力".into(),
            fx: 6.0,
            fy: 0.0,
            waveform: "sine".into(),
            freq: (freq * 1000.0).round() / 1000.0,
            ..Default::default()
        });
        let bid = world.add_body(blk);
        world.add_constraint(Constraint::Prismatic(PrismaticJoint {
            name: "水平导轨".into(),
            body_a_id: None,
            local_a: Vec2::new(0.0, y),
            local_axis_a: Vec2::new(1.0, 0.0),
            body_b_id: Some(bid),
            local_b: Vec2::ZERO,
            guide_length: 12.0,
            ..Default::default()
        }));
        world.add_constraint(Constraint::Spring(SpringJoint {
            name: "固有弹簧 (k=40, m=2.5)".into(),
            body_a_id: None,
            local_a: Vec2::new(-4.8, y),
            body_b_id: Some(bid),
            local_b: Vec2::new(-0.45, 0.0),
            rest_length: 4.35,
            stiffness: 40.0,
            damping: 0.0,
            ..Default::default()
        }));
        bid
    };

    let res_id = make_driven(3.6, f_nat, "共振振子 (f = f₀ = 0.637Hz)", "#f5ae52");
    make_driven(1.3, 1.18, "非共振对照振子 (f = 1.180Hz)", "#56b4f5");

    world.capture_authored_state();
    Some(res_id)
}

pub fn double_pendulum(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let p0 = (-2.6, 4.4);
    let mut b1 = with_mass(make_body("上摆锤 m₁", ShapeKind::Particle, BodyType::Dynamic, p0.0 + 1.8, p0.1 + 0.3, "ideal"), 2.5);
    b1.radius = 0.22;
    b1.color = "#38d9f5".into();
    let (b1x, b1y) = (b1.x, b1.y);
    let b1_id = world.add_body(b1);

    let mut b2 = with_mass(make_body("下摆锤 m₂", ShapeKind::Particle, BodyType::Dynamic, p0.0 + 3.4, p0.1 + 0.8, "ideal"), 2.0);
    b2.radius = 0.22;
    b2.color = "#f5ae52".into();
    let (b2x, b2y) = (b2.x, b2.y);
    let b2_id = world.add_body(b2);

    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "第一刚杆 L₁".into(),
        body_a_id: None,
        local_a: Vec2::new(p0.0, p0.1),
        body_b_id: Some(b1_id),
        local_b: Vec2::ZERO,
        length: (b1x - p0.0).hypot(b1y - p0.1),
        ..Default::default()
    }));
    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "第二刚杆 L₂".into(),
        body_a_id: Some(b1_id),
        local_a: Vec2::ZERO,
        body_b_id: Some(b2_id),
        local_b: Vec2::ZERO,
        length: (b2x - b1x).hypot(b2y - b1y),
        ..Default::default()
    }));

    let mut beam = with_mass(make_body("扭转弹簧谐振梁 (kθ=40)", ShapeKind::Box, BodyType::Dynamic, 3.4, 2.6, "ideal_brass"), 3.0);
    beam.angle = 0.55;
    beam.width = 3.0;
    beam.height = 0.32;
    let beam_id = world.add_body(beam);

    world.add_constraint(Constraint::Pin(PinJoint {
        name: "中心扭簧轴承".into(),
        body_a_id: None,
        local_a: Vec2::new(3.4, 2.6),
        body_b_id: Some(beam_id),
        local_b: Vec2::ZERO,
        torsion_stiffness: 40.0,
        torsion_damping: 0.0,
        rest_angle: Some(0.0),
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(b2_id)
}

// ==================== MECHANISMS, PULLEYS, ROLLING, BUOYANCY, MAGNUS ====================

pub fn slider_crank(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = 0.0;

    let mut gs = with_mass(make_body("主动小齿轮 R₁=0.7m", ShapeKind::Circle, BodyType::Dynamic, -4.2, 2.4, "ideal_brass"), 2.5);
    gs.radius = 0.7;
    gs.omega = 4.5;
    let gs_id = world.add_body(gs);

    let mut gl = with_mass(make_body("从动大齿轮 R₂=1.2m", ShapeKind::Circle, BodyType::Dynamic, -2.25, 2.4, "ideal"), 4.5);
    gl.radius = 1.2;
    let gl_id = world.add_body(gl);

    world.add_constraint(Constraint::Pin(PinJoint {
        name: "小齿轮轴".into(),
        body_a_id: None,
        local_a: Vec2::new(-4.2, 2.4),
        body_b_id: Some(gs_id),
        local_b: Vec2::ZERO,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Pin(PinJoint {
        name: "大齿轮轴".into(),
        body_a_id: None,
        local_a: Vec2::new(-2.25, 2.4),
        body_b_id: Some(gl_id),
        local_b: Vec2::ZERO,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Gear(GearJoint {
        name: "啮合齿轮副".into(),
        body_a_id: Some(gs_id),
        body_b_id: Some(gl_id),
        ratio: 1.2 / 0.7,
        ..Default::default()
    }));

    let mut pist = with_mass(make_body("往复活塞滑块", ShapeKind::Box, BodyType::Dynamic, 2.6, 2.4, "ideal"), 3.0);
    pist.width = 1.2;
    pist.height = 0.75;
    pist.color = "#34d399".into();
    let pist_id = world.add_body(pist);

    world.add_constraint(Constraint::Prismatic(PrismaticJoint {
        name: "气缸直线导轨副".into(),
        body_a_id: None,
        local_a: Vec2::new(2.6, 2.4),
        local_axis_a: Vec2::new(1.0, 0.0),
        body_b_id: Some(pist_id),
        local_b: Vec2::ZERO,
        guide_length: 6.5,
        ..Default::default()
    }));

    let crank_w = world.get_body_by_id(gl_id).unwrap().local_to_world(0.0, 0.92);
    world.add_constraint(Constraint::Rod(DistanceJoint {
        name: "活塞连杆".into(),
        body_a_id: Some(gl_id),
        local_a: Vec2::new(0.0, 0.92),
        body_b_id: Some(pist_id),
        local_b: Vec2::new(-0.4, 0.0),
        length: (2.6 - 0.4 - crank_w.x).hypot(2.4 - crank_w.y),
        collide_connected: false,
        ..Default::default()
    }));

    project_initial_manifold(world);
    world.capture_authored_state();
    Some(pist_id)
}

pub fn atwood(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("理想弹性地面", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 18.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let mut mh = with_mass(make_body("重配重块 m₁ (5.0 kg, a=¼g)", ShapeKind::Box, BodyType::Dynamic, -2.8, 3.9, "ideal_brass"), 5.0);
    mh.width = 0.9;
    mh.height = 0.9;
    let mh_id = world.add_body(mh);

    let mut ml = with_mass(make_body("轻配重块 m₂ (3.0 kg, T=36.79N)", ShapeKind::Box, BodyType::Dynamic, -0.4, 1.8, "ideal"), 3.0);
    ml.width = 0.8;
    ml.height = 0.8;
    let ml_id = world.add_body(ml);

    world.add_constraint(Constraint::Pulley(PulleyJoint {
        name: "理想阿特伍德定滑轮组 (a=(m₁-m₂)g/(m₁+m₂))".into(),
        body_a_id: Some(mh_id),
        local_a: Vec2::new(0.0, 0.45),
        pulley_a: Vec2::new(-2.8, 5.8),
        body_b_id: Some(ml_id),
        local_b: Vec2::new(0.0, 0.4),
        pulley_b: Vec2::new(-0.4, 5.8),
        ratio: 1.0,
        total_length: 5.05,
        ..Default::default()
    }));

    let mut osc = with_mass(make_body("独立无损弹簧振子 (3.0 kg)", ShapeKind::Circle, BodyType::Dynamic, 3.8, 2.1, "ideal"), 3.0);
    osc.radius = 0.45;
    osc.color = "#fb7185".into();
    let osc_id = world.add_body(osc);

    world.add_constraint(Constraint::Spring(SpringJoint {
        name: "理想胡克弹簧 (k=45, c=0)".into(),
        body_a_id: None,
        local_a: Vec2::new(3.8, 5.8),
        body_b_id: Some(osc_id),
        local_b: Vec2::new(0.0, 0.45),
        rest_length: 2.2,
        stiffness: 45.0,
        damping: 0.0,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(mh_id)
}

pub fn incline_pulley(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let th = 30.0_f64.to_radians();
    let (uy, ux) = th.sin_cos();
    let (nx, ny) = (-uy, ux);

    let mut ramp = make_body("30° 光滑固定斜面", ShapeKind::Box, BodyType::Static, -1.6, 1.8, "ideal");
    ramp.angle = th;
    ramp.width = 7.4;
    ramp.height = 0.45;
    world.add_body(ramp);

    let mut m1 = with_mass(
        make_body(
            "斜面滑块 m₁ (4.0kg, m₁sin30°=2kg)",
            ShapeKind::Box,
            BodyType::Dynamic,
            -1.6 - ux * 1.4 + nx * (0.225 + 0.35),
            1.8 - uy * 1.4 + ny * (0.225 + 0.35),
            "ideal",
        ),
        4.0,
    );
    m1.angle = th;
    m1.width = 0.9;
    m1.height = 0.7;
    let m1_id = world.add_body(m1);

    let mut m2 = with_mass(make_body("竖直悬挂重物 m₂ (3.2kg > m₁sin30°)", ShapeKind::Box, BodyType::Dynamic, 2.5, 2.6, "ideal_brass"), 3.2);
    m2.width = 0.8;
    m2.height = 0.8;
    let m2_id = world.add_body(m2);

    let pa = world.get_body_by_id(m1_id).unwrap().local_to_world(0.45, 0.0);
    let pulley_sx = -1.6 + ux * 3.85 + nx * 0.58;
    let pulley_sy = 1.8 + uy * 3.85 + ny * 0.58;
    let pulley_rx = 2.5_f64;
    let pulley_ry = pulley_sy;
    let tot = (pa.x - pulley_sx).hypot(pa.y - pulley_sy) + (2.5_f64 - pulley_rx).hypot(2.6 + 0.4 - pulley_ry);

    world.add_constraint(Constraint::Pulley(PulleyJoint {
        name: "斜面顶端定滑轮绳组".into(),
        body_a_id: Some(m1_id),
        local_a: Vec2::new(0.45, 0.0),
        pulley_a: Vec2::new(pulley_sx, pulley_sy),
        body_b_id: Some(m2_id),
        local_b: Vec2::new(0.0, 0.4),
        pulley_b: Vec2::new(pulley_rx, pulley_ry),
        total_length: tot,
        ..Default::default()
    }));

    world.capture_authored_state();
    Some(m1_id)
}

pub fn linkage(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut crank = with_mass(make_body("曲柄杆 L₁", ShapeKind::Box, BodyType::Dynamic, -1.8, 2.2, "ideal_brass"), 2.0);
    crank.width = 1.6;
    crank.height = 0.28;
    crank.omega = 5.5;
    let crank_id = world.add_body(crank);

    let (r_ax, r_ay) = (2.2_f64, 2.2_f64);
    let (r_tip_x, r_tip_y) = (1.6_f64, 4.8_f64);
    let r_ang = (r_tip_y - r_ay).atan2(r_tip_x - r_ax);
    let r_len = (r_tip_x - r_ax).hypot(r_tip_y - r_ay);
    let mut rocker = with_mass(make_body("摇杆 L₃", ShapeKind::Box, BodyType::Dynamic, (r_ax + r_tip_x) * 0.5, (r_ay + r_tip_y) * 0.5, "ideal"), 2.5);
    rocker.angle = r_ang;
    rocker.width = r_len + 0.3;
    rocker.height = 0.28;
    let rocker_id = world.add_body(rocker);

    let (c_sx, c_sy) = (-1.1, 2.2);
    let c_ang = (r_tip_y - c_sy).atan2(r_tip_x - c_sx);
    let c_len = (r_tip_x - c_sx).hypot(r_tip_y - c_sy);
    let mut coupler = with_mass(make_body("连杆 L₂", ShapeKind::Box, BodyType::Dynamic, (c_sx + r_tip_x) * 0.5, (c_sy + r_tip_y) * 0.5, "ideal"), 2.0);
    coupler.angle = c_ang;
    coupler.width = c_len + 0.3;
    coupler.height = 0.26;
    coupler.color = "#fb7185".into();
    let coupler_id = world.add_body(coupler);

    let lc_pivot = world.get_body_by_id(crank_id).unwrap().world_to_local(-2.5, 2.2);
    let lr_pivot = world.get_body_by_id(rocker_id).unwrap().world_to_local(r_ax, r_ay);
    let lc_c = world.get_body_by_id(crank_id).unwrap().world_to_local(c_sx, c_sy);
    let lco_c = world.get_body_by_id(coupler_id).unwrap().world_to_local(c_sx, c_sy);
    let lco_r = world.get_body_by_id(coupler_id).unwrap().world_to_local(r_tip_x, r_tip_y);
    let lr_r = world.get_body_by_id(rocker_id).unwrap().world_to_local(r_tip_x, r_tip_y);

    world.add_constraint(Constraint::Pin(PinJoint {
        name: "曲柄支座".into(),
        body_a_id: None,
        local_a: Vec2::new(-2.5, 2.2),
        body_b_id: Some(crank_id),
        local_b: lc_pivot,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Pin(PinJoint {
        name: "摇杆支座".into(),
        body_a_id: None,
        local_a: Vec2::new(r_ax, r_ay),
        body_b_id: Some(rocker_id),
        local_b: lr_pivot,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Pin(PinJoint {
        name: "曲柄-连杆铰链".into(),
        body_a_id: Some(crank_id),
        local_a: lc_c,
        body_b_id: Some(coupler_id),
        local_b: lco_c,
        ..Default::default()
    }));
    world.add_constraint(Constraint::Pin(PinJoint {
        name: "连杆-摇杆铰链".into(),
        body_a_id: Some(coupler_id),
        local_a: lco_r,
        body_b_id: Some(rocker_id),
        local_b: lr_r,
        ..Default::default()
    }));

    project_initial_manifold(world);
    world.capture_authored_state();
    Some(coupler_id)
}

pub fn rolling_race(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let th = (-18.0_f64).to_radians();
    let (uy, ux) = th.sin_cos();
    let (nx, ny) = (-uy, ux);

    let make_track = |w: &mut PhysicsWorld, y_base: f64, label: &str, mu_s: f64| -> (f64, f64) {
        let mut r = make_body(&format!("{label}导轨 (18°)"), ShapeKind::Box, BodyType::Static, 0.0, y_base, "ideal");
        r.angle = th;
        r.width = 13.5;
        r.height = 0.32;
        r.mu_static = mu_s;
        r.mu_dynamic = mu_s;
        r.restitution = 1.0;
        w.add_body(r);
        let s_dist = -5.2;
        (ux * s_dist, y_base + uy * s_dist)
    };

    let (sx1, sy1) = make_track(world, 4.6, "光滑无摩擦", 0.0);
    let mut b_ideal = with_mass(make_body("光滑滑块 (μ=0, a=g·sinθ)", ShapeKind::Box, BodyType::Dynamic, sx1 + nx * 0.48, sy1 + ny * 0.48, "ideal"), 4.0);
    b_ideal.angle = th;
    b_ideal.width = 0.72;
    b_ideal.height = 0.64;
    let id1 = world.add_body(b_ideal);

    let (sx2, sy2) = make_track(world, 2.5, "纯滚动实心柱", 0.75);
    let mut cyl = with_mass(make_body("实心圆柱 (I=½mR², a=⅔g·sinθ)", ShapeKind::Circle, BodyType::Dynamic, sx2 + nx * 0.54, sy2 + ny * 0.54, "ideal"), 4.0);
    cyl.radius = 0.38;
    cyl.hollow = false;
    cyl.color = "#34d399".into();
    cyl.mu_static = 0.75;
    cyl.mu_dynamic = 0.65;
    world.add_body(cyl);

    let (sx3, sy3) = make_track(world, 0.4, "纯滚动空心环", 0.75);
    let mut hoop = with_mass(make_body("空心薄环 (I=mR², a=½g·sinθ)", ShapeKind::Circle, BodyType::Dynamic, sx3 + nx * 0.54, sy3 + ny * 0.54, "ideal_brass"), 4.0);
    hoop.radius = 0.38;
    hoop.hollow = true;
    hoop.mu_static = 0.75;
    hoop.mu_dynamic = 0.65;
    world.add_body(hoop);

    world.capture_authored_state();
    Some(id1)
}

pub fn buoyancy_osc(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;
    world.buoyancy_enabled = true;
    world.fluid_level_y = 2.4;
    world.fluid_density = 15.0;
    world.fluid_drag = 0.0;

    let mut gnd = make_body("水池底部基座", ShapeKind::Box, BodyType::Static, 0.0, -0.4, "ideal");
    gnd.width = 18.0;
    gnd.height = 0.8;
    world.add_body(gnd);

    let mut flt = with_mass(make_body("轻质浮块 A (无损简谐沉浮)", ShapeKind::Box, BodyType::Dynamic, -2.4, 2.9, "ideal"), 11.0);
    flt.width = 1.4;
    flt.height = 1.2;
    flt.lock_rotation = true;
    flt.color = "#38d9f5".into();
    let flt_id = world.add_body(flt);

    let mut barge = with_mass(make_body("宽体浮船 B (演示浮心稳心恢复力矩扶正!)", ShapeKind::Box, BodyType::Dynamic, 2.4, 2.35, "ideal_brass"), 15.0);
    barge.angle = 0.28;
    barge.width = 2.0;
    barge.height = 0.95;
    barge.lock_rotation = false;
    world.add_body(barge);

    world.capture_authored_state();
    Some(flt_id)
}

pub fn magnus_aerodynamics(world: &mut PhysicsWorld) -> Option<u64> {
    world.clear();
    world.gravity_x = 0.0;
    world.gravity_y = -9.81;

    let mut gnd = make_body("绿茵球场地面", ShapeKind::Box, BodyType::Static, 0.5, -0.35, "ideal");
    gnd.width = 22.0;
    gnd.height = 0.7;
    world.add_body(gnd);

    let configs = [
        ("下旋飘升球 (ω=+14 rad/s, 向上马格努斯升力)", 14.0, "#38d9f5"),
        ("无旋标准抛体球 (ω=0, 伽利略抛物线基准)", 0.0, "#94a3b8"),
        ("上旋急坠弧线球 (ω=-14 rad/s, 向下伯努利压降)", -14.0, "#fb7185"),
    ];
    let mut first_id = None;
    for (idx, (label, omega, col)) in configs.into_iter().enumerate() {
        let mut b = with_mass(make_body(label, ShapeKind::Circle, BodyType::Dynamic, -5.8, 1.8, "ideal"), 1.0);
        b.radius = 0.24;
        b.vx = 8.8;
        b.vy = 4.4;
        b.omega = omega;
        b.magnus_coeff = 0.13;
        b.quad_drag = 0.0;
        b.color = col.into();
        b.collision_group = -1;
        let id = world.add_body(b);
        if idx == 0 {
            first_id = Some(id);
        }
    }

    world.capture_authored_state();
    first_id
}
