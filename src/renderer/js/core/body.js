(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2, computePolygonMassProps } = Physika;

  const MATERIALS = {
    ideal: {
      id: "ideal",
      name: "理想无损刚体",
      density: 10.0, // kg / m²
      muStatic: 0.0,
      muDynamic: 0.0,
      restitution: 1.0,
      color: "#56b4f5",
    },
    ideal_brass: {
      id: "ideal_brass",
      name: "理想黄铜配重",
      density: 25.0,
      muStatic: 0.0,
      muDynamic: 0.0,
      restitution: 1.0,
      color: "#e6b85c",
    },
    aluminum: {
      id: "aluminum",
      name: "阳极铝合金",
      density: 12.0,
      muStatic: 0.45,
      muDynamic: 0.34,
      restitution: 0.25,
      color: "#5b9bd5",
    },
    steel: {
      id: "steel",
      name: "精密钢材",
      density: 28.0,
      muStatic: 0.55,
      muDynamic: 0.42,
      restitution: 0.20,
      color: "#8fa3b8",
    },
    brass: {
      id: "brass",
      name: "有损黄铜",
      density: 36.0,
      muStatic: 0.42,
      muDynamic: 0.32,
      restitution: 0.22,
      color: "#d99b43",
    },
    wood: {
      id: "wood",
      name: "硬质橡木",
      density: 6.5,
      muStatic: 0.50,
      muDynamic: 0.38,
      restitution: 0.30,
      color: "#c98b5b",
    },
    rubber: {
      id: "rubber",
      name: "高弹橡胶",
      density: 9.5,
      muStatic: 0.85,
      muDynamic: 0.72,
      restitution: 0.86,
      color: "#e66c7e",
    },
    ice: {
      id: "ice",
      name: "光滑冰体",
      density: 8.0,
      muStatic: 0.0,
      muDynamic: 0.0,
      restitution: 0.15,
      color: "#67e8f9",
    },
    stone: {
      id: "stone",
      name: "花岗岩基座",
      density: 24.0,
      muStatic: 0.62,
      muDynamic: 0.50,
      restitution: 0.12,
      color: "#475569",
    },
  };

  let nextBodyId = 1;
  let nextForceId = 1;

  class RigidBody {
    constructor(opts = {}) {
      this.id = opts.id || nextBodyId++;
      if (this.id >= nextBodyId) nextBodyId = this.id + 1;

      this.name = opts.name || `刚体_${this.id}`;
      // 'box' | 'circle' | 'particle' | 'wedge' | 'polygon' | 'arc' | 'conveyor'
      this.shape = opts.shape || "box";
      this.type = opts.type || (this.shape === "conveyor" ? "static" : "dynamic");

      // Pose (SI: m, rad)
      this.x = opts.x ?? 0;
      this.y = opts.y ?? 0;
      this.angle = opts.angle ?? 0;

      // Velocities (SI: m/s, rad/s)
      this.vx = opts.vx ?? 0;
      this.vy = opts.vy ?? 0;
      this.omega = opts.omega ?? 0;

      // Live accelerations & contact telemetry
      this.ax = 0;
      this.ay = 0;
      this.alpha = 0;
      this.contactNormalMag = 0;
      this.contactFrictionMag = 0;

      // Geometry parameters
      this.width = opts.width ?? 1.2;
      this.height = opts.height ?? 0.7;
      this.radius = opts.radius ?? (this.shape === "particle" ? 0.16 : 0.45);
      this.sides = Math.max(3, Math.min(12, Math.round(opts.sides ?? 6)));
      this.flipX = opts.flipX ?? false;
      this.hollow = opts.hollow ?? false;
      this.lockRotation = opts.lockRotation ?? (this.shape === "particle");
      this.rawPoly = opts.rawPoly || null;

      // Circular Arc Track parameters (shape === 'arc')
      // arcStart & arcSweep in radians: e.g. start = PI, sweep = PI is a bottom semicircular bowl!
      this.arcStart = opts.arcStart ?? Math.PI;
      this.arcSweep = Vec2.clamp(opts.arcSweep ?? Math.PI, 0.2, Math.PI * 2);
      this.wallThickness = Math.max(0.06, opts.wallThickness ?? 0.18);
      this.localArcCenter = { x: 0, y: 0 };

      // Electric charge q (Coulombs, for Coulomb central scattering & Lorentz B-field)
      this.charge = opts.charge ?? 0.0;

      // Conveyor Belt parameters (shape === 'conveyor')
      this.beltSpeed = opts.beltSpeed ?? 3.5; // m/s along top surface (+local X)
      this.beltAccel = opts.beltAccel ?? 0.0; // m/s² tangential belt acceleration
      this.beltPhase = 0.0; // visual belt travel distance (m)
      this.relativeSlipDist = 0.0; // cumulative relative belt slip scratch length Δs (m)

      // Electromagnetic Conducting Rod parameters (切割磁感线导体棒 / 电容放电轨道炮)
      this.isConductor = opts.isConductor ?? false;
      this.conductorLength = opts.conductorLength ?? 1.6; // effective rail span L (m)
      this.resistance = Math.max(0.02, opts.resistance ?? 1.0); // Ohms (Ω)
      this.circuitGroup = opts.circuitGroup ?? 0; // 0 = single-rod closed loop; 1..4 = coupled multi-rod loop
      this.capacitorC = opts.capacitorC ?? 0.0; // Series capacitor C (F); 0 = pure resistor rail
      this.capacitorVoltage = opts.capacitorVoltage ?? 0.0; // Initial capacitor voltage U0 (V)
      this.capU = this.capacitorVoltage; // Live capacitor voltage U(t) (V)
      this.inducedCurrent = 0.0; // live I (A)
      this.ampereForceMag = 0.0; // live |F_Ampere| (N)

      // Aerodynamics: Kutta-Joukowski Magnus Spin Lift & Quadratic Drag (默认 0 = 理想无损)
      this.magnusCoeff = opts.magnusCoeff ?? 0.0; // F_M = k_M * omega * (-vy, vx)
      this.quadDrag = opts.quadDrag ?? 0.0; // F_d = -quadDrag * |v| * v

      // Acoustic / Mechanical Wavefront Emitter (多普勒效应 / 马赫锥 / 相干干涉波源)
      this.waveEmitter = opts.waveEmitter ?? false;
      this.waveSpeed = Math.max(0.4, opts.waveSpeed ?? 3.0); // c_w (m/s)
      this.waveFreq = Math.max(0.2, opts.waveFreq ?? 2.5); // f_w (Hz)
      this.wavePhaseDeg = opts.wavePhaseDeg ?? 0.0;
      this.waveFronts = [];
      this.nextWaveEmitTime = 0.0;

      // Geometrical Optics & Dispersion Material (斯涅尔折射 / 全反射 / 棱镜色散 / 透镜面镜)
      this.opticalMode = opts.opticalMode || "none"; // 'none' | 'glass' | 'mirror' | 'absorber'
      this.refractiveIndex = opts.refractiveIndex ?? 1.52; // n_0 at 589 nm
      this.dispersion = opts.dispersion ?? 0.045; // Cauchy Δn half-span across 400..700 nm
      this.lensType = opts.lensType || "none"; // 'none' | 'biconvex' | 'biconcave' | 'planoconvex'
      this.lensRadius = Math.max(0.5, opts.lensRadius ?? 2.8); // Spherical surface radius of curvature R (m)

      // Auto-coalesce on impact (完全非弹性碰撞俘获 / 冲击摆子弹打木块)
      this.stickOnHit = opts.stickOnHit ?? false;
      // Negative group index excludes mutual collisions among co-launched beam/comparison particles
      this.collisionGroup = opts.collisionGroup ?? 0;

      // Material (Conveyors default to realistic rubberized friction mu_s=0.5, mu_k=0.4, e=0; others default to Ideal!)
      const defaultMat = this.shape === "conveyor" ? "rubber" : "ideal";
      const matKey = opts.material && MATERIALS[opts.material] ? opts.material : defaultMat;
      const mat = MATERIALS[matKey];
      this.material = matKey;
      this.density = opts.density ?? mat.density;
      this.muStatic = opts.muStatic ?? (this.shape === "conveyor" ? 0.50 : mat.muStatic);
      this.muDynamic = opts.muDynamic ?? (this.shape === "conveyor" ? 0.40 : mat.muDynamic);
      this.restitution = opts.restitution ?? (this.shape === "conveyor" ? 0.0 : mat.restitution);
      this.color = opts.color || mat.color;

      // Mass properties
      this.customMass = opts.customMass ?? (this.shape === "particle");
      this.mass = opts.mass ?? (this.shape === "particle" ? 1.0 : 1.0);
      this.invMass = 0;
      this.inertia = 1.0;
      this.invInertia = 0;
      this.area = 1.0;
      this.unitInertia = 0.1;

      // Applied external forces & constant torque
      // force: { id, name, fx, fy, localAnchor, space: 'world'|'local', waveform: 'constant'|'sine', freq: 1.0, phaseDeg: 0, enabled, duration }
      this.forces = (opts.forces || []).map((f) => ({
        id: f.id || nextForceId++,
        name: f.name || "外力 F",
        fx: f.fx ?? 10,
        fy: f.fy ?? 0,
        localAnchor: { x: f.localAnchor?.x ?? 0, y: f.localAnchor?.y ?? 0 },
        space: f.space || "world",
        waveform: f.waveform || "constant",
        freq: f.freq ?? 1.0, // Hz when waveform === 'sine'
        phaseDeg: f.phaseDeg ?? 0,
        enabled: f.enabled !== false,
        duration: f.duration ?? 0,
      }));
      this.appliedTorque = opts.appliedTorque ?? 0;

      // Cached world geometry
      this.localVerts = [];
      this.localNormals = [];
      this.worldVerts = [];
      this.worldNormals = [];
      this.boundRadius = 1;
      this.aabb = { minX: 0, minY: 0, maxX: 0, maxY: 0 };

      this.trail = [];
      this.maxTrail = 320;

      this.rebuildGeometry();
    }

    applyMaterialPreset(matKey) {
      const mat = MATERIALS[matKey];
      if (!mat) return;
      this.material = matKey;
      this.density = mat.density;
      this.muStatic = mat.muStatic;
      this.muDynamic = mat.muDynamic;
      this.restitution = mat.restitution;
      this.color = mat.color;
      this.updateMassProperties();
    }

    rebuildGeometry() {
      if (this.shape === "circle" || this.shape === "particle") {
        this.radius = Math.max(0.05, this.radius);
        this.area = Math.PI * this.radius * this.radius;
        if (this.shape === "particle") {
          this.unitInertia = 0;
          this.lockRotation = true;
        } else {
          this.unitInertia = this.hollow
            ? this.radius * this.radius
            : 0.5 * this.radius * this.radius;
        }
        this.boundRadius = this.radius;
        this.localVerts = [];
        this.localNormals = [];
      } else if (this.shape === "arc") {
        this.radius = Math.max(0.25, this.radius);
        this.wallThickness = Math.max(0.06, this.wallThickness);
        this.arcSweep = Vec2.clamp(this.arcSweep, 0.2, Math.PI * 2);

        const R = this.radius;
        const halfSweep = this.arcSweep * 0.5;
        const midAngle = this.arcStart + halfSweep;
        this.area = Math.max(0.05, R * this.arcSweep * this.wallThickness);

        if (this.type === "static") {
          // For static arc tracks, keep body (x, y) right at the geometric center of curvature!
          this.localArcCenter = { x: 0, y: 0 };
          this.unitInertia = R * R;
          this.boundRadius = R + this.wallThickness * 0.5;
        } else {
          // Exact analytical centroid of circular arc: d_cm = R * sin(alpha) / alpha
          const dCm =
            halfSweep > 1e-5 ? (R * Math.sin(halfSweep)) / halfSweep : R;
          const cx = dCm * Math.cos(midAngle);
          const cy = dCm * Math.sin(midAngle);
          // Body origin (0,0) IS the Center of Mass, so geometric arc center is at (-cx, -cy)!
          this.localArcCenter = { x: -cx, y: -cy };
          // Steiner parallel-axis theorem: I_O = m R² => I_cm = m (R² - d_cm²)
          this.unitInertia = Math.max(
            0.02 * R * R,
            R * R + 0.25 * this.wallThickness * this.wallThickness - dCm * dCm
          );
          this.boundRadius = R + dCm + this.wallThickness;
        }
        this.localVerts = [];
        this.localNormals = [];
      } else if (this.shape === "box" || this.shape === "conveyor") {
        this.width = Math.max(this.shape === "conveyor" ? 1.0 : 0.08, this.width);
        this.height = Math.max(this.shape === "conveyor" ? 0.36 : 0.08, this.height);
        const hx = this.width * 0.5;
        const hy = this.height * 0.5;
        let raw;
        if (this.shape === "conveyor") {
          // Smooth 12-vertex stadium/capsule polygon so flat top/bottom runs support blocks dead-flat
          // while semicircular end-rollers guide blocks smoothly onto/off the belt!
          const rEnd = hy;
          const flatHalf = Math.max(0.1, hx - rEnd);
          raw = [];
          const capSteps = 5;
          for (let i = 0; i <= capSteps; i++) {
            const ang = -Math.PI * 0.5 + (Math.PI * i) / capSteps;
            raw.push({ x: flatHalf + Math.cos(ang) * rEnd, y: Math.sin(ang) * rEnd });
          }
          for (let i = 0; i <= capSteps; i++) {
            const ang = Math.PI * 0.5 + (Math.PI * i) / capSteps;
            raw.push({ x: -flatHalf + Math.cos(ang) * rEnd, y: Math.sin(ang) * rEnd });
          }
        } else {
          raw = [
            { x: -hx, y: -hy },
            { x: hx, y: -hy },
            { x: hx, y: hy },
            { x: -hx, y: hy },
          ];
        }
        const props = computePolygonMassProps(raw);
        this.area = props.area;
        this.localVerts = props.localVerts;
        this.localNormals = props.localNormals;
        this.unitInertia = props.unitInertia;
        this.boundRadius = props.boundRadius;
      } else if (this.shape === "wedge") {
        this.width = Math.max(0.12, this.width);
        this.height = Math.max(0.12, this.height);
        const w = this.width;
        const h = this.height;
        const raw = this.flipX
          ? [
              { x: -w * 0.5, y: -h * 0.5 },
              { x: w * 0.5, y: -h * 0.5 },
              { x: w * 0.5, y: h * 0.5 },
            ]
          : [
              { x: -w * 0.5, y: -h * 0.5 },
              { x: w * 0.5, y: -h * 0.5 },
              { x: -w * 0.5, y: h * 0.5 },
            ];
        const props = computePolygonMassProps(raw);
        this.area = props.area;
        this.localVerts = props.localVerts;
        this.localNormals = props.localNormals;
        this.unitInertia = props.unitInertia;
        this.boundRadius = props.boundRadius;
      } else if (this.shape === "polygon") {
        let raw = this.rawPoly;
        if (!raw || raw.length < 3) {
          this.radius = Math.max(0.1, this.radius);
          const n = Math.max(3, Math.min(12, Math.round(this.sides || 6)));
          raw = [];
          for (let i = 0; i < n; i++) {
            const ang = (i * Math.PI * 2) / n - Math.PI * 0.5;
            raw.push({
              x: Math.cos(ang) * this.radius,
              y: Math.sin(ang) * this.radius,
            });
          }
        }
        const props = computePolygonMassProps(raw);
        this.area = props.area;
        this.localVerts = props.localVerts;
        this.localNormals = props.localNormals;
        this.unitInertia = props.unitInertia;
        this.boundRadius = props.boundRadius;
      }

      this.updateMassProperties();
      this.updateWorldTransform();
    }

    updateMassProperties() {
      if (this.type !== "dynamic") {
        if (!this.customMass) {
          this.mass = Math.max(0.01, this.area * this.density);
        }
        this.inertia = Math.max(1e-5, this.mass * Math.max(1e-4, this.unitInertia));
        this.invMass = 0;
        this.invInertia = 0;
        return;
      }

      if (!this.customMass) {
        this.mass = Math.max(0.02, this.area * this.density);
      } else {
        this.mass = Math.max(0.01, this.mass);
      }

      if (this.shape === "particle" || this.lockRotation) {
        this.inertia = 0;
        this.invInertia = 0;
      } else {
        this.inertia = Math.max(1e-5, this.mass * this.unitInertia);
        this.invInertia = 1 / this.inertia;
      }
      this.invMass = 1 / this.mass;
    }

    getWorldArcCenter() {
      return this.localToWorld(this.localArcCenter);
    }

    updateWorldTransform() {
      if (this.shape === "circle" || this.shape === "particle") {
        this.aabb.minX = this.x - this.radius;
        this.aabb.minY = this.y - this.radius;
        this.aabb.maxX = this.x + this.radius;
        this.aabb.maxY = this.y + this.radius;
        return;
      }

      if (this.shape === "arc") {
        const wc = this.getWorldArcCenter();
        const ext = this.radius + this.wallThickness * 0.55;
        this.aabb.minX = wc.x - ext;
        this.aabb.minY = wc.y - ext;
        this.aabb.maxX = wc.x + ext;
        this.aabb.maxY = wc.y + ext;
        return;
      }

      const c = Math.cos(this.angle);
      const s = Math.sin(this.angle);
      const n = this.localVerts.length;

      if (this.worldVerts.length !== n) {
        this.worldVerts = new Array(n);
        this.worldNormals = new Array(n);
      }

      let minX = Infinity,
        minY = Infinity,
        maxX = -Infinity,
        maxY = -Infinity;

      for (let i = 0; i < n; i++) {
        const lv = this.localVerts[i];
        const wx = this.x + lv.x * c - lv.y * s;
        const wy = this.y + lv.x * s + lv.y * c;
        this.worldVerts[i] = { x: wx, y: wy };

        const ln = this.localNormals[i];
        this.worldNormals[i] = { x: ln.x * c - ln.y * s, y: ln.x * s + ln.y * c };

        if (wx < minX) minX = wx;
        if (wy < minY) minY = wy;
        if (wx > maxX) maxX = wx;
        if (wy > maxY) maxY = wy;
      }

      this.aabb.minX = minX;
      this.aabb.minY = minY;
      this.aabb.maxX = maxX;
      this.aabb.maxY = maxY;
    }

    localToWorld(pt) {
      const c = Math.cos(this.angle);
      const s = Math.sin(this.angle);
      return {
        x: this.x + pt.x * c - pt.y * s,
        y: this.y + pt.x * s + pt.y * c,
      };
    }

    worldToLocal(pt) {
      const dx = pt.x - this.x;
      const dy = pt.y - this.y;
      const c = Math.cos(-this.angle);
      const s = Math.sin(-this.angle);
      return {
        x: dx * c - dy * s,
        y: dx * s + dy * c,
      };
    }

    isAngleInArcLocal(thetaLocal) {
      if (this.arcSweep >= Math.PI * 2 - 1e-4) return true;
      const twoPi = Math.PI * 2;
      let diff = (thetaLocal - this.arcStart) % twoPi;
      if (diff < 0) diff += twoPi;
      return diff <= this.arcSweep;
    }

    containsPoint(wx, wy, margin = 0) {
      if (this.shape === "circle" || this.shape === "particle") {
        return Math.hypot(wx - this.x, wy - this.y) <= this.radius + margin + (this.shape === "particle" ? 0.08 : 0);
      }
      if (this.shape === "arc") {
        const lp = this.worldToLocal({ x: wx, y: wy });
        const dx = lp.x - this.localArcCenter.x;
        const dy = lp.y - this.localArcCenter.y;
        const d = Math.hypot(dx, dy);
        const halfW = this.wallThickness * 0.5 + margin + 0.08;
        if (Math.abs(d - this.radius) > halfW) return false;
        return this.isAngleInArcLocal(Math.atan2(dy, dx));
      }
      const lp = this.worldToLocal({ x: wx, y: wy });
      for (let i = 0; i < this.localVerts.length; i++) {
        const v = this.localVerts[i];
        const n = this.localNormals[i];
        const d = (lp.x - v.x) * n.x + (lp.y - v.y) * n.y;
        if (d > margin) return false;
      }
      return true;
    }

    addForce(opts = {}) {
      const f = {
        id: nextForceId++,
        name: opts.name || `外力 F${this.forces.length + 1}`,
        fx: opts.fx ?? 15,
        fy: opts.fy ?? 0,
        localAnchor: {
          x: opts.localAnchor?.x ?? 0,
          y: opts.localAnchor?.y ?? 0,
        },
        space: opts.space || "world",
        waveform: opts.waveform || "constant",
        freq: opts.freq ?? 1.0,
        phaseDeg: opts.phaseDeg ?? 0,
        enabled: opts.enabled !== false,
        duration: opts.duration ?? 0,
      };
      this.forces.push(f);
      return f;
    }

    getWorldForceVector(f, evalTime = 0) {
      let mod = 1.0;
      if (f.waveform === "sine") {
        const phaseRad = ((f.phaseDeg || 0) * Math.PI) / 180;
        mod = Math.cos(Math.PI * 2 * (f.freq || 1.0) * evalTime + phaseRad);
      }
      const base = { x: f.fx * mod, y: f.fy * mod };
      if (f.space === "local") {
        return Vec2.rotate(base, this.angle);
      }
      return base;
    }

    kineticEnergy() {
      if (this.type !== "dynamic") return 0;
      return (
        0.5 * this.mass * (this.vx * this.vx + this.vy * this.vy) +
        0.5 * this.inertia * this.omega * this.omega
      );
    }

    serialize() {
      return {
        id: this.id,
        name: this.name,
        shape: this.shape,
        type: this.type,
        x: this.x,
        y: this.y,
        angle: this.angle,
        vx: this.vx,
        vy: this.vy,
        omega: this.omega,
        width: this.width,
        height: this.height,
        radius: this.radius,
        sides: this.sides,
        flipX: this.flipX,
        hollow: this.hollow,
        lockRotation: this.lockRotation,
        arcStart: this.arcStart,
        arcSweep: this.arcSweep,
        wallThickness: this.wallThickness,
        charge: this.charge,
        beltSpeed: this.beltSpeed,
        beltAccel: this.beltAccel,
        isConductor: this.isConductor,
        conductorLength: this.conductorLength,
        resistance: this.resistance,
        circuitGroup: this.circuitGroup,
        capacitorC: this.capacitorC,
        capacitorVoltage: this.capacitorVoltage,
        magnusCoeff: this.magnusCoeff,
        quadDrag: this.quadDrag,
        waveEmitter: this.waveEmitter,
        waveSpeed: this.waveSpeed,
        waveFreq: this.waveFreq,
        wavePhaseDeg: this.wavePhaseDeg,
        opticalMode: this.opticalMode,
        refractiveIndex: this.refractiveIndex,
        dispersion: this.dispersion,
        lensType: this.lensType,
        lensRadius: this.lensRadius,
        stickOnHit: this.stickOnHit,
        collisionGroup: this.collisionGroup,
        rawPoly: this.rawPoly ? this.rawPoly.map((v) => ({ x: v.x, y: v.y })) : null,
        material: this.material,
        density: this.density,
        muStatic: this.muStatic,
        muDynamic: this.muDynamic,
        restitution: this.restitution,
        color: this.color,
        customMass: this.customMass,
        mass: this.mass,
        appliedTorque: this.appliedTorque,
        forces: this.forces.map((f) => ({
          id: f.id,
          name: f.name,
          fx: f.fx,
          fy: f.fy,
          localAnchor: { x: f.localAnchor.x, y: f.localAnchor.y },
          space: f.space,
          waveform: f.waveform,
          freq: f.freq,
          phaseDeg: f.phaseDeg,
          enabled: f.enabled,
          duration: f.duration,
        })),
      };
    }
  }

  Physika.MATERIALS = MATERIALS;
  Physika.RigidBody = RigidBody;
})();
