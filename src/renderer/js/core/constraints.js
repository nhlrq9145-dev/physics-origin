(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2 } = Physika;

  let nextConstraintId = 1;

  function resolveEndpointWorld(world, bodyId, localAnchor) {
    if (!bodyId) return { x: localAnchor.x, y: localAnchor.y };
    const b = world.getBodyById(bodyId);
    return b ? b.localToWorld(localAnchor) : { x: localAnchor.x, y: localAnchor.y };
  }

  function wrapAngleDiff(a) {
    let d = a;
    while (d > Math.PI) d -= Math.PI * 2;
    while (d < -Math.PI) d += Math.PI * 2;
    return d;
  }

  /**
   * 1. Revolute / Pin Joint (with Servo Motor + Torsional Spring + Angular Limits)
   */
  class PinJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "pin";
      this.name = opts.name || `铰链_${this.id}`;

      this.bodyAId = opts.bodyAId ?? null;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      this.bodyBId = opts.bodyBId ?? null;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };

      this.collideConnected = opts.collideConnected ?? false;

      // Servo Motor
      this.motorEnabled = opts.motorEnabled ?? false;
      this.motorSpeed = opts.motorSpeed ?? 2.5; // rad/s
      this.maxMotorTorque = opts.maxMotorTorque ?? 80; // N·m

      // Torsional Spring: tau = -k_theta * (relAngle - restAngle) - c_theta * relOmega
      this.torsionStiffness = Math.max(0, opts.torsionStiffness ?? 0.0); // N·m/rad
      this.torsionDamping = Math.max(0, opts.torsionDamping ?? 0.0); // N·m·s/rad
      this.restAngle = opts.restAngle ?? null; // initialized lazily if null

      this.reactionForce = 0;
    }

    getWorldAnchors(world) {
      return {
        pA: resolveEndpointWorld(world, this.bodyAId, this.localA),
        pB: resolveEndpointWorld(world, this.bodyBId, this.localB),
      };
    }

    ensureRestAngle(world) {
      if (this.restAngle !== null) return;
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      this.restAngle = (b ? b.angle : 0) - (a ? a.angle : 0);
    }

    applyForce(world, dtKick) {
      if (this.torsionStiffness <= 0 && this.torsionDamping <= 0) return 0;
      this.ensureRestAngle(world);
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!a && !b) return 0;

      const relAng = wrapAngleDiff((b ? b.angle : 0) - (a ? a.angle : 0) - this.restAngle);
      const relW = (b ? b.omega : 0) - (a ? a.omega : 0);
      const tau = -this.torsionStiffness * relAng - this.torsionDamping * relW;

      if (a && a.invInertia > 0) a.omega -= a.invInertia * tau * dtKick;
      if (b && b.invInertia > 0) b.omega += b.invInertia * tau * dtKick;

      return Math.max(0, this.torsionDamping * relW * relW * dtKick);
    }

    potentialEnergy(world) {
      if (this.torsionStiffness <= 0) return 0;
      this.ensureRestAngle(world);
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      const relAng = wrapAngleDiff((b ? b.angle : 0) - (a ? a.angle : 0) - this.restAngle);
      return 0.5 * this.torsionStiffness * relAng * relAng;
    }

    captureShakeBasis(world) {
      this.ensureRestAngle(world);
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;
      this.rA0 = a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 };
      this.rB0 = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };
    }

    solvePosition(world, h, updateVel = true) {
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!a && !b) return;

      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;
      const cx = pB.x - pA.x;
      const cy = pB.y - pA.y;
      if (cx * cx + cy * cy < 1e-18) return;

      const rA = this.rA0 || (a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 });
      const rB = this.rB0 || (b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 });
      const rAcur = a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 };
      const rBcur = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };
      const imA = a ? a.invMass : 0;
      const iiA = a ? a.invInertia : 0;
      const imB = b ? b.invMass : 0;
      const iiB = b ? b.invInertia : 0;

      const k11 = imA + imB + iiA * rAcur.y * rA.y + iiB * rBcur.y * rB.y;
      const k22 = imA + imB + iiA * rAcur.x * rA.x + iiB * rBcur.x * rB.x;
      const k12 = -iiA * rAcur.x * rA.y - iiB * rBcur.x * rB.y;
      const k21 = -iiA * rAcur.y * rA.x - iiB * rBcur.y * rB.x;
      const det = k11 * k22 - k12 * k21;
      if (Math.abs(det) < 1e-14) return;
      const invDet = 1 / det;

      const lx = -(k22 * cx - k12 * cy) * invDet;
      const ly = -(-k21 * cx + k11 * cy) * invDet;
      if (updateVel) {
        this.frameImpX = (this.frameImpX || 0) + lx / h;
        this.frameImpY = (this.frameImpY || 0) + ly / h;
      }

      if (a && imA + iiA > 0) {
        const dx = -imA * lx;
        const dy = -imA * ly;
        const da = -iiA * (rA.x * ly - rA.y * lx);
        a.x += dx;
        a.y += dy;
        a.angle += da;
        if (updateVel) {
          a.vx += dx / h;
          a.vy += dy / h;
          a.omega += da / h;
        }
        a.updateWorldTransform();
      }
      if (b && imB + iiB > 0) {
        const dx = imB * lx;
        const dy = imB * ly;
        const da = iiB * (rB.x * ly - rB.y * lx);
        b.x += dx;
        b.y += dy;
        b.angle += da;
        if (updateVel) {
          b.vx += dx / h;
          b.vy += dy / h;
          b.omega += da / h;
        }
        b.updateWorldTransform();
      }
    }

    preStep(world, h) {
      this.bA = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      this.bB = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!this.bA && !this.bB) return;

      const pA = this.bA ? this.bA.localToWorld(this.localA) : this.localA;
      const pB = this.bB ? this.bB.localToWorld(this.localB) : this.localB;

      this.rA = this.bA ? { x: pA.x - this.bA.x, y: pA.y - this.bA.y } : { x: 0, y: 0 };
      this.rB = this.bB ? { x: pB.x - this.bB.x, y: pB.y - this.bB.y } : { x: 0, y: 0 };

      const imA = this.bA ? this.bA.invMass : 0;
      const iiA = this.bA ? this.bA.invInertia : 0;
      const imB = this.bB ? this.bB.invMass : 0;
      const iiB = this.bB ? this.bB.invInertia : 0;

      this.k11 = imA + imB + iiA * this.rA.y * this.rA.y + iiB * this.rB.y * this.rB.y;
      this.k22 = imA + imB + iiA * this.rA.x * this.rA.x + iiB * this.rB.x * this.rB.x;
      this.k12 = -iiA * this.rA.x * this.rA.y - iiB * this.rB.x * this.rB.y;

      this.h = h;
      this.impAccumX = 0;
      this.impAccumY = 0;
    }

    solveVelocity() {
      const a = this.bA;
      const b = this.bB;
      if (!a && !b) return;

      if (this.motorEnabled) {
        const iiA = a ? a.invInertia : 0;
        const iiB = b ? b.invInertia : 0;
        const invI = iiA + iiB;
        if (invI > 1e-12) {
          const wA = a ? a.omega : 0;
          const wB = b ? b.omega : 0;
          const dw = wB - wA - this.motorSpeed;
          const maxImp = this.maxMotorTorque * this.h;
          const motorImp = Vec2.clamp(-dw / invI, -maxImp, maxImp);
          if (a) a.omega -= iiA * motorImp;
          if (b) b.omega += iiB * motorImp;
        }
      }

      const vxA = a ? a.vx - a.omega * this.rA.y : 0;
      const vyA = a ? a.vy + a.omega * this.rA.x : 0;
      const vxB = b ? b.vx - b.omega * this.rB.y : 0;
      const vyB = b ? b.vy + b.omega * this.rB.x : 0;

      const rhsX = -(vxB - vxA);
      const rhsY = -(vyB - vyA);

      const det = this.k11 * this.k22 - this.k12 * this.k12;
      if (Math.abs(det) < 1e-14) return;
      const invDet = 1 / det;

      const jx = (this.k22 * rhsX - this.k12 * rhsY) * invDet;
      const jy = (-this.k12 * rhsX + this.k11 * rhsY) * invDet;

      this.impAccumX += jx;
      this.impAccumY += jy;
      this.frameImpX = (this.frameImpX || 0) + jx;
      this.frameImpY = (this.frameImpY || 0) + jy;
      this.reactionForce = Math.hypot(this.impAccumX, this.impAccumY) / this.h;

      if (a) {
        a.vx -= a.invMass * jx;
        a.vy -= a.invMass * jy;
        a.omega -= a.invInertia * (this.rA.x * jy - this.rA.y * jx);
      }
      if (b) {
        b.vx += b.invMass * jx;
        b.vy += b.invMass * jy;
        b.omega += b.invInertia * (this.rB.x * jy - this.rB.y * jx);
      }
    }

    serialize() {
      return {
        id: this.id,
        kind: "pin",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        collideConnected: this.collideConnected,
        motorEnabled: this.motorEnabled,
        motorSpeed: this.motorSpeed,
        maxMotorTorque: this.maxMotorTorque,
        torsionStiffness: this.torsionStiffness,
        torsionDamping: this.torsionDamping,
        restAngle: this.restAngle,
      };
    }
  }

  /**
   * 2. Distance Rod / Tension Rope Constraint
   */
  class DistanceJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "rod";
      this.name = opts.name || `刚杆_${this.id}`;

      this.bodyAId = opts.bodyAId ?? null;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      this.bodyBId = opts.bodyBId ?? null;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };

      this.length = Math.max(0.05, opts.length ?? 2.0);
      this.ropeOnly = opts.ropeOnly ?? false;
      this.collideConnected = opts.collideConnected ?? true;
      this.tensionForce = 0;
    }

    getWorldAnchors(world) {
      return {
        pA: resolveEndpointWorld(world, this.bodyAId, this.localA),
        pB: resolveEndpointWorld(world, this.bodyBId, this.localB),
      };
    }

    captureShakeBasis(world) {
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;
      const dx = pB.x - pA.x;
      const dy = pB.y - pA.y;
      const dist = Math.hypot(dx, dy);
      this.u0 = dist > 1e-7 ? { x: dx / dist, y: dy / dist } : { x: 1, y: 0 };
      this.rA0 = a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 };
      this.rB0 = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };
      this.wasSlack = this.ropeOnly && dist < this.length - 1e-4;
      this.snapHeat = 0;
    }

    solvePosition(world, h, updateVel = true) {
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!a && !b) return;

      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;
      const dx = pB.x - pA.x;
      const dy = pB.y - pA.y;
      const dist = Math.hypot(dx, dy);
      if (dist < 1e-7) return;
      const C = dist - this.length;
      if (this.ropeOnly && C <= 0) return;
      if (Math.abs(C) < 1e-11) return;

      const uCur = { x: dx / dist, y: dy / dist };
      const u = this.u0 || uCur;
      const rA = this.rA0 || (a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 });
      const rB = this.rB0 || (b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 });
      const rAcur = a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 };
      const rBcur = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };
      const imA = a ? a.invMass : 0;
      const iiA = a ? a.invInertia : 0;
      const imB = b ? b.invMass : 0;
      const iiB = b ? b.invInertia : 0;
      const crA = rA.x * u.y - rA.y * u.x;
      const crB = rB.x * u.y - rB.y * u.x;
      const crAcur = rAcur.x * uCur.y - rAcur.y * uCur.x;
      const crBcur = rBcur.x * uCur.y - rBcur.y * uCur.x;
      const dotU = uCur.x * u.x + uCur.y * u.y;
      const invMass = (imA + imB) * dotU + iiA * crAcur * crA + iiB * crBcur * crB;
      if (Math.abs(invMass) < 1e-12) return;

      const lambda = -C / invMass;
      const px = lambda * u.x;
      const py = lambda * u.y;
      const doVel = updateVel && !this.wasSlack;
      if (doVel) {
        this.frameImp = (this.frameImp || 0) - lambda / h;
      }

      if (a && imA + iiA > 0) {
        const qx = -imA * px;
        const qy = -imA * py;
        const qa = -iiA * (rA.x * py - rA.y * px);
        a.x += qx;
        a.y += qy;
        a.angle += qa;
        if (doVel) {
          a.vx += qx / h;
          a.vy += qy / h;
          a.omega += qa / h;
        }
        a.updateWorldTransform();
      }
      if (b && imB + iiB > 0) {
        const qx = imB * px;
        const qy = imB * py;
        const qa = iiB * (rB.x * py - rB.y * px);
        b.x += qx;
        b.y += qy;
        b.angle += qa;
        if (doVel) {
          b.vx += qx / h;
          b.vy += qy / h;
          b.omega += qa / h;
        }
        b.updateWorldTransform();
      }
    }

    preStep(world, h) {
      this.bA = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      this.bB = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      this.h = h;
      this.impAccum = 0;

      const pA = this.bA ? this.bA.localToWorld(this.localA) : this.localA;
      const pB = this.bB ? this.bB.localToWorld(this.localB) : this.localB;

      this.rA = this.bA ? { x: pA.x - this.bA.x, y: pA.y - this.bA.y } : { x: 0, y: 0 };
      this.rB = this.bB ? { x: pB.x - this.bB.x, y: pB.y - this.bB.y } : { x: 0, y: 0 };

      const dx = pB.x - pA.x;
      const dy = pB.y - pA.y;
      const dist = Math.hypot(dx, dy);
      this.u = dist > 1e-6 ? { x: dx / dist, y: dy / dist } : { x: 1, y: 0 };

      const imA = this.bA ? this.bA.invMass : 0;
      const iiA = this.bA ? this.bA.invInertia : 0;
      const imB = this.bB ? this.bB.invMass : 0;
      const iiB = this.bB ? this.bB.invInertia : 0;

      const crA = Vec2.cross(this.rA, this.u);
      const crB = Vec2.cross(this.rB, this.u);
      const invMass = imA + imB + iiA * crA * crA + iiB * crB * crB;
      this.effMass = invMass > 1e-12 ? 1 / invMass : 0;

      const err = dist - this.length;
      this.slack = this.ropeOnly && err < -1e-5;
      if (this.slack) this.tensionForce = 0;
    }

    solveVelocity() {
      if (this.slack || this.effMass === 0) return;
      const a = this.bA;
      const b = this.bB;

      const vxA = a ? a.vx - a.omega * this.rA.y : 0;
      const vyA = a ? a.vy + a.omega * this.rA.x : 0;
      const vxB = b ? b.vx - b.omega * this.rB.y : 0;
      const vyB = b ? b.vy + b.omega * this.rB.x : 0;

      const vRel = (vxB - vxA) * this.u.x + (vyB - vyA) * this.u.y;
      let lambda = -vRel * this.effMass;

      if (this.ropeOnly) {
        const nextAccum = Math.min(0, this.impAccum + lambda);
        lambda = nextAccum - this.impAccum;
        this.impAccum = nextAccum;
      } else {
        this.impAccum += lambda;
      }

      this.tensionForce = -this.impAccum / this.h;
      this.frameImp = (this.frameImp || 0) - lambda;

      const px = lambda * this.u.x;
      const py = lambda * this.u.y;
      const trackSnap = this.wasSlack && lambda !== 0;
      const ke0 = trackSnap ? (a ? a.kineticEnergy() : 0) + (b ? b.kineticEnergy() : 0) : 0;

      if (a) {
        a.vx -= a.invMass * px;
        a.vy -= a.invMass * py;
        a.omega -= a.invInertia * (this.rA.x * py - this.rA.y * px);
      }
      if (b) {
        b.vx += b.invMass * px;
        b.vy += b.invMass * py;
        b.omega += b.invInertia * (this.rB.x * py - this.rB.y * px);
      }
      if (trackSnap) {
        const ke1 = (a ? a.kineticEnergy() : 0) + (b ? b.kineticEnergy() : 0);
        if (ke0 > ke1) this.snapHeat = (this.snapHeat || 0) + (ke0 - ke1);
      }
    }

    serialize() {
      return {
        id: this.id,
        kind: "rod",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        length: this.length,
        ropeOnly: this.ropeOnly,
        collideConnected: this.collideConnected,
      };
    }
  }

  /**
   * 3. Hookean Spring-Damper Element (Ideal lossless default c = 0)
   */
  class SpringJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "spring";
      this.name = opts.name || `弹簧_${this.id}`;

      this.bodyAId = opts.bodyAId ?? null;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      this.bodyBId = opts.bodyBId ?? null;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };

      this.restLength = Math.max(0.05, opts.restLength ?? 2.0);
      this.stiffness = Math.max(0.1, opts.stiffness ?? 60.0);
      this.damping = Math.max(0, opts.damping ?? 0.0);
      this.collideConnected = opts.collideConnected ?? true;

      this.currentLength = this.restLength;
      this.springForce = 0;
    }

    getWorldAnchors(world) {
      return {
        pA: resolveEndpointWorld(world, this.bodyAId, this.localA),
        pB: resolveEndpointWorld(world, this.bodyBId, this.localB),
      };
    }

    applyForce(world, h) {
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!a && !b) return 0;

      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;

      const dx = pB.x - pA.x;
      const dy = pB.y - pA.y;
      const dist = Math.hypot(dx, dy);
      this.currentLength = dist;
      if (dist < 1e-6) return 0;

      const ux = dx / dist;
      const uy = dy / dist;

      const rA = a ? { x: pA.x - a.x, y: pA.y - a.y } : { x: 0, y: 0 };
      const rB = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };

      const vxA = a ? a.vx - a.omega * rA.y : 0;
      const vyA = a ? a.vy + a.omega * rA.x : 0;
      const vxB = b ? b.vx - b.omega * rB.y : 0;
      const vyB = b ? b.vy + b.omega * rB.x : 0;

      const vRel = (vxB - vxA) * ux + (vyB - vyA) * uy;
      const stretch = dist - this.restLength;
      const fTotal = this.stiffness * stretch + this.damping * vRel;
      this.springForce = fTotal;

      const fx = fTotal * ux;
      const fy = fTotal * uy;

      if (a && a.invMass > 0) {
        a.vx += a.invMass * fx * h;
        a.vy += a.invMass * fy * h;
        a.omega += a.invInertia * (rA.x * fy - rA.y * fx) * h;
      }
      if (b && b.invMass > 0) {
        b.vx -= b.invMass * fx * h;
        b.vy -= b.invMass * fy * h;
        b.omega -= b.invInertia * (rB.x * fy - rB.y * fx) * h;
      }

      return Math.max(0, this.damping * vRel * vRel * h);
    }

    potentialEnergy(world) {
      const { pA, pB } = this.getWorldAnchors(world);
      const d = Math.hypot(pB.x - pA.x, pB.y - pA.y);
      const stretch = d - this.restLength;
      return 0.5 * this.stiffness * stretch * stretch;
    }

    serialize() {
      return {
        id: this.id,
        kind: "spring",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        restLength: this.restLength,
        stiffness: this.stiffness,
        damping: this.damping,
        collideConnected: this.collideConnected,
      };
    }
  }

  /**
   * 4. Ideal Pulley Joint
   */
  class PulleyJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "pulley";
      this.name = opts.name || `滑轮组_${this.id}`;

      this.bodyAId = opts.bodyAId;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      this.pulleyA = { x: opts.pulleyA?.x ?? -1, y: opts.pulleyA?.y ?? 4 };

      this.bodyBId = opts.bodyBId;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };
      this.pulleyB = { x: opts.pulleyB?.x ?? 1, y: opts.pulleyB?.y ?? 4 };

      this.ratio = Math.max(0.1, opts.ratio ?? 1.0);
      this.totalLength = Math.max(0.2, opts.totalLength ?? 6.0);
      this.collideConnected = opts.collideConnected ?? true;

      this.tension = 0;
    }

    getWorldAnchors(world) {
      return {
        pA: resolveEndpointWorld(world, this.bodyAId, this.localA),
        pB: resolveEndpointWorld(world, this.bodyBId, this.localB),
        sA: this.pulleyA,
        sB: this.pulleyB,
      };
    }

    solvePosition(world, h, updateVel = true) {
      const a = world.getBodyById(this.bodyAId);
      const b = world.getBodyById(this.bodyBId);
      if (!a || !b) return;

      const pA = a.localToWorld(this.localA);
      const pB = b.localToWorld(this.localB);
      const dAx = pA.x - this.pulleyA.x;
      const dAy = pA.y - this.pulleyA.y;
      const lenA = Math.hypot(dAx, dAy);
      const dBx = pB.x - this.pulleyB.x;
      const dBy = pB.y - this.pulleyB.y;
      const lenB = Math.hypot(dBx, dBy);
      const C = lenA + this.ratio * lenB - this.totalLength;
      if (C <= 1e-8) return;

      const uA = lenA > 1e-5 ? { x: dAx / lenA, y: dAy / lenA } : { x: 0, y: -1 };
      const uB = lenB > 1e-5 ? { x: dBx / lenB, y: dBy / lenB } : { x: 0, y: -1 };
      const rA = { x: pA.x - a.x, y: pA.y - a.y };
      const rB = { x: pB.x - b.x, y: pB.y - b.y };
      const crA = Vec2.cross(rA, uA);
      const crB = Vec2.cross(rB, uB);
      const invMass =
        a.invMass +
        a.invInertia * crA * crA +
        this.ratio * this.ratio * (b.invMass + b.invInertia * crB * crB);
      if (invMass < 1e-12) return;

      const lambda = C / invMass;
      if (updateVel) {
        this.frameImp = (this.frameImp || 0) + lambda / h;
      }
      const qAx = -a.invMass * lambda * uA.x;
      const qAy = -a.invMass * lambda * uA.y;
      const qAa = -a.invInertia * lambda * crA;

      const qBx = -b.invMass * this.ratio * lambda * uB.x;
      const qBy = -b.invMass * this.ratio * lambda * uB.y;
      const qBa = -b.invInertia * this.ratio * lambda * crB;

      a.x += qAx;
      a.y += qAy;
      a.angle += qAa;
      b.x += qBx;
      b.y += qBy;
      b.angle += qBa;
      if (updateVel) {
        a.vx += qAx / h;
        a.vy += qAy / h;
        a.omega += qAa / h;
        b.vx += qBx / h;
        b.vy += qBy / h;
        b.omega += qBa / h;
      }
      a.updateWorldTransform();
      b.updateWorldTransform();
    }

    preStep(world, h) {
      this.bA = world.getBodyById(this.bodyAId);
      this.bB = world.getBodyById(this.bodyBId);
      this.h = h;
      this.impAccum = 0;
      if (!this.bA || !this.bB) return;

      const pA = this.bA.localToWorld(this.localA);
      const pB = this.bB.localToWorld(this.localB);

      this.rA = { x: pA.x - this.bA.x, y: pA.y - this.bA.y };
      this.rB = { x: pB.x - this.bB.x, y: pB.y - this.bB.y };

      const dAx = pA.x - this.pulleyA.x;
      const dAy = pA.y - this.pulleyA.y;
      const lenA = Math.hypot(dAx, dAy);
      this.uA = lenA > 1e-5 ? { x: dAx / lenA, y: dAy / lenA } : { x: 0, y: -1 };

      const dBx = pB.x - this.pulleyB.x;
      const dBy = pB.y - this.pulleyB.y;
      const lenB = Math.hypot(dBx, dBy);
      this.uB = lenB > 1e-5 ? { x: dBx / lenB, y: dBy / lenB } : { x: 0, y: -1 };

      const crA = Vec2.cross(this.rA, this.uA);
      const crB = Vec2.cross(this.rB, this.uB);

      const mA = this.bA.invMass + this.bA.invInertia * crA * crA;
      const mB = this.bB.invMass + this.bB.invInertia * crB * crB;
      const invMass = mA + this.ratio * this.ratio * mB;
      this.effMass = invMass > 1e-12 ? 1 / invMass : 0;
    }

    solveVelocity() {
      const a = this.bA;
      const b = this.bB;
      if (!a || !b || this.effMass === 0) return;

      const vxA = a.vx - a.omega * this.rA.y;
      const vyA = a.vy + a.omega * this.rA.x;
      const vxB = b.vx - b.omega * this.rB.y;
      const vyB = b.vy + b.omega * this.rB.x;

      const cDot =
        vxA * this.uA.x +
        vyA * this.uA.y +
        this.ratio * (vxB * this.uB.x + vyB * this.uB.y);

      let lambda = cDot * this.effMass;
      const newAccum = Math.max(0, this.impAccum + lambda);
      lambda = newAccum - this.impAccum;
      this.impAccum = newAccum;
      this.tension = this.impAccum / this.h;
      this.frameImp = (this.frameImp || 0) + lambda;

      const pAx = -lambda * this.uA.x;
      const pAy = -lambda * this.uA.y;
      const pBx = -this.ratio * lambda * this.uB.x;
      const pBy = -this.ratio * lambda * this.uB.y;

      a.vx += a.invMass * pAx;
      a.vy += a.invMass * pAy;
      a.omega += a.invInertia * (this.rA.x * pAy - this.rA.y * pAx);

      b.vx += b.invMass * pBx;
      b.vy += b.invMass * pBy;
      b.omega += b.invInertia * (this.rB.x * pBy - this.rB.y * pBx);
    }

    serialize() {
      return {
        id: this.id,
        kind: "pulley",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        pulleyA: { ...this.pulleyA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        pulleyB: { ...this.pulleyB },
        ratio: this.ratio,
        totalLength: this.totalLength,
        collideConnected: this.collideConnected,
      };
    }
  }

  /**
   * 5. Prismatic Slider-Guideway Joint (移动导轨副 / 销槽副)
   *    Constrains Body B to translate strictly along axis `localAxisA` relative to Body A (or World).
   *    lockRotation = true -> Prismatic Slider (1 DOF); lockRotation = false -> Pin-in-Slot (2 DOF).
   */
  class PrismaticJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "prismatic";
      this.name = opts.name || `导轨副_${this.id}`;

      this.bodyAId = opts.bodyAId ?? null;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      const ax = opts.localAxisA || { x: 1, y: 0 };
      this.localAxisA = Vec2.normalize(ax);

      this.bodyBId = opts.bodyBId ?? null;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };

      this.lockRotation = opts.lockRotation ?? true;
      this.refAngle = opts.refAngle ?? null;
      this.guideLength = opts.guideLength ?? 6.0; // visual guide rail span (m)
      this.collideConnected = opts.collideConnected ?? false;

      // Optional linear actuator motor
      this.motorEnabled = opts.motorEnabled ?? false;
      this.motorSpeed = opts.motorSpeed ?? 2.0; // m/s
      this.maxMotorForce = opts.maxMotorForce ?? 100; // N

      this.normalForce = 0;
    }

    ensureRefAngle(world) {
      if (this.refAngle !== null) return;
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      this.refAngle = (b ? b.angle : 0) - (a ? a.angle : 0);
    }

    getWorldAnchors(world) {
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const pA = resolveEndpointWorld(world, this.bodyAId, this.localA);
      const pB = resolveEndpointWorld(world, this.bodyBId, this.localB);
      const axisW = a ? Vec2.rotate(this.localAxisA, a.angle) : this.localAxisA;
      return { pA, pB, axisW };
    }

    solvePosition(world, h, updateVel = true) {
      this.ensureRefAngle(world);
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      if (!a && !b) return;

      // 1. Angular lock (if Prismatic rather than Pin-in-Slot)
      if (this.lockRotation) {
        const iiA = a ? a.invInertia : 0;
        const iiB = b ? b.invInertia : 0;
        const invI = iiA + iiB;
        if (invI > 1e-12) {
          const cAng = wrapAngleDiff((b ? b.angle : 0) - (a ? a.angle : 0) - this.refAngle);
          if (Math.abs(cAng) > 1e-9) {
            const impAng = -cAng / invI;
            if (a) {
              a.angle -= iiA * impAng;
              if (updateVel) a.omega -= (iiA * impAng) / h;
              a.updateWorldTransform();
            }
            if (b) {
              b.angle += iiB * impAng;
              if (updateVel) b.omega += (iiB * impAng) / h;
              b.updateWorldTransform();
            }
          }
        }
      }

      // 2. Perpendicular line-of-translation projection: nA · (pB - pA) = 0
      const pA = a ? a.localToWorld(this.localA) : this.localA;
      const pB = b ? b.localToWorld(this.localB) : this.localB;
      const axisW = a ? Vec2.rotate(this.localAxisA, a.angle) : this.localAxisA;
      const perp = { x: -axisW.y, y: axisW.x };

      const dx = pB.x - pA.x;
      const dy = pB.y - pA.y;
      const C = dx * perp.x + dy * perp.y;
      if (Math.abs(C) < 1e-10) return;

      const rA = a ? { x: pA.x + dx - a.x, y: pA.y + dy - a.y } : { x: 0, y: 0 };
      const rB = b ? { x: pB.x - b.x, y: pB.y - b.y } : { x: 0, y: 0 };
      const imA = a ? a.invMass : 0;
      const iiA = a ? a.invInertia : 0;
      const imB = b ? b.invMass : 0;
      const iiB = b ? b.invInertia : 0;

      const sA = Vec2.cross(rA, perp);
      const sB = Vec2.cross(rB, perp);
      const k = imA + imB + iiA * sA * sA + iiB * sB * sB;
      if (k < 1e-12) return;

      const lambda = -C / k;
      if (updateVel) {
        this.frameImp = (this.frameImp || 0) + lambda / h;
      }
      const px = lambda * perp.x;
      const py = lambda * perp.y;

      if (a && imA + iiA > 0) {
        const qx = -imA * px;
        const qy = -imA * py;
        const qa = -iiA * sA * lambda;
        a.x += qx;
        a.y += qy;
        a.angle += qa;
        if (updateVel) {
          a.vx += qx / h;
          a.vy += qy / h;
          a.omega += qa / h;
        }
        a.updateWorldTransform();
      }
      if (b && imB + iiB > 0) {
        const qx = imB * px;
        const qy = imB * py;
        const qa = iiB * sB * lambda;
        b.x += qx;
        b.y += qy;
        b.angle += qa;
        if (updateVel) {
          b.vx += qx / h;
          b.vy += qy / h;
          b.omega += qa / h;
        }
        b.updateWorldTransform();
      }
    }

    preStep(world, h) {
      this.ensureRefAngle(world);
      this.bA = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      this.bB = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      this.h = h;
      this.impAccum = 0;

      const pA = this.bA ? this.bA.localToWorld(this.localA) : this.localA;
      const pB = this.bB ? this.bB.localToWorld(this.localB) : this.localB;
      this.axisW = this.bA ? Vec2.rotate(this.localAxisA, this.bA.angle) : this.localAxisA;
      this.perp = { x: -this.axisW.y, y: this.axisW.x };

      this.rA = this.bA ? { x: pB.x - this.bA.x, y: pB.y - this.bA.y } : { x: 0, y: 0 };
      this.rB = this.bB ? { x: pB.x - this.bB.x, y: pB.y - this.bB.y } : { x: 0, y: 0 };

      const imA = this.bA ? this.bA.invMass : 0;
      const iiA = this.bA ? this.bA.invInertia : 0;
      const imB = this.bB ? this.bB.invMass : 0;
      const iiB = this.bB ? this.bB.invInertia : 0;

      this.sA = Vec2.cross(this.rA, this.perp);
      this.sB = Vec2.cross(this.rB, this.perp);
      const kPerp = imA + imB + iiA * this.sA * this.sA + iiB * this.sB * this.sB;
      this.effMassPerp = kPerp > 1e-12 ? 1 / kPerp : 0;

      this.axA = Vec2.cross(this.rA, this.axisW);
      this.axB = Vec2.cross(this.rB, this.axisW);
      const kAxis = imA + imB + iiA * this.axA * this.axA + iiB * this.axB * this.axB;
      this.effMassAxis = kAxis > 1e-12 ? 1 / kAxis : 0;

      const invI = iiA + iiB;
      this.effInertia = invI > 1e-12 ? 1 / invI : 0;
    }

    solveVelocity() {
      const a = this.bA;
      const b = this.bB;
      if (!a && !b) return;

      // Linear motor along axis
      if (this.motorEnabled && this.effMassAxis > 0) {
        const vxA = a ? a.vx - a.omega * this.rA.y : 0;
        const vyA = a ? a.vy + a.omega * this.rA.x : 0;
        const vxB = b ? b.vx - b.omega * this.rB.y : 0;
        const vyB = b ? b.vy + b.omega * this.rB.x : 0;
        const vAxis = (vxB - vxA) * this.axisW.x + (vyB - vyA) * this.axisW.y;
        const maxImp = this.maxMotorForce * this.h;
        const mImp = Vec2.clamp(-(vAxis - this.motorSpeed) * this.effMassAxis, -maxImp, maxImp);
        const mx = mImp * this.axisW.x;
        const my = mImp * this.axisW.y;
        if (a) {
          a.vx -= a.invMass * mx;
          a.vy -= a.invMass * my;
          a.omega -= a.invInertia * this.axA * mImp;
        }
        if (b) {
          b.vx += b.invMass * mx;
          b.vy += b.invMass * my;
          b.omega += b.invInertia * this.axB * mImp;
        }
      }

      // Angular lock
      if (this.lockRotation && this.effInertia > 0) {
        const wA = a ? a.omega : 0;
        const wB = b ? b.omega : 0;
        const jAng = -(wB - wA) * this.effInertia;
        if (a) a.omega -= a.invInertia * jAng;
        if (b) b.omega += b.invInertia * jAng;
      }

      // Zero lateral velocity perpendicular to guideway
      if (this.effMassPerp > 0) {
        const vxA = a ? a.vx - a.omega * this.rA.y : 0;
        const vyA = a ? a.vy + a.omega * this.rA.x : 0;
        const vxB = b ? b.vx - b.omega * this.rB.y : 0;
        const vyB = b ? b.vy + b.omega * this.rB.x : 0;
        const vPerp = (vxB - vxA) * this.perp.x + (vyB - vyA) * this.perp.y;
        const lambda = -vPerp * this.effMassPerp;
        this.impAccum += lambda;
        this.normalForce = Math.abs(this.impAccum) / this.h;
        this.frameImp = (this.frameImp || 0) + lambda;

        const px = lambda * this.perp.x;
        const py = lambda * this.perp.y;
        if (a) {
          a.vx -= a.invMass * px;
          a.vy -= a.invMass * py;
          a.omega -= a.invInertia * this.sA * lambda;
        }
        if (b) {
          b.vx += b.invMass * px;
          b.vy += b.invMass * py;
          b.omega += b.invInertia * this.sB * lambda;
        }
      }
    }

    serialize() {
      return {
        id: this.id,
        kind: "prismatic",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        localAxisA: { ...this.localAxisA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        lockRotation: this.lockRotation,
        refAngle: this.refAngle,
        guideLength: this.guideLength,
        collideConnected: this.collideConnected,
        motorEnabled: this.motorEnabled,
        motorSpeed: this.motorSpeed,
        maxMotorForce: this.maxMotorForce,
      };
    }
  }

  /**
   * 6. Rigid Weld / Breakable Fracture Joint (刚性固接 / 可断裂焊缝)
   */
  class WeldJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "weld";
      this.name = opts.name || `固接焊缝_${this.id}`;

      this.bodyAId = opts.bodyAId ?? null;
      this.localA = { x: opts.localA?.x ?? 0, y: opts.localA?.y ?? 0 };
      this.bodyBId = opts.bodyBId ?? null;
      this.localB = { x: opts.localB?.x ?? 0, y: opts.localB?.y ?? 0 };

      this.refAngle = opts.refAngle ?? null;
      this.breakForce = opts.breakForce ?? 0; // 0 = unbreakable
      this.broken = false;
      this.collideConnected = opts.collideConnected ?? false;
      this.reactionForce = 0;

      this._pinHelper = new PinJoint({
        bodyAId: this.bodyAId,
        localA: this.localA,
        bodyBId: this.bodyBId,
        localB: this.localB,
      });
    }

    ensureRefAngle(world) {
      if (this.refAngle !== null) return;
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      this.refAngle = (b ? b.angle : 0) - (a ? a.angle : 0);
    }

    getWorldAnchors(world) {
      return {
        pA: resolveEndpointWorld(world, this.bodyAId, this.localA),
        pB: resolveEndpointWorld(world, this.bodyBId, this.localB),
      };
    }

    captureShakeBasis(world) {
      if (this.broken) return;
      this.ensureRefAngle(world);
      this._pinHelper.bodyAId = this.bodyAId;
      this._pinHelper.bodyBId = this.bodyBId;
      this._pinHelper.localA = this.localA;
      this._pinHelper.localB = this.localB;
      this._pinHelper.captureShakeBasis(world);
    }

    solvePosition(world, h, updateVel = true) {
      if (this.broken) return;
      this.ensureRefAngle(world);
      const a = this.bodyAId ? world.getBodyById(this.bodyAId) : null;
      const b = this.bodyBId ? world.getBodyById(this.bodyBId) : null;
      const iiA = a ? a.invInertia : 0;
      const iiB = b ? b.invInertia : 0;
      const invI = iiA + iiB;
      if (invI > 1e-12) {
        const cAng = wrapAngleDiff((b ? b.angle : 0) - (a ? a.angle : 0) - this.refAngle);
        const imp = -cAng / invI;
        if (a) {
          a.angle -= iiA * imp;
          if (updateVel) a.omega -= (iiA * imp) / h;
          a.updateWorldTransform();
        }
        if (b) {
          b.angle += iiB * imp;
          if (updateVel) b.omega += (iiB * imp) / h;
          b.updateWorldTransform();
        }
      }
      this._pinHelper.solvePosition(world, h, updateVel);
    }

    preStep(world, h) {
      if (this.broken) return;
      this._pinHelper.preStep(world, h);
      this.bA = this._pinHelper.bA;
      this.bB = this._pinHelper.bB;
      const iiA = this.bA ? this.bA.invInertia : 0;
      const iiB = this.bB ? this.bB.invInertia : 0;
      this.effInertia = iiA + iiB > 1e-12 ? 1 / (iiA + iiB) : 0;
    }

    solveVelocity() {
      if (this.broken) return;
      const a = this.bA;
      const b = this.bB;
      if (this.effInertia > 0) {
        const wA = a ? a.omega : 0;
        const wB = b ? b.omega : 0;
        const jAng = -(wB - wA) * this.effInertia;
        if (a) a.omega -= a.invInertia * jAng;
        if (b) b.omega += b.invInertia * jAng;
      }
      this._pinHelper.solveVelocity();
      this.reactionForce = this._pinHelper.reactionForce;
      if (this.breakForce > 0 && this.reactionForce > this.breakForce) {
        this.broken = true;
      }
    }

    serialize() {
      return {
        id: this.id,
        kind: "weld",
        name: this.name,
        bodyAId: this.bodyAId,
        localA: { ...this.localA },
        bodyBId: this.bodyBId,
        localB: { ...this.localB },
        refAngle: this.refAngle,
        breakForce: this.breakForce,
        collideConnected: this.collideConnected,
      };
    }
  }

  /**
   * 7. Ideal Gear Pair Constraint (齿轮副: (thetaA - thetaA0) + ratio * (thetaB - thetaB0) = 0)
   */
  class GearJoint {
    constructor(opts = {}) {
      this.id = opts.id || nextConstraintId++;
      if (this.id >= nextConstraintId) nextConstraintId = this.id + 1;
      this.kind = "gear";
      this.name = opts.name || `齿轮副_${this.id}`;

      this.bodyAId = opts.bodyAId;
      this.bodyBId = opts.bodyBId;
      this.ratio = opts.ratio ?? 1.0; // e.g. +R_B / R_A for external meshing gears (opposite spin!)
      this.thetaA0 = opts.thetaA0 ?? null;
      this.thetaB0 = opts.thetaB0 ?? null;
      this.collideConnected = opts.collideConnected ?? false;
      this.transmittedTorque = 0;
    }

    ensureRef(world) {
      if (this.thetaA0 !== null && this.thetaB0 !== null) return;
      const a = world.getBodyById(this.bodyAId);
      const b = world.getBodyById(this.bodyBId);
      this.thetaA0 = a ? a.angle : 0;
      this.thetaB0 = b ? b.angle : 0;
    }

    getWorldAnchors(world) {
      const a = world.getBodyById(this.bodyAId);
      const b = world.getBodyById(this.bodyBId);
      return {
        pA: a ? { x: a.x, y: a.y } : { x: 0, y: 0 },
        pB: b ? { x: b.x, y: b.y } : { x: 0, y: 0 },
      };
    }

    solvePosition(world, h, updateVel = true) {
      this.ensureRef(world);
      const a = world.getBodyById(this.bodyAId);
      const b = world.getBodyById(this.bodyBId);
      if (!a || !b) return;
      const invI = a.invInertia + this.ratio * this.ratio * b.invInertia;
      if (invI < 1e-12) return;
      const C = a.angle - this.thetaA0 + this.ratio * (b.angle - this.thetaB0);
      if (Math.abs(C) < 1e-10) return;
      const lambda = -C / invI;
      if (updateVel) {
        this.frameImp = (this.frameImp || 0) + lambda / h;
      }
      const da = a.invInertia * lambda;
      const db = b.invInertia * this.ratio * lambda;
      a.angle += da;
      b.angle += db;
      if (updateVel) {
        a.omega += da / h;
        b.omega += db / h;
      }
      a.updateWorldTransform();
      b.updateWorldTransform();
    }

    preStep(world, h) {
      this.ensureRef(world);
      this.bA = world.getBodyById(this.bodyAId);
      this.bB = world.getBodyById(this.bodyBId);
      this.h = h;
      this.impAccum = 0;
      if (!this.bA || !this.bB) return;
      const invI =
        this.bA.invInertia + this.ratio * this.ratio * this.bB.invInertia;
      this.effInertia = invI > 1e-12 ? 1 / invI : 0;
    }

    solveVelocity() {
      if (!this.bA || !this.bB || this.effInertia === 0) return;
      const cDot = this.bA.omega + this.ratio * this.bB.omega;
      const lambda = -cDot * this.effInertia;
      this.impAccum += lambda;
      this.transmittedTorque = Math.abs(this.impAccum) / this.h;
      this.frameImp = (this.frameImp || 0) + lambda;
      this.bA.omega += this.bA.invInertia * lambda;
      this.bB.omega += this.bB.invInertia * this.ratio * lambda;
    }

    serialize() {
      return {
        id: this.id,
        kind: "gear",
        name: this.name,
        bodyAId: this.bodyAId,
        bodyBId: this.bodyBId,
        ratio: this.ratio,
        thetaA0: this.thetaA0,
        thetaB0: this.thetaB0,
        collideConnected: this.collideConnected,
      };
    }
  }

  function createConstraintFromData(data) {
    if (data.kind === "pin") return new PinJoint(data);
    if (data.kind === "rod") return new DistanceJoint(data);
    if (data.kind === "spring") return new SpringJoint(data);
    if (data.kind === "pulley") return new PulleyJoint(data);
    if (data.kind === "prismatic") return new PrismaticJoint(data);
    if (data.kind === "weld") return new WeldJoint(data);
    if (data.kind === "gear") return new GearJoint(data);
    return null;
  }

  Physika.PinJoint = PinJoint;
  Physika.DistanceJoint = DistanceJoint;
  Physika.SpringJoint = SpringJoint;
  Physika.PulleyJoint = PulleyJoint;
  Physika.PrismaticJoint = PrismaticJoint;
  Physika.WeldJoint = WeldJoint;
  Physika.GearJoint = GearJoint;
  Physika.createConstraintFromData = createConstraintFromData;
})();
