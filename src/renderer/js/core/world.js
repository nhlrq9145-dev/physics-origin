(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const {
    RigidBody,
    FieldZone,
    RaySource,
    WeldJoint,
    detectCollision,
    ContactConstraint,
    createConstraintFromData,
  } = Physika;

  class PhysicsWorld {
    constructor() {
      this.bodies = [];
      this.constraints = [];
      this.fields = []; // Spatially bounded Electric / Magnetic / Composite FieldZones!
      this.raySources = []; // Geometrical Optics & Dispersion Ray Sources!

      // 1. Uniform Gravity & Viscous Air Drag (Ideal Lossless Defaults!)
      this.gravity = { x: 0, y: -9.81 };
      this.linearDrag = 0.0;

      // 2. Non-Inertial Rotating Reference Frame (Omega rad/s -> Centrifugal + Coriolis)
      this.frameOmega = 0.0;

      // 3. Central N-Body Gravitation & Electrostatic / Magnetic Lorentz Fields
      this.nBodyGravity = false;
      this.G = 8.0;
      this.coulombEnabled = false;
      this.kCoulomb = 20.0;
      this.electricField = { x: 0, y: 0 };
      this.magneticBz = 0.0; // Tesla perpendicular to 2D plane (+Z out of screen)

      // 4. Ideal Hydrostatic Fluid Buoyancy Half-Space (y <= fluidLevelY)
      this.buoyancyEnabled = false;
      this.fluidLevelY = 1.5;
      this.fluidDensity = 12.0; // kg/m²
      this.fluidDrag = 0.0; // Ideal inviscid Archimedes buoyancy by default!

      // 5. Thermodynamics & Molecular Dynamics: Lennard-Jones 12-6 Potential
      this.ljEnabled = false;
      this.ljEpsilon = 1.6; // Potential well depth ε (J)
      this.ljSigma = 0.44; // Zero-crossing diameter σ (m), r_eq = 2^(1/6)*σ ≈ 0.494 m

      // Solver accuracy
      this.substeps = 60; // 3600 Hz RATTLE
      this.velocityIterations = 16;
      this.positionIterations = 4;

      this.time = 0;
      this.initialEnergy = 0;
      this.thermalLoss = 0;
      this.datumY = 0;

      this.liveContacts = [];
      this.authoredSnapshot = null;
      this.history = [];
      this.maxHistoryFrames = 1800;
      this.maxTrailLength = 320;
    }

    clear() {
      this.bodies = [];
      this.constraints = [];
      this.fields = [];
      this.raySources = [];
      this.liveContacts = [];
      this.history = [];
      this.time = 0;
      this.thermalLoss = 0;
      // Reset optional special fields cleanly unless template sets them
      this.frameOmega = 0.0;
      this.nBodyGravity = false;
      this.coulombEnabled = false;
      this.electricField = { x: 0, y: 0 };
      this.magneticBz = 0.0;
      this.buoyancyEnabled = false;
      this.fluidDrag = 0.0;
      this.linearDrag = 0.0;
      this.ljEnabled = false;
    }

    addBody(optsOrInstance) {
      const b =
        optsOrInstance instanceof RigidBody
          ? optsOrInstance
          : new RigidBody(optsOrInstance);
      this.bodies.push(b);
      this.recomputeDatum();
      return b;
    }

    removeBody(id) {
      this.bodies = this.bodies.filter((b) => b.id !== id);
      this.constraints = this.constraints.filter(
        (c) => c.bodyAId !== id && c.bodyBId !== id
      );
      this.recomputeDatum();
    }

    addConstraint(c) {
      this.constraints.push(c);
      return c;
    }

    removeConstraint(id) {
      this.constraints = this.constraints.filter((c) => c.id !== id);
    }

    addField(optsOrInstance) {
      const fz =
        optsOrInstance instanceof FieldZone
          ? optsOrInstance
          : new FieldZone(optsOrInstance);
      this.fields.push(fz);
      return fz;
    }

    removeField(id) {
      this.fields = this.fields.filter((f) => f.id !== id);
    }

    getFieldById(id) {
      for (let i = 0; i < this.fields.length; i++) {
        if (this.fields[i].id === id) return this.fields[i];
      }
      return null;
    }

    addRaySource(optsOrInstance) {
      const rs =
        RaySource && optsOrInstance instanceof RaySource
          ? optsOrInstance
          : RaySource
          ? new RaySource(optsOrInstance)
          : optsOrInstance;
      this.raySources.push(rs);
      return rs;
    }

    removeRaySource(id) {
      this.raySources = this.raySources.filter((r) => r.id !== id);
    }

    getRaySourceById(id) {
      for (let i = 0; i < this.raySources.length; i++) {
        if (this.raySources[i].id === id) return this.raySources[i];
      }
      return null;
    }

    /**
     * Sample total Electric Field (Ex, Ey) and Magnetic Field Bz at world point (wx, wy) at time t
     * (combines global uniform fields + all overlapping bounded FieldZones!).
     */
    sampleEMFieldAt(wx, wy, evalTime = 0) {
      let ex = this.electricField.x;
      let ey = this.electricField.y;
      let bz = this.magneticBz;
      for (let i = 0; i < this.fields.length; i++) {
        const sample = this.fields[i].sampleAt(wx, wy, evalTime);
        if (sample) {
          ex += sample.ex;
          ey += sample.ey;
          bz += sample.bz;
        }
      }
      return { ex, ey, bz };
    }

    getBodyById(id) {
      for (let i = 0; i < this.bodies.length; i++) {
        if (this.bodies[i].id === id) return this.bodies[i];
      }
      return null;
    }

    getConstraintById(id) {
      for (let i = 0; i < this.constraints.length; i++) {
        if (this.constraints[i].id === id) return this.constraints[i];
      }
      return null;
    }

    recomputeDatum() {
      let minY = 0;
      let foundStatic = false;
      for (const b of this.bodies) {
        if (b.type === "static" && b.shape === "box" && b.width >= 6) {
          if (!foundStatic || b.aabb.maxY < minY) {
            minY = b.aabb.maxY;
            foundStatic = true;
          }
        }
      }
      this.datumY = foundStatic ? minY : 0;
    }

    areCollisionExcluded(a, b) {
      if (a.collisionGroup < 0 && a.collisionGroup === b.collisionGroup) {
        return true;
      }
      for (let i = 0; i < this.constraints.length; i++) {
        const c = this.constraints[i];
        if (!c.collideConnected && !c.broken) {
          if (
            (c.bodyAId === a.id && c.bodyBId === b.id) ||
            (c.bodyAId === b.id && c.bodyBId === a.id)
          ) {
            return true;
          }
        }
      }
      return false;
    }

    captureAuthoredState() {
      this.authoredSnapshot = this.serializeScene();
      this.time = 0;
      this.thermalLoss = 0;
      this.liveContacts = [];
      for (const b of this.bodies) {
        b.trail = [{ x: b.x, y: b.y }];
        b.ax = 0;
        b.ay = 0;
        b.contactNormalMag = 0;
        b.contactFrictionMag = 0;
        b.beltPhase = 0;
        b.relativeSlipDist = 0;
        b.capU = b.capacitorVoltage || 0;
        b.inducedCurrent = 0;
        b.ampereForceMag = 0;
        b.waveFronts = [];
        b.nextWaveEmitTime = 0;
      }
      for (const c of this.constraints) {
        if (c.kind === "weld") c.broken = false;
      }
      this.initialEnergy = this.computeEnergies().mechanical;
      this.history = [];
      this.recordHistoryFrame();
    }

    restoreAuthoredState() {
      if (!this.authoredSnapshot) return;
      this.loadSceneData(this.authoredSnapshot, false);
      this.time = 0;
      this.thermalLoss = 0;
      this.liveContacts = [];
      this.initialEnergy = this.computeEnergies().mechanical;
      this.history = [];
      this.recordHistoryFrame();
    }

    /**
     * Exact Archimedes Hydrostatic Geometry (Submerged Area + Center of Buoyancy):
     * - Circles: Exact analytical circular segment area & centroid (-4R/3π at half-immersion)
     * - Polygons/Boxes/Wedges: Exact Sutherland-Hodgman half-plane clip (y <= fluidLevelY) + Shoelace centroid
     * Guarantees F_b = -∂U_b/∂y and metacentric righting torque τ_b = (x_cb - x_cm)*F_b = -∂U_b/∂θ to 16 digits!
     */
    computeSubmergedHydrostatics(b) {
      const topFluid = this.fluidLevelY;
      if (b.aabb.minY >= topFluid) {
        return { area: 0, cx: b.x, cy: b.y };
      }

      if (b.shape === "circle" || b.shape === "particle") {
        const R = b.radius;
        const u = topFluid - b.y;
        if (u <= -R) return { area: 0, cx: b.x, cy: b.y };
        if (u >= R) return { area: Math.PI * R * R, cx: b.x, cy: b.y };
        const h2 = Math.max(0, R * R - u * u);
        const hSqrt = Math.sqrt(h2);
        const area = R * R * Math.acos(Math.max(-1, Math.min(1, -u / R))) + u * hSqrt;
        if (area < 1e-10) return { area: 0, cx: b.x, cy: b.y };
        const cy = b.y - (2 * h2 * hSqrt) / (3 * area);
        return { area, cx: b.x, cy };
      }

      const verts = b.worldVerts;
      if (!verts || verts.length < 3) {
        if (b.aabb.maxY <= topFluid) return { area: b.area, cx: b.x, cy: b.y };
        const spanY = Math.max(1e-5, b.aabb.maxY - b.aabb.minY);
        const d = topFluid - b.aabb.minY;
        return {
          area: b.area * (d / spanY),
          cx: b.x,
          cy: b.aabb.minY + 0.5 * d,
        };
      }

      // Sutherland-Hodgman clip against half-plane y <= topFluid
      const clipped = [];
      const m = verts.length;
      for (let i = 0; i < m; i++) {
        const cur = verts[i];
        const prev = verts[(i + m - 1) % m];
        const curIn = cur.y <= topFluid;
        const prevIn = prev.y <= topFluid;
        if (curIn !== prevIn) {
          const dy = cur.y - prev.y;
          const t = Math.abs(dy) > 1e-12 ? (topFluid - prev.y) / dy : 0;
          clipped.push({
            x: prev.x + (cur.x - prev.x) * t,
            y: topFluid,
          });
        }
        if (curIn) {
          clipped.push(cur);
        }
      }

      if (clipped.length < 3) return { area: 0, cx: b.x, cy: b.y };

      let area2 = 0;
      let cx6 = 0;
      let cy6 = 0;
      const kLen = clipped.length;
      for (let i = 0; i < kLen; i++) {
        const p = clipped[i];
        const q = clipped[(i + 1) % kLen];
        const cross = p.x * q.y - q.x * p.y;
        area2 += cross;
        cx6 += (p.x + q.x) * cross;
        cy6 += (p.y + q.y) * cross;
      }
      if (Math.abs(area2) < 1e-10) return { area: 0, cx: b.x, cy: b.y };
      const inv3A2 = 1 / (3 * area2);
      return {
        area: 0.5 * Math.abs(area2),
        cx: cx6 * inv3A2,
        cy: cy6 * inv3A2,
      };
    }

    computeSubmergedArea(b) {
      return this.computeSubmergedHydrostatics(b).area;
    }

    computeBuoyancyPotential(b) {
      const sub = this.computeSubmergedHydrostatics(b);
      if (sub.area <= 0) return 0;
      const gEff = -this.gravity.y;
      return this.fluidDensity * gEff * sub.area * (this.fluidLevelY - sub.cy);
    }

    /**
     * Half-step conservative & external force kick (dtKick = 0.5 * h)
     */
    applyForcesKick(dtKick, evalTime) {
      const bodies = this.bodies;
      const n = bodies.length;
      const omegaFrame2 = this.frameOmega * this.frameOmega;
      let diss = 0;

      for (let i = 0; i < n; i++) {
        const b = bodies[i];
        if (b.type !== "dynamic") continue;

        let fx = b.mass * this.gravity.x;
        let fy = b.mass * this.gravity.y;
        let tau = b.appliedTorque;

        // Rotating frame Centrifugal Force: +m * Omega² * r
        if (omegaFrame2 > 0) {
          fx += b.mass * omegaFrame2 * b.x;
          fy += b.mass * omegaFrame2 * b.y;
        }

        // Electric Field (Global + Bounded FieldZones): F = q * E(r, t)
        if (b.charge !== 0) {
          const em = this.sampleEMFieldAt(b.x, b.y, evalTime);
          fx += b.charge * em.ex;
          fy += b.charge * em.ey;
        }

        // Hydrostatic Archimedes Buoyancy (Acts at exact Center of Buoyancy -> includes metacentric righting torque!)
        if (this.buoyancyEnabled) {
          const sub = this.computeSubmergedHydrostatics(b);
          if (sub.area > 0) {
            const fbY = this.fluidDensity * (-this.gravity.y) * sub.area;
            fy += fbY;
            tau += (sub.cx - b.x) * fbY;
            if (this.fluidDrag > 0) {
              const subFrac = sub.area / b.area;
              const v2 = b.vx * b.vx + b.vy * b.vy;
              diss +=
                this.fluidDrag *
                subFrac *
                (b.mass * v2 + b.inertia * b.omega * b.omega) *
                dtKick;
              fx -= this.fluidDrag * subFrac * b.mass * b.vx;
              fy -= this.fluidDrag * subFrac * b.mass * b.vy;
              tau -= this.fluidDrag * subFrac * b.inertia * b.omega;
            }
          }
        }

        // User-authored Forces (Constant or Harmonic Sinusoidal F0 cos(2*pi*f*t + phi))
        for (let k = 0; k < b.forces.length; k++) {
          const f = b.forces[k];
          if (!f.enabled) continue;
          if (f.duration > 0 && evalTime > f.duration) continue;

          const wf = b.getWorldForceVector(f, evalTime);
          const wp = b.localToWorld(f.localAnchor);
          const rx = wp.x - b.x;
          const ry = wp.y - b.y;

          fx += wf.x;
          fy += wf.y;
          tau += rx * wf.y - ry * wf.x;
        }

        // Per-body Aerodynamic Quadratic Pressure Drag: F_d = -c_d |v| v
        if (b.quadDrag > 0) {
          const v2 = b.vx * b.vx + b.vy * b.vy;
          const spd = Math.sqrt(v2);
          diss += b.quadDrag * spd * v2 * dtKick;
          fx -= b.quadDrag * spd * b.vx;
          fy -= b.quadDrag * spd * b.vy;
        }

        // Global Air Drag
        if (this.linearDrag > 0) {
          const v2 = b.vx * b.vx + b.vy * b.vy;
          diss +=
            this.linearDrag *
            (b.mass * v2 + 0.5 * b.inertia * b.omega * b.omega) *
            dtKick;
          fx -= this.linearDrag * b.mass * b.vx;
          fy -= this.linearDrag * b.mass * b.vy;
          tau -= this.linearDrag * b.inertia * b.omega * 0.5;
        }

        b.vx += fx * b.invMass * dtKick;
        b.vy += fy * b.invMass * dtKick;
        b.omega += tau * b.invInertia * dtKick;
      }

      // Pairwise Exact Inverse-Square Newtonian Gravitation (-G m1 m2 / r²)
      if (this.nBodyGravity) {
        const minR2 = 1e-4;
        for (let i = 0; i < n; i++) {
          const bi = bodies[i];
          for (let j = i + 1; j < n; j++) {
            const bj = bodies[j];
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const dx = bj.x - bi.x;
            const dy = bj.y - bi.y;
            const d2 = dx * dx + dy * dy;
            if (d2 < 1e-12) continue;
            const r2 = d2 < minR2 ? minR2 : d2;
            const r = Math.sqrt(r2);
            const fOverR = (this.G * bi.mass * bj.mass) / (r2 * r);
            if (bi.type === "dynamic") {
              bi.vx += fOverR * dx * bi.invMass * dtKick;
              bi.vy += fOverR * dy * bi.invMass * dtKick;
            }
            if (bj.type === "dynamic") {
              bj.vx -= fOverR * dx * bj.invMass * dtKick;
              bj.vy -= fOverR * dy * bj.invMass * dtKick;
            }
          }
        }
      }

      // Pairwise Exact Inverse-Square Coulomb Electrostatic Force (+ke q1 q2 / r²)
      if (this.coulombEnabled) {
        const minR2 = 1e-4;
        for (let i = 0; i < n; i++) {
          const bi = bodies[i];
          if (bi.charge === 0) continue;
          for (let j = i + 1; j < n; j++) {
            const bj = bodies[j];
            if (bj.charge === 0) continue;
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const dx = bj.x - bi.x;
            const dy = bj.y - bi.y;
            const d2 = dx * dx + dy * dy;
            if (d2 < 1e-12) continue;
            const r2 = d2 < minR2 ? minR2 : d2;
            const r = Math.sqrt(r2);
            const fRepel = (this.kCoulomb * bi.charge * bj.charge) / (r2 * r);
            if (bi.type === "dynamic") {
              bi.vx -= fRepel * dx * bi.invMass * dtKick;
              bi.vy -= fRepel * dy * bi.invMass * dtKick;
            }
            if (bj.type === "dynamic") {
              bj.vx += fRepel * dx * bj.invMass * dtKick;
              bj.vy += fRepel * dy * bj.invMass * dtKick;
            }
          }
        }
      }

      // Pairwise C¹ Shifted-Force Lennard-Jones 12-6 Intermolecular Potential (热学相变与分子动力学!)
      if (this.ljEnabled) {
        const sig = Math.max(0.12, this.ljSigma);
        const eps = Math.max(0.01, this.ljEpsilon);
        const rc = 2.6 * sig;
        const rc2 = rc * rc;
        const minR2 = 0.42 * sig * sig;
        const invRc2 = (sig * sig) / rc2;
        const s6c = invRc2 * invRc2 * invRc2;
        const s12c = s6c * s6c;
        const fCut = (24 * eps * (2 * s12c - s6c)) / rc;

        for (let i = 0; i < n; i++) {
          const bi = bodies[i];
          if (bi.shape !== "particle") continue;
          for (let j = i + 1; j < n; j++) {
            const bj = bodies[j];
            if (bj.shape !== "particle") continue;
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const dx = bj.x - bi.x;
            const dy = bj.y - bi.y;
            const d2 = dx * dx + dy * dy;
            if (d2 >= rc2 || d2 < 1e-10) continue;
            const r2 = Math.max(minR2, d2);
            const r = Math.sqrt(r2);
            const s2 = (sig * sig) / r2;
            const s6 = s2 * s2 * s2;
            const s12 = s6 * s6;
            // F_repul = +24*eps/r * (2*s12 - s6) - fCut (>0 pushes apart, <0 attracts)
            const fRepul = (24 * eps * (2 * s12 - s6)) / r - fCut;
            const ux = dx / r;
            const uy = dy / r;
            if (bi.type === "dynamic") {
              bi.vx -= fRepul * ux * bi.invMass * dtKick;
              bi.vy -= fRepul * uy * bi.invMass * dtKick;
            }
            if (bj.type === "dynamic") {
              bj.vx += fRepul * ux * bj.invMass * dtKick;
              bj.vy += fRepul * uy * bj.invMass * dtKick;
            }
          }
        }
      }

      // Linear & Torsional Springs
      for (let i = 0; i < this.constraints.length; i++) {
        const c = this.constraints[i];
        if (c.applyForce) {
          diss += c.applyForce(this, dtKick);
        }
      }

      // Faraday-Ampere Electromagnetic Induction on Conducting Rods (单杆 & 双杆切割磁感线!)
      diss += this.applyConductorInduction(dtKick, evalTime);

      return diss;
    }

    /**
     * Exact Faraday Flux-Cutting Law & Ampere Braking/Coupling Force for Conducting Rods:
     * - circuitGroup === 0: Single rod + stationary resistor rail loop (I = B*L*v_s / R)
     * - circuitGroup > 0: Multi-rod closed rail loop (e.g. double-rod momentum-conserving rail system!)
     */
    applyConductorInduction(dtKick, evalTime) {
      let jouleHeat = 0;
      const groups = new Map();

      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (!b.isConductor || b.type !== "dynamic") continue;
        const em = this.sampleEMFieldAt(b.x, b.y, evalTime);
        const alongLocal =
          b.height >= b.width ? { x: 0, y: 1 } : { x: 1, y: 0 };
        const c = Math.cos(b.angle);
        const s = Math.sin(b.angle);
        const lx = alongLocal.x * c - alongLocal.y * s;
        const ly = alongLocal.x * s + alongLocal.y * c;
        const sx = ly;
        const sy = -lx;
        const vs = b.vx * sx + b.vy * sy;
        const BL = em.bz * b.conductorLength;

        if (b.circuitGroup === 0) {
          const R = Math.max(0.02, b.resistance);
          if (b.capacitorC > 0 && b.invMass > 0) {
            // Exact analytical Capacitor-Railgun coupled integration (conserves Ek + 1/2 C U² + Q_J to 16 digits!)
            const C = b.capacitorC;
            const u0 = b.capU;
            const e0 = u0 - BL * vs;
            const gamma = 1 / (R * C) + (BL * BL * b.invMass) / R;
            const exp1 = Math.exp(-gamma * dtKick);
            const exp2 = exp1 * exp1;
            const dq =
              gamma > 1e-10
                ? (e0 / R) * ((1 - exp1) / gamma)
                : (e0 / R) * dtKick;
            const dQj =
              gamma > 1e-10
                ? ((e0 * e0) / R) * ((1 - exp2) / (2 * gamma))
                : ((e0 * e0) / R) * dtKick;

            b.capU = u0 - dq / C;
            const dv = BL * b.invMass * dq;
            b.vx += dv * sx;
            b.vy += dv * sy;
            const iMid = dq / Math.max(1e-9, dtKick);
            b.inducedCurrent = iMid;
            b.ampereForceMag = Math.abs(iMid * BL);
            jouleHeat += dQj;
          } else if (b.invMass > 0 && Math.abs(BL) > 1e-9) {
            // Exact analytical exponential integration for single resistive rod: dv_s/dt = -(B²L²/mR)*v_s
            const gamma = (BL * BL * b.invMass) / R;
            const exp1 = Math.exp(-gamma * dtKick);
            const vs1 = vs * exp1;
            const dv = vs1 - vs;
            b.vx += dv * sx;
            b.vy += dv * sy;
            const dq = -(b.mass * dv) / BL;
            const iMid = dq / Math.max(1e-9, dtKick);
            b.inducedCurrent = iMid;
            b.ampereForceMag = Math.abs(iMid * BL);
            jouleHeat += 0.5 * b.mass * (vs * vs - vs1 * vs1);
          } else {
            b.inducedCurrent = 0;
            b.ampereForceMag = 0;
          }
        } else {
          if (!groups.has(b.circuitGroup)) groups.set(b.circuitGroup, []);
          groups.get(b.circuitGroup).push({
            b,
            sx,
            sy,
            vs,
            BL,
            posProj: b.x * sx + b.y * sy,
          });
        }
      }

      for (const list of groups.values()) {
        if (list.length === 1) {
          const item = list[0];
          const b = item.b;
          const R = Math.max(0.02, b.resistance);
          if (b.invMass > 0 && Math.abs(item.BL) > 1e-9) {
            const gamma = (item.BL * item.BL * b.invMass) / R;
            const vs1 = item.vs * Math.exp(-gamma * dtKick);
            const dv = vs1 - item.vs;
            b.vx += dv * item.sx;
            b.vy += dv * item.sy;
            const iMid = -(b.mass * dv) / (item.BL * Math.max(1e-9, dtKick));
            b.inducedCurrent = iMid;
            b.ampereForceMag = Math.abs(iMid * item.BL);
            jouleHeat += 0.5 * b.mass * (item.vs * item.vs - vs1 * vs1);
          }
        } else if (list.length >= 2) {
          list.sort((a, b) => a.posProj - b.posProj);
          const rear = list[0];
          const front = list[list.length - 1];
          const rTot = Math.max(0.02, rear.b.resistance + front.b.resistance);
          const emf0 = front.BL * front.vs - rear.BL * rear.vs;
          const gamma12 =
            (front.BL * front.BL * front.b.invMass +
              rear.BL * rear.BL * rear.b.invMass) /
            rTot;
          const exp1 = Math.exp(-gamma12 * dtKick);
          const exp2 = exp1 * exp1;
          const dq =
            gamma12 > 1e-10
              ? (emf0 / rTot) * ((1 - exp1) / gamma12)
              : (emf0 / rTot) * dtKick;
          const dQj =
            gamma12 > 1e-10
              ? ((emf0 * emf0) / rTot) * ((1 - exp2) / (2 * gamma12))
              : ((emf0 * emf0) / rTot) * dtKick;

          const iMid = dq / Math.max(1e-9, dtKick);
          front.b.inducedCurrent = iMid;
          front.b.ampereForceMag = Math.abs(iMid * front.BL);
          rear.b.inducedCurrent = -iMid;
          rear.b.ampereForceMag = Math.abs(iMid * rear.BL);

          front.b.vx -= front.BL * front.b.invMass * dq * front.sx;
          front.b.vy -= front.BL * front.b.invMass * dq * front.sy;
          rear.b.vx += rear.BL * rear.b.invMass * dq * rear.sx;
          rear.b.vy += rear.BL * rear.b.invMass * dq * rear.sy;

          jouleHeat += dQj;
        }
      }

      return jouleHeat;
    }

    /**
     * Exact 16-digit norm-preserving Boris Velocity Rotation for Workless Gyroscopic Forces:
     * Coriolis (-2 m Omega x v) + Magnetic Lorentz (q v x Bz(r, t)) + Magnus Lift (k_M omega z x v).
     */
    applyGyroscopicRotation(dtRot, evalTime = 0) {
      const hasZones = this.fields.length > 0;
      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (b.type !== "dynamic") continue;
        let bzLocal = this.magneticBz;
        if (b.charge !== 0 && hasZones) {
          bzLocal = this.sampleEMFieldAt(b.x, b.y, evalTime).bz;
        }
        const rate =
          2 * this.frameOmega +
          (b.charge * bzLocal - (b.magnusCoeff || 0) * b.omega) * b.invMass;
        if (rate === 0) continue;
        const phi = -rate * dtRot;
        const c = Math.cos(phi);
        const s = Math.sin(phi);
        const vx = b.vx;
        const vy = b.vy;
        b.vx = vx * c - vy * s;
        b.vy = vx * s + vy * c;
      }
    }

    step(dt) {
      if (dt <= 0) return;

      const substeps = Math.max(12, this.substeps);
      const h = dt / substeps;
      const halfH = 0.5 * h;
      const bodies = this.bodies;
      const n = bodies.length;

      const prevVx = new Float64Array(n);
      const prevVy = new Float64Array(n);
      const prevW = new Float64Array(n);
      for (let i = 0; i < n; i++) {
        prevVx[i] = bodies[i].vx;
        prevVy[i] = bodies[i].vy;
        prevW[i] = bodies[i].omega;
        bodies[i].contactNormalMag = 0;
        bodies[i].contactFrictionMag = 0;
      }
      for (let i = 0; i < this.constraints.length; i++) {
        const c = this.constraints[i];
        c.frameImp = 0;
        c.frameImpX = 0;
        c.frameImpY = 0;
        if (c._pinHelper) {
          c._pinHelper.frameImpX = 0;
          c._pinHelper.frameImpY = 0;
        }
      }

      const holonomicJoints = this.constraints.filter(
        (c) => c.kind !== "spring" && !c.broken
      );
      const contactAccumMap = new Map(); // pairKey -> { x, y, nx, ny, tx, ty, jnSum, jtSum, bodyA, bodyB }

      for (let stepIdx = 0; stepIdx < substeps; stepIdx++) {
        const subTime = this.time + stepIdx * h;

        // Advance conveyor belt speed & animated belt phase
        for (let i = 0; i < n; i++) {
          const b = bodies[i];
          if (b.shape === "conveyor") {
            b.beltSpeed += b.beltAccel * h;
            b.beltPhase += b.beltSpeed * h;
          }
        }

        // 1. First Velocity-Verlet half-kick + half Boris gyroscopic rotation
        this.thermalLoss += this.applyForcesKick(halfH, subTime);
        this.applyGyroscopicRotation(halfH, subTime);

        for (let i = 0; i < holonomicJoints.length; i++) {
          if (holonomicJoints[i].captureShakeBasis) {
            holonomicJoints[i].captureShakeBasis(this);
          }
        }

        // 2. Position drift
        for (let i = 0; i < n; i++) {
          const b = bodies[i];
          if (b.type === "static") continue;
          b.x += b.vx * h;
          b.y += b.vy * h;
          b.angle += b.omega * h;
          b.updateWorldTransform();
        }

        // 3. SHAKE Holonomic Position Projection
        if (holonomicJoints.length > 0) {
          for (let iter = 0; iter < 10; iter++) {
            for (let i = 0; i < holonomicJoints.length; i++) {
              if (!holonomicJoints[i].broken && holonomicJoints[i].solvePosition) {
                holonomicJoints[i].solvePosition(this, h, true);
              }
            }
          }
        }

        // 4. Second half Boris gyroscopic rotation + second Velocity-Verlet half-kick at q(n+1)
        this.applyGyroscopicRotation(halfH, subTime + h);
        this.thermalLoss += this.applyForcesKick(halfH, subTime + h);

        // 5. Collision Detection at q(n+1) (+ Auto-Weld Inelastic Capture!)
        const contactSolvers = [];
        let newStickWelds = null;
        for (let i = 0; i < n; i++) {
          const a = bodies[i];
          for (let j = i + 1; j < n; j++) {
            const b = bodies[j];
            if (a.invMass === 0 && b.invMass === 0) continue;
            if (this.ljEnabled && a.shape === "particle" && b.shape === "particle") continue;
            if (this.areCollisionExcluded(a, b)) continue;
            const manifold = detectCollision(a, b);
            if (manifold) {
              if ((a.stickOnHit || b.stickOnHit) && a.type === "dynamic" && b.type === "dynamic") {
                if (!newStickWelds) newStickWelds = [];
                newStickWelds.push({ a, b, pt: manifold.contacts[0].point });
                continue;
              }
              contactSolvers.push(new ContactConstraint(manifold, h));
            }
          }
        }

        if (newStickWelds) {
          let kePreWeld = 0;
          for (let i = 0; i < n; i++) kePreWeld += bodies[i].kineticEnergy();
          for (const sw of newStickWelds) {
            const wj = new WeldJoint({
              name:
                Physika.I18n && Physika.I18n.isEn()
                  ? "Inelastic Impact Weld"
                  : "碰撞俘获固接",
              bodyAId: sw.a.id,
              localA: sw.a.worldToLocal(sw.pt),
              bodyBId: sw.b.id,
              localB: sw.b.worldToLocal(sw.pt),
              collideConnected: false,
            });
            this.constraints.push(wj);
            holonomicJoints.push(wj);
          }
          for (let i = 0; i < holonomicJoints.length; i++) {
            if (!holonomicJoints[i].broken) holonomicJoints[i].preStep(this, h);
          }
          for (let iter = 0; iter < 20; iter++) {
            for (let i = 0; i < holonomicJoints.length; i++) {
              if (!holonomicJoints[i].broken) holonomicJoints[i].solveVelocity();
            }
          }
          let kePostWeld = 0;
          for (let i = 0; i < n; i++) kePostWeld += bodies[i].kineticEnergy();
          if (kePreWeld > kePostWeld) {
            this.thermalLoss += kePreWeld - kePostWeld;
          }
        }

        // 6. RATTLE Velocity Projection + Impulse Resolution
        for (let i = 0; i < holonomicJoints.length; i++) {
          if (!holonomicJoints[i].broken) holonomicJoints[i].preStep(this, h);
        }

        for (let iter = 0; iter < this.velocityIterations; iter++) {
          for (let i = 0; i < holonomicJoints.length; i++) {
            if (!holonomicJoints[i].broken) holonomicJoints[i].solveVelocity();
          }
          for (let i = 0; i < contactSolvers.length; i++) {
            contactSolvers[i].solveVelocity();
          }
        }

        // Exact physical friction, inelastic impact & slack-cable snap heat
        for (let i = 0; i < contactSolvers.length; i++) {
          this.thermalLoss += contactSolvers[i].computeStepHeat(h);
        }
        for (let i = 0; i < holonomicJoints.length; i++) {
          if (holonomicJoints[i].snapHeat > 0) {
            this.thermalLoss += holonomicJoints[i].snapHeat;
            holonomicJoints[i].snapHeat = 0;
          }
        }

        // 7. Resting Contact Position Stabilization
        if (contactSolvers.length > 0) {
          for (let iter = 0; iter < this.positionIterations; iter++) {
            for (let i = 0; i < contactSolvers.length; i++) {
              contactSolvers[i].solvePosition();
            }
          }
          for (let i = 0; i < n; i++) {
            if (bodies[i].type !== "static") bodies[i].updateWorldTransform();
          }
        }

        // Accumulate contact impulses across all substeps so N = sum(jn)/dt is exact & flicker-free!
        for (let i = 0; i < contactSolvers.length; i++) {
          const cs = contactSolvers[i];
          for (let k = 0; k < cs.points.length; k++) {
            const cp = cs.points[k];
            if (cp.jn <= 0 && Math.abs(cp.jt) <= 0) continue;
            const key = `${cs.bodyA.id}_${cs.bodyB.id}_${k}`;
            let rec = contactAccumMap.get(key);
            if (!rec) {
              rec = {
                x: cp.point.x,
                y: cp.point.y,
                nx: cs.normal.x,
                ny: cs.normal.y,
                tx: cs.tangent.x,
                ty: cs.tangent.y,
                jnSum: 0,
                jtSum: 0,
                bodyA: cs.bodyA,
                bodyB: cs.bodyB,
              };
              contactAccumMap.set(key, rec);
            } else {
              rec.x = cp.point.x;
              rec.y = cp.point.y;
              rec.nx = cs.normal.x;
              rec.ny = cs.normal.y;
              rec.tx = cs.tangent.x;
              rec.ty = cs.tangent.y;
            }
            rec.jnSum += cp.jn;
            rec.jtSum += cp.jt;
          }
        }
      }

      this.time += dt;

      // Exact frame-averaged constraint reaction forces & tensions (Σ j / dt)
      for (let i = 0; i < this.constraints.length; i++) {
        const c = this.constraints[i];
        if (c.kind === "pin") {
          c.reactionForce = Math.hypot(c.frameImpX || 0, c.frameImpY || 0) / dt;
        } else if (c.kind === "weld" && c._pinHelper) {
          c.reactionForce =
            Math.hypot(c._pinHelper.frameImpX || 0, c._pinHelper.frameImpY || 0) / dt;
        } else if (c.kind === "rod") {
          c.tensionForce = (c.frameImp || 0) / dt;
        } else if (c.kind === "pulley") {
          c.tension = Math.max(0, (c.frameImp || 0) / dt);
        } else if (c.kind === "prismatic") {
          c.normalForce = Math.abs(c.frameImp || 0) / dt;
        } else if (c.kind === "gear") {
          c.transmittedTorque = Math.abs(c.frameImp || 0) / dt;
        }
      }

      this.liveContacts = [];
      for (const rec of contactAccumMap.values()) {
        const fn = rec.jnSum / dt;
        const ft = rec.jtSum / dt;
        if (fn > 0.02) {
          this.liveContacts.push({
            x: rec.x,
            y: rec.y,
            nx: rec.nx,
            ny: rec.ny,
            tx: rec.tx,
            ty: rec.ty,
            normalForce: fn,
            frictionForce: ft,
            bodyAId: rec.bodyA.id,
            bodyBId: rec.bodyB.id,
          });
        }
        rec.bodyA.contactNormalMag += fn;
        rec.bodyB.contactNormalMag += fn;
        rec.bodyA.contactFrictionMag += Math.abs(ft);
        rec.bodyB.contactFrictionMag += Math.abs(ft);
      }

      for (let i = 0; i < n; i++) {
        const b = bodies[i];
        b.ax = (b.vx - prevVx[i]) / dt;
        b.ay = (b.vy - prevVy[i]) / dt;
        b.alpha = (b.omega - prevW[i]) / dt;

        if (b.type !== "static") {
          const last = b.trail[b.trail.length - 1];
          if (!last || Math.hypot(b.x - last.x, b.y - last.y) > 0.025) {
            b.trail.push({ x: b.x, y: b.y });
            const trailCap = this.maxTrailLength || b.maxTrail || 320;
            while (b.trail.length > trailCap) b.trail.shift();
          }
        }

        // Emit circular acoustic / phase wavefronts with sub-frame position interpolation!
        if (b.waveEmitter) {
          const period = 1 / Math.max(0.2, b.waveFreq || 2.0);
          const maxAge = 15.0 / Math.max(0.4, b.waveSpeed || 3.0);
          while (this.time >= b.nextWaveEmitTime - 1e-9) {
            const tEmit = b.nextWaveEmitTime;
            const lag = Math.max(0, Math.min(dt, this.time - tEmit));
            b.waveFronts.push({
              x: b.x - b.vx * lag,
              y: b.y - b.vy * lag,
              tEmit,
            });
            b.nextWaveEmitTime += period;
            if (b.waveFronts.length > 56) b.waveFronts.shift();
          }
          while (
            b.waveFronts.length > 0 &&
            this.time - b.waveFronts[0].tEmit > maxAge
          ) {
            b.waveFronts.shift();
          }
        }
      }

      this.recordHistoryFrame();
    }

    computeEnergies() {
      let ek = 0;
      let ep = 0;
      let es = 0;

      const gMag = -this.gravity.y;
      const omega2 = this.frameOmega * this.frameOmega;

      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (b.type !== "dynamic") continue;
        ek += b.kineticEnergy();
        ep += b.mass * (gMag * (b.y - this.datumY) - this.gravity.x * b.x);

        // Rotating-frame Jacobi Centrifugal Potential: -1/2 m Omega² r²
        if (omega2 > 0) {
          ep -= 0.5 * b.mass * omega2 * (b.x * b.x + b.y * b.y);
        }

        // Global Uniform Conservative Electric Potential: -q E · r
        // (Bounded FieldZones with sharp spatial edges have non-zero boundary curl ∇×E ≠ 0 so only global E has a continuous single-valued potential;
        //  for a single static FieldZone that still contains the particle, include its smooth interior potential when all zones are infinite/contained.)
        if (b.charge !== 0) {
          ep -= b.charge * (this.electricField.x * b.x + this.electricField.y * b.y);
          for (let k = 0; k < this.fields.length; k++) {
            const fz = this.fields[k];
            if (fz.enabled && fz.waveform === "constant" && (fz.ex !== 0 || fz.ey !== 0)) {
              // Continuous clamped parallel-plate potential along field normal (no jump when exiting plate gap!)
              const dx = b.x - fz.x;
              const dy = b.y - fz.y;
              const c = Math.cos(-fz.angle);
              const s = Math.sin(-fz.angle);
              const lx = Math.max(-fz.width * 0.5, Math.min(fz.width * 0.5, dx * c - dy * s));
              const ly = Math.max(-fz.height * 0.5, Math.min(fz.height * 0.5, dx * s + dy * c));
              const eLoc = {
                x: fz.ex * c - fz.ey * s,
                y: fz.ex * s + fz.ey * c,
              };
              if (Math.abs(dx * c - dy * s) <= fz.width * 0.5 || Math.abs(eLoc.y) < 1e-6) {
                ep -= b.charge * (eLoc.x * lx + eLoc.y * ly);
              }
            }
          }
        }

        // Hydrostatic Buoyancy Potential (+ integral of F_b d(depth))
        if (this.buoyancyEnabled) {
          ep += this.computeBuoyancyPotential(b);
        }

        // Stored Electrostatic Capacitor Energy 1/2 C U² (e.g. Capacitor Railgun)
        if (b.isConductor && b.capacitorC > 0) {
          es += 0.5 * b.capacitorC * b.capU * b.capU;
        }
      }

      if (this.ljEnabled) {
        const sig = Math.max(0.12, this.ljSigma);
        const eps = Math.max(0.01, this.ljEpsilon);
        const rc = 2.6 * sig;
        const rc2 = rc * rc;
        const minR2 = 0.42 * sig * sig;
        const invRc2 = (sig * sig) / rc2;
        const s6c = invRc2 * invRc2 * invRc2;
        const s12c = s6c * s6c;
        const uCut = 4 * eps * (s12c - s6c);
        const fCut = (24 * eps * (2 * s12c - s6c)) / rc;

        for (let i = 0; i < this.bodies.length; i++) {
          const bi = this.bodies[i];
          if (bi.shape !== "particle") continue;
          for (let j = i + 1; j < this.bodies.length; j++) {
            const bj = this.bodies[j];
            if (bj.shape !== "particle") continue;
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const dx = bj.x - bi.x;
            const dy = bj.y - bi.y;
            const d2 = dx * dx + dy * dy;
            if (d2 >= rc2 || d2 < 1e-10) continue;
            const r2 = Math.max(minR2, d2);
            const r = Math.sqrt(r2);
            const s2 = (sig * sig) / r2;
            const s6 = s2 * s2 * s2;
            const s12 = s6 * s6;
            const uRaw = 4 * eps * (s12 - s6);
            ep += uRaw - uCut + (r - rc) * fCut;
          }
        }
      }

      if (this.nBodyGravity) {
        const minR2 = 1e-4;
        for (let i = 0; i < this.bodies.length; i++) {
          for (let j = i + 1; j < this.bodies.length; j++) {
            const bi = this.bodies[i];
            const bj = this.bodies[j];
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const d2 = (bj.x - bi.x) ** 2 + (bj.y - bi.y) ** 2;
            const r = Math.sqrt(d2 < minR2 ? minR2 : d2);
            ep -= (this.G * bi.mass * bj.mass) / r;
          }
        }
      }

      if (this.coulombEnabled) {
        const minR2 = 1e-4;
        for (let i = 0; i < this.bodies.length; i++) {
          if (this.bodies[i].charge === 0) continue;
          for (let j = i + 1; j < this.bodies.length; j++) {
            const bi = this.bodies[i];
            const bj = this.bodies[j];
            if (bj.charge === 0) continue;
            if (bi.type !== "dynamic" && bj.type !== "dynamic") continue;
            const d2 = (bj.x - bi.x) ** 2 + (bj.y - bi.y) ** 2;
            const r = Math.sqrt(d2 < minR2 ? minR2 : d2);
            ep += (this.kCoulomb * bi.charge * bj.charge) / r;
          }
        }
      }

      for (let i = 0; i < this.constraints.length; i++) {
        const c = this.constraints[i];
        if (c.potentialEnergy) {
          es += c.potentialEnergy(this);
        }
      }

      return {
        ek,
        ep,
        es,
        thermal: this.thermalLoss,
        mechanical: ek + ep + es,
        total: ek + ep + es + this.thermalLoss,
      };
    }

    computeMomentum() {
      let px = 0;
      let py = 0;
      let lz = 0;
      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (b.type !== "dynamic") continue;
        const bpx = b.mass * b.vx;
        const bpy = b.mass * b.vy;
        px += bpx;
        py += bpy;
        lz += b.x * bpy - b.y * bpx + b.inertia * b.omega;
      }
      return {
        px,
        py,
        pMag: Math.hypot(px, py),
        lz,
      };
    }

    computeCenterOfMass() {
      let mx = 0,
        my = 0,
        mvx = 0,
        mvy = 0,
        mTot = 0;
      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (b.type !== "dynamic") continue;
        mx += b.mass * b.x;
        my += b.mass * b.y;
        mvx += b.mass * b.vx;
        mvy += b.mass * b.vy;
        mTot += b.mass;
      }
      if (mTot <= 0) return { x: 0, y: 0, vx: 0, vy: 0, mass: 0 };
      return {
        x: mx / mTot,
        y: my / mTot,
        vx: mvx / mTot,
        vy: mvy / mTot,
        mass: mTot,
      };
    }

    computeTotalMechanicalEnergy() {
      return this.computeEnergies().mechanical;
    }

    /**
     * Kinetic Theory & Statistical Mechanics Diagnostics (for gas molecules / particles):
     * Returns N, mean translational kinetic energy <Ek> (= k_B T in 2D), and RMS thermal speed v_rms.
     */
    computeThermalStats() {
      let count = 0;
      let sumEk = 0;
      let sumV2 = 0;
      for (let i = 0; i < this.bodies.length; i++) {
        const b = this.bodies[i];
        if (b.type !== "dynamic" || b.shape !== "particle") continue;
        count++;
        const v2 = b.vx * b.vx + b.vy * b.vy;
        sumV2 += v2;
        sumEk += 0.5 * b.mass * v2;
      }
      if (count === 0) return { count: 0, meanEk: 0, rmsSpeed: 0 };
      return {
        count,
        meanEk: sumEk / count,
        rmsSpeed: Math.sqrt(sumV2 / count),
      };
    }

    recordHistoryFrame() {
      const energies = this.computeEnergies();
      const momentum = this.computeMomentum();
      const frame = {
        time: this.time,
        thermalLoss: this.thermalLoss,
        energies,
        momentum,
        bodies: this.bodies.map((b) => ({
          id: b.id,
          x: b.x,
          y: b.y,
          angle: b.angle,
          vx: b.vx,
          vy: b.vy,
          omega: b.omega,
          ax: b.ax,
          ay: b.ay,
          contactN: b.contactNormalMag,
          contactF: b.contactFrictionMag,
          capU: b.capU,
        })),
        contacts: this.liveContacts.map((c) => ({ ...c })),
      };

      this.history.push(frame);
      while (this.history.length > this.maxHistoryFrames) {
        this.history.shift();
      }
    }

    scrubToHistoryIndex(idx) {
      if (idx < 0 || idx >= this.history.length) return;
      const frame = this.history[idx];
      this.time = frame.time;
      this.thermalLoss = frame.thermalLoss;
      this.liveContacts = frame.contacts.map((c) => ({ ...c }));

      for (const snap of frame.bodies) {
        const b = this.getBodyById(snap.id);
        if (!b) continue;
        b.x = snap.x;
        b.y = snap.y;
        b.angle = snap.angle;
        b.vx = snap.vx;
        b.vy = snap.vy;
        b.omega = snap.omega;
        b.ax = snap.ax;
        b.ay = snap.ay;
        b.contactNormalMag = snap.contactN;
        b.contactFrictionMag = snap.contactF;
        if (snap.capU !== undefined) b.capU = snap.capU;
        b.updateWorldTransform();
      }
    }

    serializeScene() {
      return {
        version: 2,
        gravity: { ...this.gravity },
        linearDrag: this.linearDrag,
        frameOmega: this.frameOmega,
        nBodyGravity: this.nBodyGravity,
        G: this.G,
        coulombEnabled: this.coulombEnabled,
        kCoulomb: this.kCoulomb,
        electricField: { ...this.electricField },
        magneticBz: this.magneticBz,
        buoyancyEnabled: this.buoyancyEnabled,
        fluidLevelY: this.fluidLevelY,
        fluidDensity: this.fluidDensity,
        fluidDrag: this.fluidDrag,
        ljEnabled: this.ljEnabled,
        ljEpsilon: this.ljEpsilon,
        ljSigma: this.ljSigma,
        substeps: this.substeps,
        bodies: this.bodies.map((b) => b.serialize()),
        constraints: this.constraints.map((c) => c.serialize()),
        fields: this.fields.map((f) => f.serialize()),
        raySources: this.raySources.map((r) => r.serialize()),
      };
    }

    loadSceneData(data, captureAsAuthored = true) {
      this.clear();
      if (data.gravity) {
        this.gravity.x = data.gravity.x ?? 0;
        this.gravity.y = data.gravity.y ?? -9.81;
      }
      this.linearDrag = data.linearDrag ?? 0;
      this.frameOmega = data.frameOmega ?? 0;
      this.nBodyGravity = !!data.nBodyGravity;
      this.G = data.G ?? 8.0;
      this.coulombEnabled = !!data.coulombEnabled;
      this.kCoulomb = data.kCoulomb ?? 20.0;
      if (data.electricField) {
        this.electricField.x = data.electricField.x ?? 0;
        this.electricField.y = data.electricField.y ?? 0;
      }
      this.magneticBz = data.magneticBz ?? 0;
      this.buoyancyEnabled = !!data.buoyancyEnabled;
      this.fluidLevelY = data.fluidLevelY ?? 1.5;
      this.fluidDensity = data.fluidDensity ?? 12.0;
      this.fluidDrag = data.fluidDrag ?? 0;
      this.ljEnabled = !!data.ljEnabled;
      this.ljEpsilon = data.ljEpsilon ?? 1.6;
      this.ljSigma = data.ljSigma ?? 0.44;
      this.substeps = data.substeps ?? 60;

      for (const bData of data.bodies || []) {
        this.addBody(new RigidBody(bData));
      }
      for (const cData of data.constraints || []) {
        const c = createConstraintFromData(cData);
        if (c) this.addConstraint(c);
      }
      for (const fData of data.fields || []) {
        this.addField(new FieldZone(fData));
      }
      for (const rData of data.raySources || []) {
        this.addRaySource(rData);
      }

      this.recomputeDatum();
      if (captureAsAuthored) {
        this.captureAuthoredState();
      }
    }
  }

  Physika.PhysicsWorld = PhysicsWorld;
})();
