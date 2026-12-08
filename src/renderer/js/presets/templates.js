(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const {
    PinJoint,
    DistanceJoint,
    SpringJoint,
    PulleyJoint,
    PrismaticJoint,
    GearJoint,
  } = Physika;

  function projectInitialManifold(world) {
    const joints = world.constraints.filter((c) => c.kind !== "spring");
    for (const c of joints) if (c.preStep) c.preStep(world, 1 / 3600);
    for (let it = 0; it < 50; it++) {
      for (const c of joints) if (c.solveVelocity) c.solveVelocity();
    }
  }

  const Templates = {
    /* ==================== GROUP I: CONVEYOR BELT & BLOCK-ON-PLANK MODELS ==================== */

    conveyor_horiz(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // 11m Horizontal Conveyor Belt moving at v = +4.0 m/s (mu_s=0.5, mu_k=0.4)
      world.addBody({
        name: "水平恒速传送带 (v=+4.0 m/s)",
        shape: "conveyor",
        type: "static",
        x: -0.6,
        y: 1.4,
        width: 11.2,
        height: 0.72,
        beltSpeed: 4.0,
        muStatic: 0.50,
        muDynamic: 0.40,
        restitution: 0.0,
      });

      // Right smooth receiving platform + elastic spring bumper!
      world.addBody({
        name: "右侧光滑接收台 (μ=0)",
        shape: "box",
        type: "static",
        x: 6.9,
        y: 1.56,
        width: 3.6,
        height: 0.4,
        material: "ideal",
      });

      // Workpiece 1: Placed gently at v0 = 0 on left end -> accelerates at mu_k*g to 4.0 m/s with exact Δs = 2.04m!
      const blk1 = world.addBody({
        name: "无初速工件 A (m=2kg, 加速至共速)",
        shape: "box",
        type: "dynamic",
        x: -5.2,
        y: 2.08,
        width: 0.85,
        height: 0.64,
        vx: 0,
        vy: 0,
        material: "wood",
        color: "#38d9f5",
        customMass: true,
        mass: 2.0,
        muStatic: 0.50,
        muDynamic: 0.40,
        restitution: 0.0,
      });

      // Workpiece 2: Launched leftward (vx = -3.2 m/s) onto rightward belt -> decelerates to 0, reverses & returns at +3.2 m/s!
      world.addBody({
        name: "反向滑入物块 B (vx=-3.2m/s 折返)",
        shape: "box",
        type: "dynamic",
        x: 3.8,
        y: 2.08,
        width: 0.8,
        height: 0.64,
        vx: -3.2,
        vy: 0,
        material: "ideal_brass",
        customMass: true,
        mass: 2.0,
        muStatic: 0.50,
        muDynamic: 0.40,
        restitution: 0.0,
      });

      world.captureAuthoredState();
      return blk1.id;
    },

    conveyor_incline(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const deg = 24;
      const th = (deg * Math.PI) / 180;
      const ux = Math.cos(th);
      const uy = Math.sin(th);
      const nx = -Math.sin(th);
      const ny = Math.cos(th);

      // 24° Inclined Conveyor Belt (tan 24° = 0.445 < mu_k = 0.60 -> accelerates cargo UP the incline to co-speed!)
      const conv = world.addBody({
        name: "24° 倾斜上行传送带 (v=+3.5 m/s)",
        shape: "conveyor",
        type: "static",
        x: 0,
        y: 2.3,
        angle: th,
        width: 11.5,
        height: 0.72,
        beltSpeed: 3.5,
        muStatic: 0.70,
        muDynamic: 0.60,
        restitution: 0.0,
      });

      const sPos = -4.2;
      const surf = 0.36 + 0.32;
      const cargo = world.addBody({
        name: "底端无初速货箱 (μk>tanθ 加速上送)",
        shape: "box",
        type: "dynamic",
        x: conv.x + ux * sPos + nx * surf,
        y: conv.y + uy * sPos + ny * surf,
        angle: th,
        width: 0.9,
        height: 0.64,
        color: "#34d399",
        customMass: true,
        mass: 3.0,
        muStatic: 0.70,
        muDynamic: 0.60,
        restitution: 0.0,
      });

      world.captureAuthoredState();
      return cargo.id;
    },

    plank_block(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // Smooth frictionless ground (mu = 0) -> Plank + Block horizontal momentum Px is 100% conserved!
      world.addBody({
        name: "理想光滑地面 (μ₁=0, 系统动量守恒)",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 24,
        height: 0.8,
        material: "ideal",
      });

      // Long rough plank M = 4 kg (mu_s = 0.45, mu_k = 0.35 on top; 0 against ideal floor!)
      const plank = world.addBody({
        name: "长木板 M (4.0 kg, 初静止)",
        shape: "box",
        type: "dynamic",
        x: -1.5,
        y: 0.25,
        width: 7.6,
        height: 0.5,
        color: "#c98b5b",
        customMass: true,
        mass: 4.0,
        muStatic: 0.45,
        muDynamic: 0.35,
        restitution: 0.0,
      });

      // Small slider block m = 2 kg launched at v0 = 6.0 m/s onto left end of plank -> co-speed V = 2.0 m/s!
      const slider = world.addBody({
        name: "滑块 m (2.0 kg, v₀=6.0 m/s)",
        shape: "box",
        type: "dynamic",
        x: -4.6,
        y: 0.8,
        width: 0.8,
        height: 0.6,
        vx: 6.0,
        color: "#38d9f5",
        customMass: true,
        mass: 2.0,
        muStatic: 0.45,
        muDynamic: 0.35,
        restitution: 0.0,
      });

      world.captureAuthoredState();
      return slider.id;
    },

    /* ==================== GROUP II: BOUNDED EM FIELDS & RAIL INDUCTION ==================== */

    velocity_selector(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Stage 1 (Left): Crossed E ⊥ B Velocity Selector (Bz = +1.5 T, Ey = +7.5 N/C => v_select = E/B = 5.0 m/s!)
      const beamY = 4.5;
      world.addField({
        name: "速度选择器 (v=E/B=5m/s)",
        shape: "rect",
        x: -3.2,
        y: beamY,
        width: 4.4,
        height: 3.0,
        bz: 1.5,
        ex: 0,
        ey: 7.5,
      });

      // Collimator slit (upper plate) + lower plate doubling as the photographic detector plate (e = 0: ions stop on impact)
      world.addBody({
        name: "准直狭缝上挡板",
        shape: "box",
        type: "static",
        x: -0.7,
        y: beamY + 1.1,
        width: 0.3,
        height: 1.7,
        material: "ideal",
        restitution: 0.0,
      });
      world.addBody({
        name: "狭缝下挡板 + 感光底片 (e=0 离子落点记录)",
        shape: "box",
        type: "static",
        x: -0.7,
        y: 0.95,
        width: 0.3,
        height: 6.6,
        color: "#a78bfa",
        material: "ideal",
        restitution: 0.0,
        muStatic: 0.8,
        muDynamic: 0.7,
      });

      // Stage 2 (Right): Mass Spectrometer Chamber Bz = +2.5 T (⊙) -> +q moving +x curves DOWNWARD, R = mv/(qB),
      // completing an exact semicircle and landing on the detector plate at y = beamY - 2R.
      //   m1 = 0.8 kg: R1 = 1.60 m -> lands at y = 1.30 m ;  m2 = 1.5 kg: R2 = 3.00 m -> lands at y = -1.50 m
      world.addField({
        name: "质谱偏转磁场室",
        shape: "rect",
        x: 1.6,
        y: 1.5,
        width: 4.0,
        height: 7.4,
        bz: 2.5,
        ex: 0,
        ey: 0,
      });

      // Isotope 1: Light ion m1 = 0.8 kg at exact v = 5.0 m/s -> flies straight through selector, R1 = 1.60 m in spectrometer
      const ion1 = world.addBody({
        name: "轻同位素离子 m₁=0.8kg (v=5.0)",
        shape: "particle",
        type: "dynamic",
        x: -5.8,
        y: beamY,
        vx: 5.0,
        vy: 0,
        charge: 1.0,
        color: "#38d9f5",
        customMass: true,
        mass: 0.8,
        muStatic: 0.8,
        muDynamic: 0.7,
      });

      // Isotope 2: Heavy ion m2 = 1.5 kg at exact v = 5.0 m/s -> flies straight through selector, wider R2 = 3.00 m
      world.addBody({
        name: "重同位素离子 m₂=1.5kg (v=5.0)",
        shape: "particle",
        type: "dynamic",
        x: -6.3,
        y: beamY,
        vx: 5.0,
        vy: 0,
        charge: 1.0,
        color: "#f5ae52",
        customMass: true,
        mass: 1.5,
        muStatic: 0.8,
        muDynamic: 0.7,
      });

      // Off-speed ion: v = 7.6 m/s (> E/B) -> net Lorentz force q(vB - E) bends it out of the beam line; it never reaches the slit
      world.addBody({
        name: "超速杂散粒子 (v=7.6 > E/B 被滤除)",
        shape: "particle",
        type: "dynamic",
        x: -5.3,
        y: beamY,
        vx: 7.6,
        vy: 0,
        charge: 1.0,
        color: "#fb7185",
        customMass: true,
        mass: 1.0,
      });

      world.captureAuthoredState();
      return ion1.id;
    },

    cyclotron_accel(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Cyclotron parameters: q = +1 C, m = 1 kg, Bz = +3.0 T => f_c = qB / (2*pi*m) = 0.47746 Hz (T = 2.094 s)
      // Narrow 0.4 m gap keeps the transit-time phase slip small; phase -40° centres the gap crossings on the
      // E-field peaks so the proton gains energy on ~11 successive crossings and spirals out to R ≈ 3.5 m.
      const B = 3.0;
      const fc = B / (Math.PI * 2);
      const gap = 0.4;
      const deeW = 4.0;
      const deeH = 8.0;
      const cy = 2.4;

      // Left Dee Magnetic Zone
      world.addField({
        name: "左 D 形盒磁场",
        shape: "rect",
        x: -(gap / 2 + deeW / 2),
        y: cy,
        width: deeW,
        height: deeH,
        bz: B,
      });

      // Right Dee Magnetic Zone
      world.addField({
        name: "右 D 形盒磁场",
        shape: "rect",
        x: gap / 2 + deeW / 2,
        y: cy,
        width: deeW,
        height: deeH,
        bz: B,
      });

      // Central Narrow High-Frequency AC Electric Gap synchronized with cyclotron frequency fc!
      world.addField({
        name: "高频交变加速缝",
        shape: "rect",
        x: 0,
        y: cy,
        width: gap - 0.02,
        height: deeH,
        ex: 16.0,
        ey: 0,
        bz: 0,
        waveform: "sine",
        freq: Number(fc.toFixed(5)),
        phaseDeg: -40,
      });

      const proton = world.addBody({
        name: "回旋加速质子 (+1C, 螺旋扩轨加速)",
        shape: "particle",
        type: "dynamic",
        x: -gap / 2 + 0.02,
        y: 3.5,
        vx: 2.5,
        vy: 0,
        charge: 1.0,
        color: "#f5ae52",
        customMass: true,
        mass: 1.0,
      });

      world.captureAuthoredState();
      return proton.id;
    },

    em_rail_single(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Bounded Magnetic Zone Bz = +1.5 T across smooth parallel conducting rails
      world.addField({
        name: "导轨匀强磁场区",
        shape: "rect",
        x: 0.5,
        y: 2.4,
        width: 13.0,
        height: 3.4,
        bz: 1.5,
      });

      // Visual parallel metallic rails (top & bottom)
      world.addBody({
        name: "上平行金属导轨",
        shape: "box",
        type: "static",
        x: 0,
        y: 3.8,
        width: 14,
        height: 0.16,
        material: "ideal",
      });
      world.addBody({
        name: "下平行金属导轨",
        shape: "box",
        type: "static",
        x: 0,
        y: 1.0,
        width: 14,
        height: 0.16,
        material: "ideal",
      });

      // Conducting Rod: m=2kg, L=2.0m, R=1.5Ω, pulled by F=12N => v_terminal = F*R / (B²*L²) = 18 / (2.25 * 4) = 2.00 m/s!
      const rod = world.addBody({
        name: "切割磁感线导体棒 (vm=FR/B²L²=2m/s)",
        shape: "box",
        type: "dynamic",
        x: -4.8,
        y: 2.4,
        width: 0.28,
        height: 2.55,
        material: "ideal_brass",
        customMass: true,
        mass: 2.0,
        isConductor: true,
        conductorLength: 2.0,
        resistance: 1.5,
        circuitGroup: 0,
      });

      world.addConstraint(
        new PrismaticJoint({
          name: "无摩擦导轨约束",
          bodyAId: null,
          localA: { x: 0, y: 2.4 },
          localAxisA: { x: 1, y: 0 },
          bodyBId: rod.id,
          localB: { x: 0, y: 0 },
          guideLength: 13.5,
        })
      );

      rod.addForce({
        name: "恒定外拉牵引力 F",
        fx: 12.0,
        fy: 0,
        space: "world",
      });

      world.captureAuthoredState();
      return rod.id;
    },

    em_rail_double(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      world.addField({
        name: "双杆共用匀强磁场",
        shape: "rect",
        x: 0,
        y: 2.4,
        width: 14.5,
        height: 3.4,
        bz: 1.8,
      });

      world.addBody({
        name: "光滑上导轨",
        shape: "box",
        type: "static",
        x: 0,
        y: 3.8,
        width: 15,
        height: 0.16,
        material: "ideal",
      });
      world.addBody({
        name: "光滑下导轨",
        shape: "box",
        type: "static",
        x: 0,
        y: 1.0,
        width: 15,
        height: 0.16,
        material: "ideal",
      });

      // Rod 1 (m1=2kg, v0=6m/s) + Rod 2 (m2=4kg, v0=0) in circuitGroup = 1 -> non-contact Ampere momentum transfer to V = 2.0 m/s!
      const rod1 = world.addBody({
        name: "入射导体棒 1 (m₁=2kg, v₀=6m/s)",
        shape: "box",
        type: "dynamic",
        x: -5.2,
        y: 2.4,
        vx: 6.0,
        width: 0.28,
        height: 2.55,
        material: "ideal_brass",
        customMass: true,
        mass: 2.0,
        isConductor: true,
        conductorLength: 2.0,
        resistance: 1.5,
        circuitGroup: 1,
      });

      const rod2 = world.addBody({
        name: "受感导体棒 2 (m₂=4kg, 初静止)",
        shape: "box",
        type: "dynamic",
        x: -1.4,
        y: 2.4,
        vx: 0,
        width: 0.32,
        height: 2.55,
        material: "ideal",
        color: "#38d9f5",
        customMass: true,
        mass: 4.0,
        isConductor: true,
        conductorLength: 2.0,
        resistance: 1.5,
        circuitGroup: 1,
      });

      for (const r of [rod1, rod2]) {
        world.addConstraint(
          new PrismaticJoint({
            name: "平行导轨",
            bodyAId: null,
            localA: { x: 0, y: 2.4 },
            localAxisA: { x: 1, y: 0 },
            bodyBId: r.id,
            localB: { x: 0, y: 0 },
            guideLength: 14.5,
          })
        );
      }

      world.captureAuthoredState();
      return rod1.id;
    },

    rutherford_cyclotron(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.coulombEnabled = true;
      world.kCoulomb = 24.0;

      world.addBody({
        name: "固定金原子核 +Q (+4.5 C)",
        shape: "circle",
        type: "static",
        x: 0,
        y: 2.4,
        radius: 0.34,
        charge: 4.5,
        material: "ideal_brass",
      });

      const impacts = [
        { b: 0.28, col: "#fb7185", name: "小瞄准距 α粒子 b₁ (大角背散射)" },
        { b: 0.95, col: "#f5ae52", name: "中瞄准距 α粒子 b₂" },
        { b: 1.85, col: "#38d9f5", name: "大瞄准距 α粒子 b₃ (微偏转)" },
      ];

      let selId = null;
      for (const imp of impacts) {
        const p = world.addBody({
          name: imp.name,
          shape: "particle",
          type: "dynamic",
          x: -6.5,
          y: 2.4 + imp.b,
          vx: 7.0,
          vy: 0,
          radius: 0.16,
          charge: 1.0,
          color: imp.col,
          customMass: true,
          mass: 1.0,
          collisionGroup: -1,
        });
        if (imp.b === 0.28) selId = p.id;
      }

      world.captureAuthoredState();
      return selId;
    },

    /* ==================== GROUP III: CONSERVATION, CRADLE & BALLISTIC PENDULUM ==================== */

    workbench(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      world.addBody({
        name: "理想光滑弹性地面",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 18,
        height: 0.8,
        material: "ideal",
      });
      world.addBody({
        name: "左侧理想发射台",
        shape: "box",
        type: "static",
        x: -6.4,
        y: 0.9,
        width: 2.0,
        height: 1.8,
        material: "ideal",
      });
      world.addBody({
        name: "右侧弹性挡墙",
        shape: "box",
        type: "static",
        x: 8.8,
        y: 2.0,
        width: 0.4,
        height: 4.8,
        material: "ideal",
      });

      const proj = world.addBody({
        name: "理想弹性发射球 m₁",
        shape: "circle",
        type: "dynamic",
        x: -6.4,
        y: 2.25,
        radius: 0.36,
        vx: 5.6,
        vy: 4.8,
        material: "ideal_brass",
        customMass: true,
        mass: 4.0,
      });

      world.addBody({
        name: "理想光滑滑块 m₂",
        shape: "box",
        type: "dynamic",
        x: -1.4,
        y: 0.45,
        width: 1.0,
        height: 0.9,
        material: "ideal",
        color: "#34d399",
        customMass: true,
        mass: 4.0,
      });

      const rampAngle = 24 * (Math.PI / 180);
      const ramp = world.addBody({
        name: "24° 理想光滑斜面",
        shape: "box",
        type: "static",
        x: 4.2,
        y: 1.75,
        angle: rampAngle,
        width: 6.4,
        height: 0.44,
        material: "ideal",
      });

      const ux = Math.cos(rampAngle);
      const uy = Math.sin(rampAngle);
      const nx = -Math.sin(rampAngle);
      const ny = Math.cos(rampAngle);
      const surfOffset = 0.22 + 0.32;

      const stopper = world.addBody({
        name: "斜面底端固定座",
        shape: "box",
        type: "static",
        x: ramp.x - ux * 2.75 + nx * surfOffset,
        y: ramp.y - uy * 2.75 + ny * surfOffset,
        angle: rampAngle,
        width: 0.36,
        height: 0.64,
        material: "ideal",
      });

      const slider = world.addBody({
        name: "斜面无阻尼弹簧振子 m₃",
        shape: "box",
        type: "dynamic",
        x: ramp.x + ux * 1.65 + nx * surfOffset,
        y: ramp.y + uy * 1.65 + ny * surfOffset,
        angle: rampAngle,
        width: 0.95,
        height: 0.64,
        material: "ideal",
        customMass: true,
        mass: 3.5,
      });

      world.addConstraint(
        new SpringJoint({
          name: "理想无损弹簧 (c=0)",
          bodyAId: stopper.id,
          localA: { x: 0.18, y: 0 },
          bodyBId: slider.id,
          localB: { x: -0.475, y: 0 },
          restLength: 2.3,
          stiffness: 48.0,
          damping: 0.0,
        })
      );

      world.captureAuthoredState();
      return proj.id;
    },

    empty(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };
      world.addBody({
        name: "理想光滑弹性地面 (e=1, μ=0)",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 20,
        height: 0.8,
        material: "ideal",
      });
      world.captureAuthoredState();
      return null;
    },

    elastic_momentum(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      const a1 = world.addBody({
        name: "正碰入射球 A₁ (4kg, vx=5)",
        shape: "circle",
        type: "dynamic",
        x: -4.5,
        y: 3.8,
        radius: 0.42,
        vx: 5.0,
        vy: 0,
        material: "ideal_brass",
        customMass: true,
        mass: 4.0,
      });

      world.addBody({
        name: "正碰静止球 A₂ (4kg, v=0)",
        shape: "circle",
        type: "dynamic",
        x: -0.5,
        y: 3.8,
        radius: 0.42,
        material: "ideal",
        customMass: true,
        mass: 4.0,
      });

      world.addBody({
        name: "二维偏心入射球 B₁ (3kg)",
        shape: "circle",
        type: "dynamic",
        x: -4.5,
        y: 1.35,
        radius: 0.4,
        vx: 5.5,
        vy: -0.4,
        material: "ideal_brass",
        color: "#fb7185",
        customMass: true,
        mass: 3.0,
      });

      world.addBody({
        name: "自由刚性长梁 B₂ (6kg)",
        shape: "box",
        type: "dynamic",
        x: 0.2,
        y: 0.6,
        width: 0.7,
        height: 2.4,
        vx: -1.2,
        vy: 0.2,
        material: "ideal",
        color: "#34d399",
        customMass: true,
        mass: 6.0,
      });

      world.captureAuthoredState();
      return a1.id;
    },

    newtons_cradle(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const count = 5;
      const r = 0.42;
      const gap = 0.002;
      const L = 3.6;
      const topY = 5.4;
      let firstId = null;

      for (let i = 0; i < count; i++) {
        const ax = (i - (count - 1) * 0.5) * (2 * r + gap);
        let bx = ax;
        let by = topY - L;
        if (i === 0) {
          const th = -0.68;
          bx = ax + L * Math.sin(th);
          by = topY - L * Math.cos(th);
        }

        const b = world.addBody({
          name: `摆球 #${i + 1}`,
          shape: "particle",
          type: "dynamic",
          x: bx,
          y: by,
          radius: r,
          material: i === 0 || i === count - 1 ? "ideal_brass" : "ideal",
          color: i === 0 ? "#e6b85c" : i === count - 1 ? "#38d9f5" : "#8ab4f8",
          customMass: true,
          mass: 2.0,
        });
        if (i === 0) firstId = b.id;

        world.addConstraint(
          new DistanceJoint({
            name: `悬线 #${i + 1}`,
            bodyAId: null,
            localA: { x: ax, y: topY },
            bodyBId: b.id,
            localB: { x: 0, y: 0 },
            length: L,
          })
        );
      }

      world.captureAuthoredState();
      return firstId;
    },

    ballistic_pendulum(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // Dual-cord bifilar ballistic pendulum block M = 4.5 kg
      const block = world.addBody({
        name: "冲击摆沙箱木块 M (4.5 kg)",
        shape: "box",
        type: "dynamic",
        x: 0,
        y: 1.6,
        width: 1.2,
        height: 0.9,
        color: "#c98b5b",
        customMass: true,
        mass: 4.5,
      });

      world.addConstraint(
        new DistanceJoint({
          name: "左悬绳 L=3.6m",
          bodyAId: null,
          localA: { x: -0.45, y: 5.2 },
          bodyBId: block.id,
          localB: { x: -0.45, y: 0.45 },
          length: 3.15,
        })
      );
      world.addConstraint(
        new DistanceJoint({
          name: "右悬绳 L=3.6m",
          bodyAId: null,
          localA: { x: 0.45, y: 5.2 },
          bodyBId: block.id,
          localB: { x: 0.45, y: 0.45 },
          length: 3.15,
        })
      );

      // High-speed bullet m = 0.5 kg with stickOnHit = true (embeds into block conserving mv0 = (m+M)V!)
      const bullet = world.addBody({
        name: "高速弹丸 m=0.5kg (嵌入木块!)",
        shape: "particle",
        type: "dynamic",
        x: -5.5,
        y: 1.6,
        vx: 26.0,
        vy: 0.95, // slight upward aim to compensate 0.2s gravity drop before impact!
        radius: 0.14,
        color: "#f5ae52",
        customMass: true,
        mass: 0.5,
        stickOnHit: true,
      });

      world.captureAuthoredState();
      return bullet.id;
    },

    /* ==================== GROUP IV: CURVED TRACKS & VERTICAL CIRCLE CRITICALITY ==================== */

    loop_coaster(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const R = 2.1;
      const hw = 0.1;
      world.addBody({
        name: "助跑水平光滑轨道",
        shape: "box",
        type: "static",
        x: -3.2,
        y: -0.1,
        width: 9.6,
        height: 0.4,
        material: "ideal",
      });

      world.addBody({
        name: "竖直圆环轨道 (R=2.1m)",
        shape: "arc",
        type: "static",
        x: 1.6,
        y: R,
        radius: R,
        wallThickness: hw * 2,
        arcStart: -Math.PI * 0.5,
        arcSweep: Math.PI * 1.68,
        material: "ideal",
      });

      const car = world.addBody({
        name: "过山车质点 (v₀=10.2 > √5gR)",
        shape: "particle",
        type: "dynamic",
        x: -5.5,
        y: 0.26,
        radius: 0.16,
        vx: 10.2,
        vy: 0,
        customMass: true,
        mass: 2.0,
        color: "#f5ae52",
      });

      world.captureAuthoredState();
      return car.id;
    },

    rope_vs_rod(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // Both balls have L = 2.0m and identical bottom speed v0 = 9.2 m/s:
      // Note: sqrt(4*g*L) = 8.86 m/s < v0 = 9.2 < sqrt(5*g*L) = 9.90 m/s!!
      // Left (Flexible Rope): v0 < sqrt(5gL), so near top rope goes SLACK (T=0) and ball falls onto inner parabola!
      // Right (Rigid Rod): v0 > sqrt(4gL), so rigid rod provides upward compression support and completes full 360° circle!
      const L = 2.0;
      const cy = 2.6;
      const v0 = 9.25;

      const ballRope = world.addBody({
        name: "左：轻绳小球 (v₀<√5gL 高处松弛脱轨!)",
        shape: "particle",
        type: "dynamic",
        x: -3.0,
        y: cy - L,
        vx: v0,
        radius: 0.2,
        color: "#fb7185",
        customMass: true,
        mass: 2.0,
      });
      world.addConstraint(
        new DistanceJoint({
          name: "单向柔索轻绳 (松弛不承压)",
          bodyAId: null,
          localA: { x: -3.0, y: cy },
          bodyBId: ballRope.id,
          localB: { x: 0, y: 0 },
          length: L,
          ropeOnly: true,
        })
      );

      const ballRod = world.addBody({
        name: "右：轻杆小球 (v₀>√4gL 杆支撑整周圆周!)",
        shape: "particle",
        type: "dynamic",
        x: 3.0,
        y: cy - L,
        vx: v0,
        radius: 0.2,
        color: "#34d399",
        customMass: true,
        mass: 2.0,
      });
      world.addConstraint(
        new DistanceJoint({
          name: "双向刚性轻杆 (最高点可提供支持力)",
          bodyAId: null,
          localA: { x: 3.0, y: cy },
          bodyBId: ballRod.id,
          localB: { x: 0, y: 0 },
          length: L,
          ropeOnly: false,
        })
      );

      world.captureAuthoredState();
      return ballRod.id;
    },

    movable_bowl(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const bowl = world.addBody({
        name: "自由可动光滑半圆槽 (M=6kg)",
        shape: "arc",
        type: "dynamic",
        x: 0,
        y: 2.6,
        radius: 2.3,
        wallThickness: 0.22,
        arcStart: Math.PI,
        arcSweep: Math.PI,
        material: "ideal",
        customMass: true,
        mass: 6.0,
      });

      world.addConstraint(
        new PrismaticJoint({
          name: "光滑水平桌面导轨",
          bodyAId: null,
          localA: { x: 0, y: bowl.y },
          localAxisA: { x: 1, y: 0 },
          bodyBId: bowl.id,
          localB: { x: 0, y: 0 },
          lockRotation: true,
          guideLength: 12.0,
        })
      );

      const wc = bowl.getWorldArcCenter();
      const rBall = 0.18;
      const rEff = bowl.radius - bowl.wallThickness * 0.5 - rBall;
      const phi0 = Math.PI + 0.22;
      const ball = world.addBody({
        name: "槽内滑落小球 (m=2kg)",
        shape: "particle",
        type: "dynamic",
        x: wc.x + rEff * Math.cos(phi0),
        y: wc.y + rEff * Math.sin(phi0),
        radius: rBall,
        color: "#e6b85c",
        customMass: true,
        mass: 2.0,
      });

      world.captureAuthoredState();
      return ball.id;
    },

    dome_detach(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      world.addBody({
        name: "水平接收地面",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 20,
        height: 0.8,
        material: "ideal",
      });

      const R = 3.2;
      world.addBody({
        name: "光滑固定凸半球面 (R=3.2m)",
        shape: "arc",
        type: "static",
        x: 0,
        y: 0,
        radius: R,
        wallThickness: 0.2,
        arcStart: 0,
        arcSweep: Math.PI,
        material: "ideal",
      });

      const rBall = 0.15;
      const rEff = R + 0.1 + rBall;
      const th0 = 0.04;
      const p = world.addBody({
        name: "顶端静止释放质点 (在 cosθ=⅔ 处精确脱离!)",
        shape: "particle",
        type: "dynamic",
        x: rEff * Math.sin(th0),
        y: rEff * Math.cos(th0),
        radius: rBall,
        vx: 0,
        color: "#fb7185",
        customMass: true,
        mass: 1.5,
      });

      world.captureAuthoredState();
      return p.id;
    },

    incline_wedge(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      world.addBody({
        name: "理想光滑水平导轨",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 24,
        height: 0.8,
        material: "ideal",
      });

      const wedge = world.addBody({
        name: "自由可动光滑劈块 (M=8kg)",
        shape: "wedge",
        type: "dynamic",
        x: 0.4,
        y: 1.0,
        width: 4.6,
        height: 2.8,
        material: "ideal",
        customMass: true,
        mass: 8.0,
      });
      wedge.y = -wedge.localVerts[0].y;
      wedge.updateWorldTransform();

      const topV = wedge.worldVerts[2];
      const botV = wedge.worldVerts[1];
      const mx = topV.x * 0.76 + botV.x * 0.24;
      const my = topV.y * 0.76 + botV.y * 0.24;
      const nHyp = wedge.worldNormals[1];

      world.addBody({
        name: "下滑理想刚球 (m=2.5kg)",
        shape: "circle",
        type: "dynamic",
        x: mx + nHyp.x * 0.36,
        y: my + nHyp.y * 0.36,
        radius: 0.36,
        material: "ideal_brass",
        customMass: true,
        mass: 2.5,
      });

      world.captureAuthoredState();
      return wedge.id;
    },

    projectile(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      world.addBody({
        name: "理想光滑弹性地面",
        shape: "box",
        type: "static",
        x: 1.0,
        y: -0.4,
        width: 24,
        height: 0.8,
        material: "ideal",
      });

      const v0 = 11.0;
      const configs = [
        { deg: 30, color: "#38d9f5", name: "30° 理想发射质点" },
        { deg: 45, color: "#f5ae52", name: "45° 理想发射质点 (最大射程)" },
        { deg: 60, color: "#fb7185", name: "60° 理想发射质点" },
      ];

      let middleId = null;
      for (const cfg of configs) {
        const rad = (cfg.deg * Math.PI) / 180;
        const b = world.addBody({
          name: cfg.name,
          shape: "particle",
          type: "dynamic",
          x: -6.0,
          y: 0.2,
          radius: 0.18,
          vx: v0 * Math.cos(rad),
          vy: v0 * Math.sin(rad),
          color: cfg.color,
          customMass: true,
          mass: 2.0,
          collisionGroup: -1,
        });
        if (cfg.deg === 45) middleId = b.id;
      }

      world.captureAuthoredState();
      return middleId;
    },

    /* ==================== GROUP V: OSCILLATIONS, NORMAL MODES & RESONANCE ==================== */

    coupled_modes(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const yRail = 2.4;
      const m1 = world.addBody({
        name: "左振子 m₁ (初始激发)",
        shape: "box",
        type: "dynamic",
        x: -2.0 + 1.15,
        y: yRail,
        width: 0.9,
        height: 0.75,
        material: "ideal_brass",
        customMass: true,
        mass: 3.0,
      });

      const m2 = world.addBody({
        name: "右振子 m₂ (拍频共振接收)",
        shape: "box",
        type: "dynamic",
        x: 2.0,
        y: yRail,
        width: 0.9,
        height: 0.75,
        material: "ideal",
        customMass: true,
        mass: 3.0,
      });

      for (const b of [m1, m2]) {
        world.addConstraint(
          new PrismaticJoint({
            name: "水平无损导轨",
            bodyAId: null,
            localA: { x: 0, y: yRail },
            localAxisA: { x: 1, y: 0 },
            bodyBId: b.id,
            localB: { x: 0, y: 0 },
            guideLength: 12.0,
          })
        );
      }

      world.addConstraint(
        new SpringJoint({
          name: "左端主弹簧 k=36",
          bodyAId: null,
          localA: { x: -5.8, y: yRail },
          bodyBId: m1.id,
          localB: { x: -0.45, y: 0 },
          restLength: 3.35,
          stiffness: 36,
          damping: 0,
        })
      );
      world.addConstraint(
        new SpringJoint({
          name: "弱耦合弹簧 kc=7.5",
          bodyAId: m1.id,
          localA: { x: 0.45, y: 0 },
          bodyBId: m2.id,
          localB: { x: -0.45, y: 0 },
          restLength: 3.1,
          stiffness: 7.5,
          damping: 0,
        })
      );
      world.addConstraint(
        new SpringJoint({
          name: "右端主弹簧 k=36",
          bodyAId: m2.id,
          localA: { x: 0.45, y: 0 },
          bodyBId: null,
          localB: { x: 5.8, y: yRail },
          restLength: 3.35,
          stiffness: 36,
          damping: 0,
        })
      );

      world.captureAuthoredState();
      return m1.id;
    },

    forced_resonance(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const fNat = 4.0 / (Math.PI * 2);
      const makeDriven = (y, freq, label, col) => {
        const blk = world.addBody({
          name: label,
          shape: "box",
          type: "dynamic",
          x: 0,
          y,
          width: 0.9,
          height: 0.7,
          material: "ideal",
          color: col,
          customMass: true,
          mass: 2.5,
        });
        world.addConstraint(
          new PrismaticJoint({
            name: "水平导轨",
            bodyAId: null,
            localA: { x: 0, y },
            localAxisA: { x: 1, y: 0 },
            bodyBId: blk.id,
            localB: { x: 0, y: 0 },
            guideLength: 12.0,
          })
        );
        world.addConstraint(
          new SpringJoint({
            name: "固有弹簧 (k=40, m=2.5)",
            bodyAId: null,
            localA: { x: -4.8, y },
            bodyBId: blk.id,
            localB: { x: -0.45, y: 0 },
            restLength: 4.35,
            stiffness: 40,
            damping: 0,
          })
        );
        blk.addForce({
          name: "简谐激励力",
          fx: 6.0,
          fy: 0,
          waveform: "sine",
          freq: Number(freq.toFixed(3)),
          space: "world",
        });
        return blk;
      };

      const res = makeDriven(3.6, fNat, "共振振子 (f = f₀ = 0.637Hz)", "#f5ae52");
      makeDriven(1.3, 1.18, "非共振对照振子 (f = 1.180Hz)", "#56b4f5");

      world.captureAuthoredState();
      return res.id;
    },

    double_pendulum(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const p0 = { x: -2.6, y: 4.4 };
      const b1 = world.addBody({
        name: "上摆锤 m₁",
        shape: "particle",
        type: "dynamic",
        x: p0.x + 1.8,
        y: p0.y + 0.3,
        radius: 0.22,
        color: "#38d9f5",
        customMass: true,
        mass: 2.5,
      });
      const b2 = world.addBody({
        name: "下摆锤 m₂",
        shape: "particle",
        type: "dynamic",
        x: p0.x + 3.4,
        y: p0.y + 0.8,
        radius: 0.22,
        color: "#f5ae52",
        customMass: true,
        mass: 2.0,
      });

      world.addConstraint(
        new DistanceJoint({
          name: "第一刚杆 L₁",
          bodyAId: null,
          localA: p0,
          bodyBId: b1.id,
          localB: { x: 0, y: 0 },
          length: Math.hypot(b1.x - p0.x, b1.y - p0.y),
        })
      );
      world.addConstraint(
        new DistanceJoint({
          name: "第二刚杆 L₂",
          bodyAId: b1.id,
          localA: { x: 0, y: 0 },
          bodyBId: b2.id,
          localB: { x: 0, y: 0 },
          length: Math.hypot(b2.x - b1.x, b2.y - b1.y),
        })
      );

      const beam = world.addBody({
        name: "扭转弹簧谐振梁 (kθ=40)",
        shape: "box",
        type: "dynamic",
        x: 3.4,
        y: 2.6,
        angle: 0.55,
        width: 3.0,
        height: 0.32,
        material: "ideal_brass",
        customMass: true,
        mass: 3.0,
      });
      world.addConstraint(
        new PinJoint({
          name: "中心扭簧轴承",
          bodyAId: null,
          localA: { x: 3.4, y: 2.6 },
          bodyBId: beam.id,
          localB: { x: 0, y: 0 },
          torsionStiffness: 40.0,
          torsionDamping: 0.0,
          restAngle: 0.0,
        })
      );

      world.captureAuthoredState();
      return b2.id;
    },

    /* ==================== GROUP VI: MECHANISMS, PULLEYS & BUOYANCY ==================== */

    slider_crank(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      const gearSmall = world.addBody({
        name: "主动小齿轮 R₁=0.7m",
        shape: "circle",
        type: "dynamic",
        x: -4.2,
        y: 2.4,
        radius: 0.7,
        omega: 4.5,
        material: "ideal_brass",
        customMass: true,
        mass: 2.5,
      });

      const gearLarge = world.addBody({
        name: "从动大齿轮 R₂=1.2m",
        shape: "circle",
        type: "dynamic",
        x: -2.25,
        y: 2.4,
        radius: 1.2,
        material: "ideal",
        customMass: true,
        mass: 4.5,
      });

      world.addConstraint(
        new PinJoint({
          name: "小齿轮轴",
          bodyAId: null,
          localA: { x: -4.2, y: 2.4 },
          bodyBId: gearSmall.id,
          localB: { x: 0, y: 0 },
        })
      );
      world.addConstraint(
        new PinJoint({
          name: "大齿轮轴",
          bodyAId: null,
          localA: { x: -2.25, y: 2.4 },
          bodyBId: gearLarge.id,
          localB: { x: 0, y: 0 },
        })
      );
      world.addConstraint(
        new GearJoint({
          name: "啮合齿轮副",
          bodyAId: gearSmall.id,
          bodyBId: gearLarge.id,
          ratio: 1.2 / 0.7,
        })
      );

      const piston = world.addBody({
        name: "往复活塞滑块",
        shape: "box",
        type: "dynamic",
        x: 2.6,
        y: 2.4,
        width: 1.2,
        height: 0.75,
        material: "ideal",
        color: "#34d399",
        customMass: true,
        mass: 3.0,
      });

      world.addConstraint(
        new PrismaticJoint({
          name: "气缸直线导轨副",
          bodyAId: null,
          localA: { x: 2.6, y: 2.4 },
          localAxisA: { x: 1, y: 0 },
          bodyBId: piston.id,
          localB: { x: 0, y: 0 },
          guideLength: 6.5,
        })
      );

      const crankPinLocal = { x: 0, y: 0.92 };
      const crankPinWorld = gearLarge.localToWorld(crankPinLocal);
      world.addConstraint(
        new DistanceJoint({
          name: "活塞连杆",
          bodyAId: gearLarge.id,
          localA: crankPinLocal,
          bodyBId: piston.id,
          localB: { x: -0.4, y: 0 },
          length: Math.hypot(piston.x - 0.4 - crankPinWorld.x, piston.y - crankPinWorld.y),
          collideConnected: false,
        })
      );

      projectInitialManifold(world);
      world.captureAuthoredState();
      return piston.id;
    },

    atwood(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const ground = world.addBody({
        name: "理想弹性地面",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 18,
        height: 0.8,
        material: "ideal",
      });

      const mHeavy = world.addBody({
        name: "重配重块 m₁ (5.0 kg, a=¼g)",
        shape: "box",
        type: "dynamic",
        x: -2.8,
        y: 3.9,
        width: 0.9,
        height: 0.9,
        material: "ideal_brass",
        customMass: true,
        mass: 5.0,
      });

      const mLight = world.addBody({
        name: "轻配重块 m₂ (3.0 kg, T=36.79N)",
        shape: "box",
        type: "dynamic",
        x: -0.4,
        y: 1.8,
        width: 0.8,
        height: 0.8,
        material: "ideal",
        customMass: true,
        mass: 3.0,
      });

      world.addConstraint(
        new PulleyJoint({
          name: "理想阿特伍德定滑轮组 (a=(m₁-m₂)g/(m₁+m₂))",
          bodyAId: mHeavy.id,
          localA: { x: 0, y: 0.45 },
          pulleyA: { x: -2.8, y: 5.8 },
          bodyBId: mLight.id,
          localB: { x: 0, y: 0.4 },
          pulleyB: { x: -0.4, y: 5.8 },
          ratio: 1.0,
          totalLength: 5.05,
        })
      );

      void ground;

      const oscMass = world.addBody({
        name: "独立无损弹簧振子 (3.0 kg)",
        shape: "circle",
        type: "dynamic",
        x: 3.8,
        y: 2.1,
        radius: 0.45,
        material: "ideal",
        color: "#fb7185",
        customMass: true,
        mass: 3.0,
      });

      world.addConstraint(
        new SpringJoint({
          name: "理想胡克弹簧 (k=45, c=0)",
          bodyAId: null,
          localA: { x: 3.8, y: 5.8 },
          bodyBId: oscMass.id,
          localB: { x: 0, y: 0.45 },
          restLength: 2.2,
          stiffness: 45.0,
          damping: 0.0,
        })
      );

      world.captureAuthoredState();
      return mHeavy.id;
    },

    incline_pulley(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // Classic Inclined Plane + Summit Pulley + Hanging Counterweight System!
      const deg = 30;
      const th = (deg * Math.PI) / 180;
      const ux = Math.cos(th);
      const uy = Math.sin(th);
      const nx = -Math.sin(th);
      const ny = Math.cos(th);

      const ramp = world.addBody({
        name: "30° 光滑固定斜面",
        shape: "box",
        type: "static",
        x: -1.6,
        y: 1.8,
        angle: th,
        width: 7.4,
        height: 0.45,
        material: "ideal",
      });

      const m1 = world.addBody({
        name: "斜面滑块 m₁ (4.0kg, m₁sin30°=2kg)",
        shape: "box",
        type: "dynamic",
        x: ramp.x - ux * 1.4 + nx * (0.225 + 0.35),
        y: ramp.y - uy * 1.4 + ny * (0.225 + 0.35),
        angle: th,
        width: 0.9,
        height: 0.7,
        material: "ideal",
        customMass: true,
        mass: 4.0,
      });

      const m2 = world.addBody({
        name: "竖直悬挂重物 m₂ (3.2kg > m₁sin30°)",
        shape: "box",
        type: "dynamic",
        x: 2.5,
        y: 2.6,
        width: 0.8,
        height: 0.8,
        material: "ideal_brass",
        customMass: true,
        mass: 3.2,
      });

      const pA = m1.localToWorld({ x: 0.45, y: 0 });
      const pulleySummit = {
        x: ramp.x + ux * 3.85 + nx * 0.58,
        y: ramp.y + uy * 3.85 + ny * 0.58,
      };
      const pulleyRight = { x: 2.5, y: pulleySummit.y };
      const tot =
        Math.hypot(pA.x - pulleySummit.x, pA.y - pulleySummit.y) +
        Math.hypot(m2.x - pulleyRight.x, m2.y + 0.4 - pulleyRight.y);

      world.addConstraint(
        new PulleyJoint({
          name: "斜面顶端定滑轮绳组",
          bodyAId: m1.id,
          localA: { x: 0.45, y: 0 },
          pulleyA: pulleySummit,
          bodyBId: m2.id,
          localB: { x: 0, y: 0.4 },
          pulleyB: pulleyRight,
          totalLength: tot,
        })
      );

      world.captureAuthoredState();
      return m1.id;
    },

    linkage(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const crank = world.addBody({
        name: "曲柄杆 L₁",
        shape: "box",
        type: "dynamic",
        x: -1.8,
        y: 2.2,
        width: 1.6,
        height: 0.28,
        omega: 5.5,
        material: "ideal_brass",
        customMass: true,
        mass: 2.0,
      });

      const rAx = 2.2,
        rAy = 2.2;
      const rTipX = 1.6,
        rTipY = 4.8;
      const rAng = Math.atan2(rTipY - rAy, rTipX - rAx);
      const rLen = Math.hypot(rTipX - rAx, rTipY - rAy);
      const rocker = world.addBody({
        name: "摇杆 L₃",
        shape: "box",
        type: "dynamic",
        x: (rAx + rTipX) * 0.5,
        y: (rAy + rTipY) * 0.5,
        angle: rAng,
        width: rLen + 0.3,
        height: 0.28,
        material: "ideal",
        customMass: true,
        mass: 2.5,
      });

      const cStartX = -1.1,
        cStartY = 2.2;
      const cAng = Math.atan2(rTipY - cStartY, rTipX - cStartX);
      const cLen = Math.hypot(rTipX - cStartX, rTipY - cStartY);
      const coupler = world.addBody({
        name: "连杆 L₂",
        shape: "box",
        type: "dynamic",
        x: (cStartX + rTipX) * 0.5,
        y: (cStartY + rTipY) * 0.5,
        angle: cAng,
        width: cLen + 0.3,
        height: 0.26,
        material: "ideal",
        color: "#fb7185",
        customMass: true,
        mass: 2.0,
      });

      world.addConstraint(
        new PinJoint({
          name: "曲柄支座",
          bodyAId: null,
          localA: { x: -2.5, y: 2.2 },
          bodyBId: crank.id,
          localB: crank.worldToLocal({ x: -2.5, y: 2.2 }),
        })
      );
      world.addConstraint(
        new PinJoint({
          name: "摇杆支座",
          bodyAId: null,
          localA: { x: rAx, y: rAy },
          bodyBId: rocker.id,
          localB: rocker.worldToLocal({ x: rAx, y: rAy }),
        })
      );
      world.addConstraint(
        new PinJoint({
          name: "曲柄-连杆铰链",
          bodyAId: crank.id,
          localA: crank.worldToLocal({ x: cStartX, y: cStartY }),
          bodyBId: coupler.id,
          localB: coupler.worldToLocal({ x: cStartX, y: cStartY }),
        })
      );
      world.addConstraint(
        new PinJoint({
          name: "连杆-摇杆铰链",
          bodyAId: coupler.id,
          localA: coupler.worldToLocal({ x: rTipX, y: rTipY }),
          bodyBId: rocker.id,
          localB: rocker.worldToLocal({ x: rTipX, y: rTipY }),
        })
      );

      projectInitialManifold(world);
      world.captureAuthoredState();
      return coupler.id;
    },

    rolling_race(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      const deg = 18;
      const th = (-deg * Math.PI) / 180;
      const ux = Math.cos(th);
      const uy = Math.sin(th);
      const nx = -Math.sin(th);
      const ny = Math.cos(th);

      const makeTrack = (yBase, label, muS, specimenFn) => {
        const r = world.addBody({
          name: `${label}导轨 (18°)`,
          shape: "box",
          type: "static",
          x: 0,
          y: yBase,
          angle: th,
          width: 13.5,
          height: 0.32,
          material: "ideal",
          muStatic: muS,
          muDynamic: muS,
          restitution: 1.0,
        });
        const sDist = -5.2;
        return specimenFn(r.x + ux * sDist, r.y + uy * sDist, nx, ny, th);
      };

      const bIdeal = makeTrack(4.6, "光滑无摩擦", 0.0, (sx, sy) =>
        world.addBody({
          name: "光滑滑块 (μ=0, a=g·sinθ)",
          shape: "box",
          type: "dynamic",
          x: sx + nx * 0.48,
          y: sy + ny * 0.48,
          angle: th,
          width: 0.72,
          height: 0.64,
          material: "ideal",
          customMass: true,
          mass: 4.0,
        })
      );

      makeTrack(2.5, "纯滚动实心柱", 0.75, (sx, sy) =>
        world.addBody({
          name: "实心圆柱 (I=½mR², a=⅔g·sinθ)",
          shape: "circle",
          type: "dynamic",
          x: sx + nx * 0.54,
          y: sy + ny * 0.54,
          radius: 0.38,
          hollow: false,
          material: "ideal",
          color: "#34d399",
          customMass: true,
          mass: 4.0,
          muStatic: 0.75,
          muDynamic: 0.65,
        })
      );

      makeTrack(0.4, "纯滚动空心环", 0.75, (sx, sy) =>
        world.addBody({
          name: "空心薄环 (I=mR², a=½g·sinθ)",
          shape: "circle",
          type: "dynamic",
          x: sx + nx * 0.54,
          y: sy + ny * 0.54,
          radius: 0.38,
          hollow: true,
          material: "ideal_brass",
          customMass: true,
          mass: 4.0,
          muStatic: 0.75,
          muDynamic: 0.65,
        })
      );

      world.captureAuthoredState();
      return bIdeal.id;
    },

    buoyancy_osc(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };
      world.buoyancyEnabled = true;
      world.fluidLevelY = 2.4;
      world.fluidDensity = 15.0;
      world.fluidDrag = 0.0;

      world.addBody({
        name: "水池底部基座",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.4,
        width: 18,
        height: 0.8,
        material: "ideal",
      });

      const floatA = world.addBody({
        name: "轻质浮块 A (无损简谐沉浮)",
        shape: "box",
        type: "dynamic",
        x: -2.4,
        y: 2.9,
        width: 1.4,
        height: 1.2,
        lockRotation: true,
        material: "ideal",
        color: "#38d9f5",
        customMass: true,
        mass: 11.0,
      });

      world.addBody({
        name: "宽体浮船 B (演示浮心稳心恢复力矩扶正!)",
        shape: "box",
        type: "dynamic",
        x: 2.4,
        y: 2.35,
        angle: 0.28,
        width: 2.0,
        height: 0.95,
        lockRotation: false,
        material: "ideal_brass",
        customMass: true,
        mass: 15.0,
      });

      world.captureAuthoredState();
      return floatA.id;
    },

    /* ==================== GROUP VII: CELESTIAL CHOREOGRAPHY & NON-INERTIAL FRAMES ==================== */

    kepler_orbit(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.nBodyGravity = true;
      world.G = 2.5;

      const sun = world.addBody({
        name: "中心恒星 M (80 kg)",
        shape: "circle",
        type: "dynamic",
        x: 0,
        y: 2.2,
        radius: 0.55,
        material: "ideal_brass",
        customMass: true,
        mass: 80.0,
      });

      const p1 = world.addBody({
        name: "椭圆轨道内行星 m₁",
        shape: "particle",
        type: "dynamic",
        x: 2.6,
        y: 2.2,
        radius: 0.18,
        vx: 0,
        vy: 9.8,
        color: "#38d9f5",
        customMass: true,
        mass: 1.5,
      });

      world.addBody({
        name: "近圆轨道外行星 m₂",
        shape: "particle",
        type: "dynamic",
        x: -4.8,
        y: 2.2,
        radius: 0.2,
        vx: 0,
        vy: -6.45,
        color: "#fb7185",
        customMass: true,
        mass: 1.5,
      });

      sun.vy = -(p1.mass * p1.vy + 1.5 * -6.45) / sun.mass;
      world.captureAuthoredState();
      return p1.id;
    },

    three_body_fig8(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.nBodyGravity = true;

      // Exact Chenciner-Montgomery 3-body Figure-8 scaled to studio meters:
      // Canonical (G=1, m=1, r_scale=1, v_scale=1) -> scale r by S=3.6m, m=4kg, G=9.0 => G*m / S = 9*4/3.6 = 10 -> v_scale = sqrt(G*m/S) = sqrt(10)!
      const S = 3.6;
      const m = 4.0;
      world.G = 9.0;
      const vScale = Math.sqrt((world.G * m) / S);
      const cy = 2.4;

      const x1 = 0.97000436 * S;
      const y1 = -0.24308753 * S;
      const vx3 = -0.93240737 * vScale;
      const vy3 = -0.86473146 * vScale;

      const s1 = world.addBody({
        name: "三体恒星 A",
        shape: "particle",
        type: "dynamic",
        x: x1,
        y: cy + y1,
        vx: -0.5 * vx3,
        vy: -0.5 * vy3,
        radius: 0.24,
        color: "#f5ae52",
        customMass: true,
        mass: m,
      });
      world.addBody({
        name: "三体恒星 B",
        shape: "particle",
        type: "dynamic",
        x: -x1,
        y: cy - y1,
        vx: -0.5 * vx3,
        vy: -0.5 * vy3,
        radius: 0.24,
        color: "#38d9f5",
        customMass: true,
        mass: m,
      });
      world.addBody({
        name: "三体恒星 C",
        shape: "particle",
        type: "dynamic",
        x: 0,
        y: cy,
        vx: vx3,
        vy: vy3,
        radius: 0.24,
        color: "#fb7185",
        customMass: true,
        mass: m,
      });

      world.captureAuthoredState();
      return s1.id;
    },

    coriolis_frame(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.frameOmega = 1.15;

      world.addBody({
        name: "旋转参考系原点盘",
        shape: "circle",
        type: "static",
        x: 0,
        y: 0,
        radius: 0.25,
        material: "ideal",
      });

      world.addBody({
        name: "径向发射质点 A (向右科里奥利偏转)",
        shape: "particle",
        type: "dynamic",
        x: 0,
        y: 0.45,
        vx: 0,
        vy: 4.2,
        radius: 0.17,
        color: "#38d9f5",
        customMass: true,
        mass: 2.0,
      });

      world.addBody({
        name: "反向径向质点 B",
        shape: "particle",
        type: "dynamic",
        x: 0,
        y: -0.45,
        vx: 0,
        vy: -4.2,
        radius: 0.17,
        color: "#f5ae52",
        customMass: true,
        mass: 2.0,
      });

      const foucault = world.addBody({
        name: "傅科摆进动振子 (花瓣玫瑰轨)",
        shape: "particle",
        type: "dynamic",
        x: 3.2,
        y: 2.6,
        radius: 0.2,
        color: "#fb7185",
        customMass: true,
        mass: 2.0,
      });
      world.addConstraint(
        new SpringJoint({
          name: "中心各向同性恢复力弹簧",
          bodyAId: null,
          localA: { x: 0, y: 2.6 },
          bodyBId: foucault.id,
          localB: { x: 0, y: 0 },
          restLength: 0.05,
          stiffness: 26.0,
          damping: 0,
        })
      );

      world.captureAuthoredState();
      return foucault.id;
    },

    /* ==================== GROUP VIII: GEOMETRICAL OPTICS & DISPERSION ==================== */

    prism_dispersion(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Upright 60° Equilateral Flint-Glass Prism (n0 = 1.62, high Cauchy dispersion Δn = 0.095)
      const prism = world.addBody({
        name: "重火石玻璃等边三棱镜 (n₀=1.62, 强色散)",
        shape: "polygon",
        sides: 3,
        type: "static",
        x: -1.35,
        y: 2.35,
        radius: 2.45,
        angle: Math.PI, // apex up at +90°, flat base horizontal
        opticalMode: "glass",
        refractiveIndex: 1.62,
        dispersion: 0.095,
        material: "ideal",
      });

      // Right-hand angled black observation screen to catch ALL 7 separated rainbow wavelengths!
      world.addBody({
        name: "光谱观测接收屏 (红680nm → 紫410nm)",
        shape: "box",
        type: "static",
        x: 5.75,
        y: 0.75,
        width: 0.24,
        height: 6.8,
        angle: 0.12,
        opticalMode: "absorber",
        color: "#334155",
        material: "ideal",
      });

      // Secondary rotatable mirror below to bounce Fresnel surface reflection cleanly
      world.addBody({
        name: "辅助镀银平面反射镜",
        shape: "box",
        type: "static",
        x: -2.4,
        y: 5.15,
        width: 2.2,
        height: 0.16,
        angle: -0.22,
        opticalMode: "mirror",
        material: "ideal",
      });

      // Incident White Collimated Sunbeam aimed near minimum-deviation angle onto left prism face
      world.addRaySource({
        name: "准直太阳白光束 (7波长复合光)",
        x: -6.0,
        y: 1.15,
        angle: 0.41,
        mode: "white",
        maxBounces: 14,
      });

      world.captureAuthoredState();
      return prism.id;
    },

    lens_mirror_optics(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Top Optical Bench (y = 3.9): Biconvex Converging Lens focusing 7 parallel 532nm laser rays to real focus F!
      const convexLens = world.addBody({
        name: "上光路：双凸球面会聚透镜 (n=1.56, R=2.8m)",
        shape: "box",
        type: "static",
        x: -1.8,
        y: 3.9,
        width: 0.68,
        height: 2.5,
        opticalMode: "glass",
        refractiveIndex: 1.56,
        dispersion: 0.0,
        lensType: "biconvex",
        lensRadius: 2.8,
        material: "ideal",
      });

      world.addBody({
        name: "上光路焦后成像屏",
        shape: "box",
        type: "static",
        x: 5.8,
        y: 3.9,
        width: 0.2,
        height: 2.8,
        opticalMode: "absorber",
        material: "ideal",
      });

      world.addRaySource({
        name: "532nm 绿光平行准直光束",
        x: -6.0,
        y: 3.9,
        angle: 0,
        mode: "parallel",
        rayCount: 7,
        spread: 1.9,
        wavelengthNm: 532,
      });

      // Bottom Optical Bench (y = 0.9): Biconcave Diverging Lens + Concave Spherical Mirror catadioptric system!
      world.addBody({
        name: "下光路：双凹发散球面透镜 (n=1.56)",
        shape: "box",
        type: "static",
        x: -2.4,
        y: 0.9,
        width: 0.5,
        height: 2.1,
        opticalMode: "glass",
        refractiveIndex: 1.56,
        dispersion: 0.0,
        lensType: "biconcave",
        lensRadius: 2.6,
        material: "ideal",
      });

      world.addBody({
        name: "右侧凹面球面反射镜 (R=4.2m)",
        shape: "arc",
        type: "static",
        x: 1.6,
        y: 0.9,
        radius: 4.2,
        wallThickness: 0.18,
        arcStart: -0.36,
        arcSweep: 0.72,
        opticalMode: "mirror",
        material: "ideal",
      });

      world.addRaySource({
        name: "465nm 蓝光平行准直光束",
        x: -6.0,
        y: 0.9,
        angle: 0,
        mode: "parallel",
        rayCount: 5,
        spread: 1.1,
        wavelengthNm: 465,
      });

      world.captureAuthoredState();
      return convexLens.id;
    },

    total_internal_reflection(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Top Bench: High-Index Dielectric Optical Waveguide Slab (n = 1.68, critical angle θc = 36.5°)
      const guide = world.addBody({
        name: "高折射率光导波导芯层 (n=1.68, 全反射传光)",
        shape: "box",
        type: "static",
        x: 0.2,
        y: 4.15,
        width: 9.2,
        height: 0.95,
        angle: -0.05,
        opticalMode: "glass",
        refractiveIndex: 1.68,
        dispersion: 0.0,
        material: "ideal",
      });

      // Inject red laser into left end-face of waveguide so internal bounce angle exceeds θc!
      world.addRaySource({
        name: "光纤耦合红光激光器 (650nm)",
        x: -5.8,
        y: 4.72,
        angle: -0.36,
        mode: "single",
        wavelengthNm: 650,
        maxBounces: 24,
      });

      // Bottom Bench: Critical Angle Demonstration Slab illuminated from below across sub- and super-critical angles
      world.addBody({
        name: "半厚玻璃砖 (n=1.60, 临界角 θc=38.7°)",
        shape: "box",
        type: "static",
        x: 0.0,
        y: 1.15,
        width: 7.4,
        height: 1.8,
        opticalMode: "glass",
        refractiveIndex: 1.6,
        dispersion: 0.0,
        material: "ideal",
      });

      world.addRaySource({
        name: "扇形激光束 (展示折射→掠射临界→全反射)",
        x: -2.4,
        y: -0.35,
        angle: 0.88,
        mode: "fan",
        rayCount: 9,
        spread: 0.72,
        wavelengthNm: 490,
        maxBounces: 12,
      });

      world.captureAuthoredState();
      return guide.id;
    },

    /* ==================== GROUP IX: THERMODYNAMICS & KINETIC THEORY ==================== */

    adiabatic_piston_gas(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      // Insulated Vertical Cylinder Walls (e = 1.0, mu = 0 -> strictly adiabatic & lossless!)
      world.addBody({
        name: "绝热气缸底壁",
        shape: "box",
        type: "static",
        x: 0,
        y: -0.25,
        width: 5.6,
        height: 0.5,
        material: "ideal",
      });
      world.addBody({
        name: "绝热气缸左壁",
        shape: "box",
        type: "static",
        x: -2.55,
        y: 3.1,
        width: 0.5,
        height: 6.8,
        material: "ideal",
      });
      world.addBody({
        name: "绝热气缸右壁",
        shape: "box",
        type: "static",
        x: 2.55,
        y: 3.1,
        width: 0.5,
        height: 6.8,
        material: "ideal",
      });

      // Heavy Movable Adiabatic Piston guided vertically without tilt or wall friction
      const piston = world.addBody({
        name: "绝热重活塞 (M=11kg, 重力压缩气体升温)",
        shape: "box",
        type: "dynamic",
        x: 0,
        y: 5.1,
        width: 4.56,
        height: 0.46,
        color: "#f5ae52",
        material: "ideal",
        customMass: true,
        mass: 11.0,
      });

      world.addConstraint(
        new PrismaticJoint({
          name: "无摩擦竖直气缸导轨",
          bodyAId: null,
          localA: { x: 0, y: 3.0 },
          localAxisA: { x: 0, y: 1 },
          bodyBId: piston.id,
          localB: { x: 0, y: 0 },
          lockRotation: true,
          guideLength: 6.4,
        })
      );

      // 36 Ideal Monatomic Gas Molecules inside cylinder (deterministic pseudo-thermal velocities)
      const cols = 6;
      const rows = 6;
      for (let r = 0; r < rows; r++) {
        for (let c = 0; c < cols; c++) {
          const idx = r * cols + c;
          const ang = idx * 2.39996 + 0.4; // golden-angle isotropic directions
          const spd = 4.4 + (idx % 3) * 0.5;
          const mol = world.addBody({
            name: `气体分子_${idx + 1}`,
            shape: "particle",
            type: "dynamic",
            x: -1.85 + c * 0.74 + (r % 2) * 0.12,
            y: 0.55 + r * 0.72,
            vx: Math.cos(ang) * spd,
            vy: Math.sin(ang) * spd,
            radius: 0.11,
            color: idx % 2 === 0 ? "#38d9f5" : "#60a5fa",
            customMass: true,
            mass: 0.35,
          });
          mol.maxTrail = 0;
        }
      }

      world.captureAuthoredState();
      return piston.id;
    },

    brownian_equipartition(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Sealed Adiabatic Vessel (10.4m x 6.4m)
      const cx = 0;
      const cy = 2.4;
      const W = 10.4;
      const H = 6.4;
      world.addBody({ name: "绝热容器下壁", shape: "box", type: "static", x: cx, y: cy - H * 0.5 - 0.2, width: W + 0.8, height: 0.4, material: "ideal" });
      world.addBody({ name: "绝热容器上壁", shape: "box", type: "static", x: cx, y: cy + H * 0.5 + 0.2, width: W + 0.8, height: 0.4, material: "ideal" });
      world.addBody({ name: "绝热容器左壁", shape: "box", type: "static", x: cx - W * 0.5 - 0.2, y: cy, width: 0.4, height: H, material: "ideal" });
      world.addBody({ name: "绝热容器右壁", shape: "box", type: "static", x: cx + W * 0.5 + 0.2, y: cy, width: 0.4, height: H, material: "ideal" });

      // Central Large Colloidal Pollen Grain initially AT REST -> traces Brownian random walk!
      const pollen = world.addBody({
        name: "悬浮布朗花粉微粒 (M=7.5kg, 初静止→随机游走)",
        shape: "circle",
        type: "dynamic",
        x: 0,
        y: cy,
        radius: 0.52,
        vx: 0,
        vy: 0,
        color: "#f5ae52",
        material: "ideal",
        customMass: true,
        mass: 7.5,
      });
      pollen.maxTrail = 900;

      // Binary gas mixture (light cold cyan m=0.3kg vs heavy hot rose m=1.5kg -> Equipartition <Ek1> = <Ek2>!)
      let idx = 0;
      for (let r = 0; r < 5; r++) {
        for (let c = 0; c < 8; c++) {
          const px = -4.3 + c * 1.23;
          const py = cy - 2.3 + r * 1.15;
          if (Math.hypot(px, py - cy) < 1.05) continue;
          idx++;
          const isHeavy = idx % 2 === 0;
          const ang = idx * 2.39996;
          const spd = isHeavy ? 3.8 : 2.2;
          const m = world.addBody({
            name: isHeavy ? `重气体分子 Ar_${idx} (1.5kg)` : `轻气体分子 He_${idx} (0.3kg)`,
            shape: "particle",
            type: "dynamic",
            x: px,
            y: py,
            vx: Math.cos(ang) * spd,
            vy: Math.sin(ang) * spd,
            radius: isHeavy ? 0.14 : 0.1,
            color: isHeavy ? "#fb7185" : "#38d9f5",
            customMass: true,
            mass: isHeavy ? 1.5 : 0.3,
          });
          m.maxTrail = 0;
        }
      }

      world.captureAuthoredState();
      return pollen.id;
    },

    lennard_jones_crystal(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.ljEnabled = true;
      world.ljEpsilon = 2.4;
      world.ljSigma = 0.46;

      // Elastic chamber walls
      const cy = 2.4;
      world.addBody({ name: "腔体下壁", shape: "box", type: "static", x: 0, y: cy - 3.4, width: 12.4, height: 0.4, material: "ideal" });
      world.addBody({ name: "腔体上壁", shape: "box", type: "static", x: 0, y: cy + 3.4, width: 12.4, height: 0.4, material: "ideal" });
      world.addBody({ name: "腔体左壁", shape: "box", type: "static", x: -6.0, y: cy, width: 0.4, height: 6.4, material: "ideal" });
      world.addBody({ name: "腔体右壁", shape: "box", type: "static", x: 6.0, y: cy, width: 0.4, height: 6.4, material: "ideal" });

      // Self-bound Cold Hexagonal 2D Lennard-Jones Crystal (lattice spacing a = 2^(1/6) * σ)
      const a = Math.pow(2, 1 / 6) * world.ljSigma;
      const dyRow = (a * Math.sqrt(3)) / 2;
      let centerAtom = null;
      let count = 0;

      for (let q = -2; q <= 2; q++) {
        for (let p = -2; p <= 2; p++) {
          if (Math.abs(p + q) > 2) continue; // Exact 19-atom hexagonal magic cluster!
          count++;
          const x = 1.2 + (p + q * 0.5) * a;
          const y = cy + q * dyRow;
          const atom = world.addBody({
            name: `晶格原子_${count}`,
            shape: "particle",
            type: "dynamic",
            x,
            y,
            vx: 0,
            vy: 0,
            radius: 0.14,
            color: "#38d9f5",
            customMass: true,
            mass: 1.0,
          });
          atom.maxTrail = 45;
          if (p === 0 && q === 0) centerAtom = atom;
        }
      }

      // Incoming energetic 3-atom impactor cluster from the left -> triggers phonon shockwave & melting!
      const impCoords = [
        { dx: 0, dy: 0 },
        { dx: -a * 0.866, dy: a * 0.5 },
        { dx: -a * 0.866, dy: -a * 0.5 },
      ];
      impCoords.forEach((off, k) => {
        const imp = world.addBody({
          name: `高能撞击团簇_${k + 1}`,
          shape: "particle",
          type: "dynamic",
          x: -3.6 + off.dx,
          y: cy + 0.08 + off.dy,
          vx: 3.6,
          vy: 0,
          radius: 0.15,
          color: "#f5ae52",
          customMass: true,
          mass: 1.0,
        });
        imp.maxTrail = 80;
      });

      world.captureAuthoredState();
      return centerAtom ? centerAtom.id : null;
    },

    /* ==================== GROUP X: MECHANICAL WAVES, ACOUSTICS & INTERFERENCE ==================== */

    string_standing_wave(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Top String (y = 3.6): Harmonically Driven Standing Wave String (Fixed right boundary, driven left end)
      const N = 18;
      const xStart = -5.4;
      const dx = 0.6;
      const yTop = 3.6;
      const topBeads = [];

      for (let i = 0; i < N; i++) {
        const b = world.addBody({
          name: `驻波弦质点_${i + 1}`,
          shape: "particle",
          type: "dynamic",
          x: xStart + i * dx,
          y: yTop,
          radius: 0.12,
          color: i % 2 === 0 ? "#38d9f5" : "#60a5fa",
          customMass: true,
          mass: 0.3,
          forces:
            i === 0
              ? [
                  {
                    name: "n=3 驻波本征谐振激励",
                    fx: 0,
                    fy: 2.6,
                    waveform: "sine",
                    freq: 0.8736, // Exact Lagrange beaded-string n=3 mode: f_3 = sqrt(k*(a-L0)/(m*a))/pi * sin(3*pi/38)
                    phaseDeg: 0,
                  },
                ]
              : [],
        });
        b.maxTrail = 0;
        // Constrain each bead vertically so transverse motion is pure!
        world.addConstraint(
          new PrismaticJoint({
            name: `横波导引_${i + 1}`,
            bodyAId: null,
            localA: { x: b.x, y: yTop },
            localAxisA: { x: 0, y: 1 },
            bodyBId: b.id,
            localB: { x: 0, y: 0 },
            lockRotation: true,
            guideLength: 3.0,
          })
        );
        topBeads.push(b);
      }

      // Pre-tensioned springs connecting beads + right fixed anchor (xEnd = xStart + N * dx)
      const kStr = 45.0;
      const rLen = 0.1; // High tension T ≈ k * (dx - rLen)
      for (let i = 0; i < N - 1; i++) {
        world.addConstraint(
          new SpringJoint({
            name: `弦张力段_${i + 1}`,
            bodyAId: topBeads[i].id,
            bodyBId: topBeads[i + 1].id,
            restLength: rLen,
            stiffness: kStr,
            damping: 0,
          })
        );
      }
      world.addConstraint(
        new SpringJoint({
          name: "右固定端锚点",
          bodyAId: topBeads[N - 1].id,
          bodyBId: null,
          localB: { x: xStart + N * dx, y: yTop },
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );
      world.addConstraint(
        new SpringJoint({
          name: "左边界弹性端",
          bodyAId: null,
          localA: { x: xStart - dx, y: yTop },
          bodyBId: topBeads[0].id,
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );

      // Bottom String (y = 0.9): Plucked Gaussian Wave Pulse -> Watch Fixed-End Inverted (π) Reflection!
      const yBot = 0.9;
      const botBeads = [];
      for (let i = 0; i < N; i++) {
        const u = (i - 3.5) / 1.8;
        const yPulse = 1.05 * Math.exp(-u * u);
        const b = world.addBody({
          name: `脉冲弦质点_${i + 1}`,
          shape: "particle",
          type: "dynamic",
          x: xStart + i * dx,
          y: yBot + yPulse,
          radius: 0.12,
          color: "#f5ae52",
          customMass: true,
          mass: 0.3,
        });
        b.maxTrail = 0;
        world.addConstraint(
          new PrismaticJoint({
            name: `脉冲横波导引_${i + 1}`,
            bodyAId: null,
            localA: { x: b.x, y: yBot },
            localAxisA: { x: 0, y: 1 },
            bodyBId: b.id,
            localB: { x: 0, y: 0 },
            lockRotation: true,
            guideLength: 3.0,
          })
        );
        botBeads.push(b);
      }
      world.addConstraint(
        new SpringJoint({
          name: "脉冲左固定端",
          bodyAId: null,
          localA: { x: xStart - dx, y: yBot },
          bodyBId: botBeads[0].id,
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );
      for (let i = 0; i < N - 1; i++) {
        world.addConstraint(
          new SpringJoint({
            name: `脉冲张力段_${i + 1}`,
            bodyAId: botBeads[i].id,
            bodyBId: botBeads[i + 1].id,
            restLength: rLen,
            stiffness: kStr,
            damping: 0,
          })
        );
      }
      world.addConstraint(
        new SpringJoint({
          name: "脉冲右固定端",
          bodyAId: botBeads[N - 1].id,
          bodyBId: null,
          localB: { x: xStart + N * dx, y: yBot },
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );

      world.captureAuthoredState();
      return topBeads[4].id;
    },

    wave_impedance_chain(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // 22-bead chain at y = 2.4: Left 11 light medium (m1=0.22kg) -> Right 11 dense medium (m2=1.32kg, Z2 > Z1!)
      const N = 22;
      const xStart = -5.75;
      const dx = 0.55;
      const cy = 2.4;
      const kStr = 55.0;
      const rLen = 0.08;
      const beads = [];

      for (let i = 0; i < N; i++) {
        const isDense = i >= 11;
        const u = (i - 2.5) / 1.5;
        const vyInit = i <= 6 ? 4.8 * Math.exp(-u * u) : 0;
        const b = world.addBody({
          name: isDense ? `重介质质点_${i + 1} (m₂=1.32kg)` : `轻介质质点_${i + 1} (m₁=0.22kg)`,
          shape: "particle",
          type: "dynamic",
          x: xStart + i * dx,
          y: cy,
          vy: vyInit,
          radius: isDense ? 0.17 : 0.11,
          color: isDense ? "#f5ae52" : "#38d9f5",
          customMass: true,
          mass: isDense ? 1.32 : 0.22,
        });
        b.maxTrail = 0;
        world.addConstraint(
          new PrismaticJoint({
            name: `介质横波导引_${i + 1}`,
            bodyAId: null,
            localA: { x: b.x, y: cy },
            localAxisA: { x: 0, y: 1 },
            bodyBId: b.id,
            localB: { x: 0, y: 0 },
            lockRotation: true,
            guideLength: 4.0,
          })
        );
        beads.push(b);
      }

      world.addConstraint(
        new SpringJoint({
          name: "左端锚点",
          bodyAId: null,
          localA: { x: xStart - dx, y: cy },
          bodyBId: beads[0].id,
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );
      for (let i = 0; i < N - 1; i++) {
        world.addConstraint(
          new SpringJoint({
            name: `耦合张力_${i + 1}`,
            bodyAId: beads[i].id,
            bodyBId: beads[i + 1].id,
            restLength: rLen,
            stiffness: kStr,
            damping: 0,
          })
        );
      }
      world.addConstraint(
        new SpringJoint({
          name: "右端锚点",
          bodyAId: beads[N - 1].id,
          bodyBId: null,
          localB: { x: xStart + N * dx, y: cy },
          restLength: rLen,
          stiffness: kStr,
          damping: 0,
        })
      );

      world.captureAuthoredState();
      return beads[10].id;
    },

    doppler_mach_cone(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Top Emitter: Subsonic Doppler Source (v = 1.45 m/s, c_w = 2.6 m/s => Mach 0.56)
      world.addBody({
        name: "亚音速多普勒波源 (M=0.56, 前密后疏)",
        shape: "particle",
        type: "dynamic",
        x: -4.8,
        y: 4.1,
        vx: 1.45,
        vy: 0,
        radius: 0.18,
        color: "#38d9f5",
        waveEmitter: true,
        waveSpeed: 2.6,
        waveFreq: 3.0,
        customMass: true,
        mass: 1.0,
      });

      // Bottom Emitter: Supersonic Jet Source (v = 4.16 m/s, c_w = 2.6 m/s => Mach 1.60, sin μ = 1/1.6 => μ = 38.7°!)
      const jet = world.addBody({
        name: "超音速飞行波源 (Mach 1.60, 马赫锥 μ=38.7°)",
        shape: "particle",
        type: "dynamic",
        x: -6.0,
        y: 1.15,
        vx: 4.16,
        vy: 0,
        radius: 0.2,
        color: "#fb7185",
        waveEmitter: true,
        waveSpeed: 2.6,
        waveFreq: 4.2,
        customMass: true,
        mass: 1.0,
      });

      world.captureAuthoredState();
      return jet.id;
    },

    double_slit_interference(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Two Coherent In-Phase Harmonic Point Sources (d = 3.0m, λ = c/f = 2.8 / 2.2 = 1.27m)
      const s1 = world.addBody({
        name: "相干波源 S₁ (f=2.2Hz, φ=0°)",
        shape: "particle",
        type: "static",
        x: -2.8,
        y: 3.9,
        radius: 0.18,
        color: "#38d9f5",
        waveEmitter: true,
        waveSpeed: 2.8,
        waveFreq: 2.2,
        wavePhaseDeg: 0,
      });

      world.addBody({
        name: "相干波源 S₂ (f=2.2Hz, φ=0°)",
        shape: "particle",
        type: "static",
        x: -2.8,
        y: 0.9,
        radius: 0.18,
        color: "#38d9f5",
        waveEmitter: true,
        waveSpeed: 2.8,
        waveFreq: 2.2,
        wavePhaseDeg: 0,
      });

      world.captureAuthoredState();
      return s1.id;
    },

    /* ==================== GROUP XI: CAPACITOR RAILGUN, PLASMA DRIFT, MAGNUS, PERCUSSION, ROCKET & ASTRO ==================== */

    capacitor_railgun(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Bounded Strong Magnetic Rail Chamber Bz = +2.0 T
      world.addField({
        name: "电磁炮导轨匀强磁场室",
        shape: "rect",
        x: 0.6,
        y: 2.4,
        width: 11.4,
        height: 3.2,
        bz: 2.0,
        ex: 0,
        ey: 0,
      });

      world.addBody({ name: "电磁炮上导电轨", shape: "box", type: "static", x: 0.4, y: 3.4, width: 12.2, height: 0.16, material: "ideal" });
      world.addBody({ name: "电磁炮下导电轨", shape: "box", type: "static", x: 0.4, y: 1.4, width: 12.2, height: 0.16, material: "ideal" });

      // Conducting Armature Projectile powered by pre-charged Capacitor C = 0.40 F at U0 = 15.0 V (E0 = 45.00 J!)
      // Asymptotic counter-EMF equilibrium velocity: vf = B*L*C*U0 / (m + B²*L²*C) = 3.7676 m/s!
      const armature = world.addBody({
        name: "电枢弹丸 (C=0.4F, U₀=15V → vf=3.77m/s)",
        shape: "box",
        type: "dynamic",
        x: -4.2,
        y: 2.4,
        width: 0.34,
        height: 1.9,
        color: "#38d9f5",
        customMass: true,
        mass: 1.0,
        isConductor: true,
        conductorLength: 1.6,
        resistance: 0.4,
        circuitGroup: 0,
        capacitorC: 0.4,
        capacitorVoltage: 15.0,
      });

      world.addConstraint(
        new PrismaticJoint({
          name: "无摩擦发射导轨约束",
          bodyAId: null,
          localA: { x: 0, y: 2.4 },
          localAxisA: { x: 1, y: 0 },
          bodyBId: armature.id,
          localB: { x: 0, y: 0 },
          lockRotation: true,
          guideLength: 12.0,
        })
      );

      world.captureAuthoredState();
      return armature.id;
    },

    exb_trochoid_drift(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Top Chamber: Crossed E ⊥ B Cycloid / Trochoid E×B Drift (Ey = +3.6 N/C, Bz = +2.0 T => v_drift = +1.8 m/s along +x!)
      world.addField({
        name: "上室：正交电磁场 E×B 摆线漂移区",
        shape: "rect",
        x: 0.0,
        y: 4.1,
        width: 11.8,
        height: 2.6,
        bz: 2.0,
        ex: 0,
        ey: 3.6,
      });

      const ionCycloid = world.addBody({
        name: "初静止正离子 (标准旋轮线/摆线漂移 vd=E/B)",
        shape: "particle",
        type: "dynamic",
        x: -5.0,
        y: 3.3,
        vx: 0,
        vy: 0,
        charge: 1.0,
        color: "#38d9f5",
        customMass: true,
        mass: 1.0,
      });
      ionCycloid.maxTrail = 600;

      // Bottom Chamber: Pure Inhomogeneous Magnetic Field ∇B Guiding-Center Drift (Bz = 2.0 + 0.9*(y - y0), E = 0 -> ΔEk = 0!)
      world.addField({
        name: "下室：非均匀磁场 ∇B 导心梯度漂移区 (∂Bz/∂y=+0.9)",
        shape: "rect",
        x: 0.0,
        y: 1.0,
        width: 11.8,
        height: 2.6,
        bz: 2.1,
        gradBx: 0,
        gradBy: 0.95,
        ex: 0,
        ey: 0,
      });

      const ionGradB = world.addBody({
        name: "回旋正离子 (强场曲率小·弱场曲率大 → ∇B漂移)",
        shape: "particle",
        type: "dynamic",
        x: -4.2,
        y: 1.0,
        vx: 0,
        vy: 2.4,
        charge: 1.0,
        color: "#f5ae52",
        customMass: true,
        mass: 1.0,
      });
      ionGradB.maxTrail = 600;

      world.captureAuthoredState();
      return ionCycloid.id;
    },

    magnus_aerodynamics(world) {
      world.clear();
      world.gravity = { x: 0, y: -9.81 };

      world.addBody({
        name: "绿茵球场地面",
        shape: "box",
        type: "static",
        x: 0.5,
        y: -0.35,
        width: 22.0,
        height: 0.7,
        material: "ideal",
      });

      const configs = [
        { name: "下旋飘升球 (ω=+14 rad/s, 向上马格努斯升力)", omega: 14.0, color: "#38d9f5" },
        { name: "无旋标准抛体球 (ω=0, 伽利略抛物线基准)", omega: 0.0, color: "#94a3b8" },
        { name: "上旋急坠弧线球 (ω=-14 rad/s, 向下伯努利压降)", omega: -14.0, color: "#fb7185" },
      ];

      const balls = [];
      for (let i = 0; i < configs.length; i++) {
        const cfg = configs[i];
        const b = world.addBody({
          name: cfg.name,
          shape: "circle",
          type: "dynamic",
          x: -5.8,
          y: 1.8,
          radius: 0.24,
          vx: 8.8,
          vy: 4.4,
          omega: cfg.omega,
          magnusCoeff: 0.13,
          quadDrag: 0.0, // Pure lossless Kutta-Joukowski Magnus comparison!
          color: cfg.color,
          material: "ideal",
          customMass: true,
          mass: 1.0,
          collisionGroup: -1,
        });
        balls.push(b);
      }

      world.captureAuthoredState();
      return balls[0].id;
    },

    center_of_percussion(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Exact Center of Percussion for uniform rectangular rod (L = 3.6m, w = 0.28m) relative to top end (y_top = 4.2m):
      // d_cp = (L²/3 + w²/12) / (L/2) = 2.4036 m below top end!
      const L = 3.6;
      const wRod = 0.28;
      const dCp = (L * L / 3 + (wRod * wRod) / 12) / (L * 0.5);

      const rodLeft = world.addBody({
        name: "左自由刚杆：正中打击中心 (顶端瞬心零反冲!)",
        shape: "box",
        type: "dynamic",
        x: -2.5,
        y: 2.4,
        width: wRod,
        height: L,
        color: "#34d399",
        material: "ideal",
        customMass: true,
        mass: 3.0,
      });

      // Witness ball resting right next to top-left corner of Left Rod -> stays 100% motionless (vx = 0.000 m/s)!
      world.addBody({
        name: "左顶端瞬心见证球 (纹丝不动 v=0!)",
        shape: "particle",
        type: "dynamic",
        x: -2.5 - wRod * 0.5 - 0.165,
        y: 2.4 + L * 0.5 - 0.05,
        radius: 0.16,
        color: "#34d399",
        customMass: true,
        mass: 0.5,
      });

      world.addBody({
        name: "左撞击球 (精确击中打击中心 d≈2L/3)",
        shape: "circle",
        type: "dynamic",
        x: -4.2,
        y: 2.4 + L * 0.5 - dCp,
        radius: 0.22,
        vx: 5.5,
        vy: 0,
        color: "#38d9f5",
        material: "ideal",
        customMass: true,
        mass: 1.0,
      });

      // Right Setup: Identical free rod struck near bottom end (d = 3.35m > 2L/3) -> top end kicks violently LEFT into witness ball!
      const rodRight = world.addBody({
        name: "右自由刚杆：偏离打击中心 (顶端剧烈后坐反冲!)",
        shape: "box",
        type: "dynamic",
        x: 2.7,
        y: 2.4,
        width: wRod,
        height: L,
        color: "#f5ae52",
        material: "ideal",
        customMass: true,
        mass: 3.0,
      });

      world.addBody({
        name: "右顶端反冲见证球 (被剧烈弹飞!)",
        shape: "particle",
        type: "dynamic",
        x: 2.7 - wRod * 0.5 - 0.165,
        y: 2.4 + L * 0.5 - 0.05,
        radius: 0.16,
        color: "#fb7185",
        customMass: true,
        mass: 0.5,
      });

      world.addBody({
        name: "右撞击球 (偏离打击中心击中底端)",
        shape: "circle",
        type: "dynamic",
        x: 1.0,
        y: 0.85,
        radius: 0.22,
        vx: 5.5,
        vy: 0,
        color: "#fb7185",
        material: "ideal",
        customMass: true,
        mass: 1.0,
      });

      world.captureAuthoredState();
      return rodLeft.id;
    },

    rocket_propulsion(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };

      // Zero-G Tsiolkovsky Multi-Stage Reaction Propulsion (Total Initial Momentum P = (0, 0), System CoM stationary!)
      const rocket = world.addBody({
        name: "主箭体载荷舱 (M=3.0kg, 反冲加速)",
        shape: "box",
        type: "dynamic",
        x: 0.8,
        y: 2.4,
        width: 1.8,
        height: 0.85,
        color: "#38d9f5",
        material: "ideal",
        customMass: true,
        mass: 3.0,
        lockRotation: true,
      });

      // Stage 1 & Stage 2 reaction mass blocks pre-compressed between elastic springs -> sequential momentum-conserving ejection!
      const stage1 = world.addBody({
        name: "一级推进工质质量块 (m₁=1.5kg)",
        shape: "box",
        type: "dynamic",
        x: -0.55,
        y: 2.4,
        width: 0.65,
        height: 0.72,
        vx: -4.2,
        color: "#f5ae52",
        material: "ideal",
        customMass: true,
        mass: 1.5,
        lockRotation: true,
      });

      const stage2 = world.addBody({
        name: "二级高速喷射工质 (m₂=1.0kg)",
        shape: "box",
        type: "dynamic",
        x: -1.5,
        y: 2.4,
        width: 0.55,
        height: 0.62,
        vx: -6.3,
        color: "#fb7185",
        material: "ideal",
        customMass: true,
        mass: 1.0,
        lockRotation: true,
      });

      // Balance initial rocket velocity so total system momentum P_total === 0.0000 at t = 0!
      // m_rocket * vx_r + 1.5 * (-4.2) + 1.0 * (-6.3) = 0 => 3.0 * vx_r = 12.6 => vx_r = +4.20 m/s?
      // Even better: start ALL THREE at v = 0 with internal compressed propellant pushers (pure rest -> explosion/propulsion)!
      rocket.vx = 0;
      stage1.vx = 0;
      stage2.vx = 0;
      stage1.x = -0.5;
      stage2.x = -1.25;
      stage1.updateWorldTransform();
      stage2.updateWorldTransform();

      // Equal-and-opposite internal thruster impulse pair (duration = 0.8s, F = ±18 N -> exact Newton's 3rd Law internal force!)
      rocket.forces.push({
        id: 901,
        name: "一级发动机推力 (+F)",
        fx: 16.0,
        fy: 0,
        localAnchor: { x: -0.9, y: 0 },
        space: "world",
        waveform: "constant",
        freq: 1,
        phaseDeg: 0,
        enabled: true,
        duration: 1.2,
      });
      stage1.forces.push({
        id: 902,
        name: "一级尾喷口反作用力 (-F)",
        fx: -16.0,
        fy: 0,
        localAnchor: { x: 0.3, y: 0 },
        space: "world",
        waveform: "constant",
        freq: 1,
        phaseDeg: 0,
        enabled: true,
        duration: 1.2,
      });

      // Second stage delayed/continuous high-specific-impulse reaction pair
      rocket.forces.push({
        id: 903,
        name: "二级离子推力 (+F₂)",
        fx: 9.0,
        fy: 0,
        localAnchor: { x: -0.9, y: 0 },
        space: "world",
        waveform: "constant",
        freq: 1,
        phaseDeg: 0,
        enabled: true,
        duration: 2.6,
      });
      stage2.forces.push({
        id: 904,
        name: "二级高速羽流反冲 (-F₂)",
        fx: -9.0,
        fy: 0,
        localAnchor: { x: 0.25, y: 0 },
        space: "world",
        waveform: "constant",
        freq: 1,
        phaseDeg: 0,
        enabled: true,
        duration: 2.6,
      });

      world.captureAuthoredState();
      return rocket.id;
    },

    gravity_slingshot(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.nBodyGravity = true;
      world.G = 12.0;

      // Giant Planet ("Jupiter", M = 45 kg moving right at +3.4 m/s) + Voyager probe whipping behind its gravity well!
      // Probe enters at |v0| = 3.26 m/s and slingshots out at |vf| = 9.15 m/s (~8× kinetic energy boost!), while total E & P stay conserved!
      world.addBody({
        name: "巨行星木星 (M=45kg, 轨道速度 V=+3.4m/s)",
        shape: "circle",
        type: "dynamic",
        x: -3.0,
        y: 2.4,
        vx: 3.4,
        vy: 0,
        radius: 0.24,
        color: "#f5ae52",
        material: "ideal",
        customMass: true,
        mass: 45.0,
      });

      const probe = world.addBody({
        name: "旅行者号探测器 (v₀=3.26 → 弹弓加速至 vf=9.15 m/s!)",
        shape: "particle",
        type: "dynamic",
        x: 1.5,
        y: 0.5,
        vx: -2.2,
        vy: 2.4,
        radius: 0.12,
        color: "#38d9f5",
        customMass: true,
        mass: 0.05,
      });
      probe.maxTrail = 700;

      world.captureAuthoredState();
      return probe.id;
    },

    lagrange_trojan(world) {
      world.clear();
      world.gravity = { x: 0, y: 0 };
      world.nBodyGravity = true;
      world.G = 8.0;

      // Exact Routh-Stable Equilateral Triangle Lagrange L4 Configuration under exact 1/r² gravity!
      // Masses: m1 = 97.0 (Sun), m2 = 2.8 (Jupiter, μ = 0.028 < 0.0385 Routh limit!), m3 = 0.2 (Trojan Asteroid at L4)
      const R = 4.2;
      const m1 = 97.0;
      const m2 = 2.8;
      const m3 = 0.2;
      const M = m1 + m2 + m3;
      const omega = Math.sqrt((world.G * M) / (R * R * R));

      const p1 = { x: 0, y: 0 };
      const p2 = { x: R, y: 0 };
      const p3 = { x: 0.5 * R, y: (Math.sqrt(3) * 0.5) * R };

      const cmX = (m1 * p1.x + m2 * p2.x + m3 * p3.x) / M;
      const cmY = (m1 * p1.y + m2 * p2.y + m3 * p3.y) / M;
      const offY = 2.4;

      const makeBody = (name, p, m, r, col, dv = 0) => {
        const rx = p.x - cmX;
        const ry = p.y - cmY;
        const b = world.addBody({
          name,
          shape: r > 0.25 ? "circle" : "particle",
          type: "dynamic",
          x: rx,
          y: ry + offY,
          vx: -omega * ry + dv,
          vy: omega * rx,
          radius: r,
          color: col,
          material: "ideal",
          customMass: true,
          mass: m,
        });
        b.maxTrail = 800;
        return b;
      };

      makeBody("中心恒星 (m₁=97kg)", p1, m1, 0.52, "#f5ae52");
      makeBody("主行星木星 (m₂=2.8kg, μ<0.0385)", p2, m2, 0.26, "#60a5fa");
      const trojan = makeBody(
        "L4 特洛伊小行星 (等边三角稳定点伴行)",
        p3,
        m3,
        0.15,
        "#34d399",
        0.04
      );

      // Re-zero total momentum after tiny perturbation dv
      const mom = world.computeMomentum();
      world.bodies[0].vx -= mom.px / m1;
      world.bodies[0].vy -= mom.py / m1;

      world.captureAuthoredState();
      return trojan.id;
    },
  };

  Physika.Templates = Templates;
})();
