(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2 } = Physika;

  function aabbOverlap(a, b) {
    return !(
      a.maxX < b.minX ||
      a.minX > b.maxX ||
      a.maxY < b.minY ||
      a.minY > b.maxY
    );
  }

  function isRound(b) {
    return b.shape === "circle" || b.shape === "particle";
  }

  /**
   * Detect collision between Body A and Body B.
   * Normal ALWAYS points from A toward B.
   */
  function detectCollision(bodyA, bodyB) {
    if (bodyA.invMass === 0 && bodyB.invMass === 0) return null;
    if (!aabbOverlap(bodyA.aabb, bodyB.aabb)) return null;

    // 1. Circular Arc Track Collisions (Concave & Convex C-infinity smooth analytical surface!)
    if (bodyA.shape === "arc" && isRound(bodyB)) {
      return collideArcCircle(bodyA, bodyB);
    }
    if (isRound(bodyA) && bodyB.shape === "arc") {
      const m = collideArcCircle(bodyB, bodyA);
      if (!m) return null;
      return {
        bodyA,
        bodyB,
        normal: { x: -m.normal.x, y: -m.normal.y },
        contacts: m.contacts,
      };
    }
    if (bodyA.shape === "arc" && bodyB.shape !== "arc") {
      return collideArcPolygon(bodyA, bodyB);
    }
    if (bodyA.shape !== "arc" && bodyB.shape === "arc") {
      const m = collideArcPolygon(bodyB, bodyA);
      if (!m) return null;
      return {
        bodyA,
        bodyB,
        normal: { x: -m.normal.x, y: -m.normal.y },
        contacts: m.contacts,
      };
    }
    if (bodyA.shape === "arc" && bodyB.shape === "arc") {
      return null;
    }

    // 2. Round vs Round
    if (isRound(bodyA) && isRound(bodyB)) {
      return collideCircleCircle(bodyA, bodyB);
    }

    // 3. Round vs Convex Polygon
    if (isRound(bodyA) && !isRound(bodyB)) {
      const m = collidePolygonCircle(bodyB, bodyA);
      if (!m) return null;
      return {
        bodyA,
        bodyB,
        normal: { x: -m.normal.x, y: -m.normal.y },
        contacts: m.contacts,
      };
    }
    if (!isRound(bodyA) && isRound(bodyB)) {
      return collidePolygonCircle(bodyA, bodyB);
    }

    // 4. Convex Polygon vs Convex Polygon
    return collidePolygonPolygon(bodyA, bodyB);
  }

  /**
   * Exact Analytical Collision: Circular Arc Track A vs Circle/Particle B.
   * Supports BOTH inner concave wall (loop-the-loop, semicircular bowl) AND outer convex dome,
   * plus smooth rounded end-caps at the two arc endpoints!
   */
  function collideArcCircle(arc, circle) {
    const localC = arc.worldToLocal({ x: circle.x, y: circle.y });
    const dx = localC.x - arc.localArcCenter.x;
    const dy = localC.y - arc.localArcCenter.y;
    const dist = Math.hypot(dx, dy);
    const R = arc.radius;
    const hw = arc.wallThickness * 0.5;
    const rSum = circle.radius + hw;

    const theta = Math.atan2(dy, dx);
    if (arc.isAngleInArcLocal(theta) && dist > 1e-6) {
      const radialDiff = dist - R;
      if (Math.abs(radialDiff) >= rSum) return null;

      const uxLocal = dx / dist;
      const uyLocal = dy / dist;

      let normalLocal, contactLocal, depth;
      if (radialDiff < 0) {
        // Circle is INSIDE concave arc: Arc pushes Circle radially INWARD toward arc center!
        normalLocal = { x: -uxLocal, y: -uyLocal };
        depth = rSum + radialDiff; // (R - hw) - (dist - r_circle) -> wait: dist + r_circle - (R - hw) = rSum + (dist - R)!
        contactLocal = {
          x: arc.localArcCenter.x + uxLocal * (R - hw),
          y: arc.localArcCenter.y + uyLocal * (R - hw),
        };
      } else {
        // Circle is OUTSIDE convex dome: Arc pushes Circle radially OUTWARD!
        normalLocal = { x: uxLocal, y: uyLocal };
        depth = rSum - radialDiff;
        contactLocal = {
          x: arc.localArcCenter.x + uxLocal * (R + hw),
          y: arc.localArcCenter.y + uyLocal * (R + hw),
        };
      }

      return {
        bodyA: arc,
        bodyB: circle,
        normal: Vec2.rotate(normalLocal, arc.angle),
        contacts: [{ point: arc.localToWorld(contactLocal), depth }],
      };
    }

    // Check smooth hemispherical end-caps if arc is not a closed 360° ring
    if (arc.arcSweep < Math.PI * 2 - 1e-4) {
      const angles = [arc.arcStart, arc.arcStart + arc.arcSweep];
      let best = null;
      for (const aAng of angles) {
        const capLocal = {
          x: arc.localArcCenter.x + R * Math.cos(aAng),
          y: arc.localArcCenter.y + R * Math.sin(aAng),
        };
        const cdx = localC.x - capLocal.x;
        const cdy = localC.y - capLocal.y;
        const cDist = Math.hypot(cdx, cdy);
        if (cDist < rSum && cDist > 1e-7) {
          const depth = rSum - cDist;
          if (!best || depth > best.depth) {
            const nLoc = { x: cdx / cDist, y: cdy / cDist };
            const ptLoc = {
              x: capLocal.x + nLoc.x * hw,
              y: capLocal.y + nLoc.y * hw,
            };
            best = {
              bodyA: arc,
              bodyB: circle,
              normal: Vec2.rotate(nLoc, arc.angle),
              contacts: [{ point: arc.localToWorld(ptLoc), depth }],
            };
          }
        }
      }
      return best;
    }

    return null;
  }

  /**
   * Arc A vs Convex Polygon B (e.g. a dynamic semicircular bowl resting on a flat horizontal floor!).
   * Samples outer boundary points of Arc against Polygon faces so dynamic bowls sit stably on floors!
   */
  function collideArcPolygon(arc, poly) {
    const hw = arc.wallThickness * 0.5;
    const ROuter = arc.radius + hw;
    const samples = 16;
    const contacts = [];
    let bestNormal = null;

    // Test sampled points along outer arc rim against polygon interior
    for (let i = 0; i <= samples; i++) {
      const ang = arc.arcStart + (arc.arcSweep * i) / samples;
      const rimLocal = {
        x: arc.localArcCenter.x + ROuter * Math.cos(ang),
        y: arc.localArcCenter.y + ROuter * Math.sin(ang),
      };
      const rimWorld = arc.localToWorld(rimLocal);
      const pLoc = poly.worldToLocal(rimWorld);

      let maxSep = -Infinity;
      let faceIdx = 0;
      let inside = true;
      for (let k = 0; k < poly.localVerts.length; k++) {
        const sep =
          (pLoc.x - poly.localVerts[k].x) * poly.localNormals[k].x +
          (pLoc.y - poly.localVerts[k].y) * poly.localNormals[k].y;
        if (sep > 0) {
          inside = false;
          break;
        }
        if (sep > maxSep) {
          maxSep = sep;
          faceIdx = k;
        }
      }

      if (inside) {
        const polyOutNormal = poly.worldNormals[faceIdx];
        // Normal from Arc A toward Poly B is -polyOutNormal
        bestNormal = { x: -polyOutNormal.x, y: -polyOutNormal.y };
        contacts.push({ point: rimWorld, depth: -maxSep });
      }
    }

    if (contacts.length === 0 || !bestNormal) return null;

    // Keep at most the 2 deepest/outermost contacts for clean solver conditioning
    contacts.sort((a, b) => b.depth - a.depth);
    return {
      bodyA: arc,
      bodyB: poly,
      normal: bestNormal,
      contacts: contacts.slice(0, 2),
    };
  }

  function collideCircleCircle(a, b) {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const distSq = dx * dx + dy * dy;
    const rSum = a.radius + b.radius;
    if (distSq >= rSum * rSum) return null;

    const dist = Math.sqrt(distSq);
    const normal = dist > 1e-8 ? { x: dx / dist, y: dy / dist } : { x: 0, y: 1 };
    const depth = rSum - dist;
    const px = a.x + normal.x * (a.radius - depth * 0.5);
    const py = a.y + normal.y * (a.radius - depth * 0.5);

    return {
      bodyA: a,
      bodyB: b,
      normal,
      contacts: [{ point: { x: px, y: py }, depth }],
    };
  }

  function collidePolygonCircle(poly, circle) {
    const localCenter = poly.worldToLocal({ x: circle.x, y: circle.y });
    const verts = poly.localVerts;
    const normals = poly.localNormals;
    const n = verts.length;

    let maxSeparation = -Infinity;
    let faceIdx = 0;

    for (let i = 0; i < n; i++) {
      const sep =
        (localCenter.x - verts[i].x) * normals[i].x +
        (localCenter.y - verts[i].y) * normals[i].y;
      if (sep > circle.radius) return null;
      if (sep > maxSeparation) {
        maxSeparation = sep;
        faceIdx = i;
      }
    }

    const v1 = verts[faceIdx];
    const v2 = verts[(faceIdx + 1) % n];

    if (maxSeparation < 1e-8) {
      const worldNormal = poly.worldNormals[faceIdx];
      const depth = circle.radius - maxSeparation;
      const contactPt = {
        x: circle.x - worldNormal.x * circle.radius,
        y: circle.y - worldNormal.y * circle.radius,
      };
      return {
        bodyA: poly,
        bodyB: circle,
        normal: worldNormal,
        contacts: [{ point: contactPt, depth }],
      };
    }

    const ex = v2.x - v1.x;
    const ey = v2.y - v1.y;
    const eLenSq = ex * ex + ey * ey || 1e-8;
    const u = ((localCenter.x - v1.x) * ex + (localCenter.y - v1.y) * ey) / eLenSq;

    let closestLocal;
    if (u <= 0) closestLocal = v1;
    else if (u >= 1) closestLocal = v2;
    else closestLocal = { x: v1.x + ex * u, y: v1.y + ey * u };

    const dx = localCenter.x - closestLocal.x;
    const dy = localCenter.y - closestLocal.y;
    const distSq = dx * dx + dy * dy;
    if (distSq >= circle.radius * circle.radius) return null;

    const closestWorld = poly.localToWorld(closestLocal);
    const wdx = circle.x - closestWorld.x;
    const wdy = circle.y - closestWorld.y;
    const wDist = Math.hypot(wdx, wdy);
    const worldNormal =
      wDist > 1e-8
        ? { x: wdx / wDist, y: wdy / wDist }
        : poly.worldNormals[faceIdx];

    return {
      bodyA: poly,
      bodyB: circle,
      normal: worldNormal,
      contacts: [{ point: closestWorld, depth: circle.radius - wDist }],
    };
  }

  function findAxisLeastPenetration(polyA, polyB) {
    let bestDistance = -Infinity;
    let bestIndex = 0;

    const vertsA = polyA.worldVerts;
    const normsA = polyA.worldNormals;
    const vertsB = polyB.worldVerts;

    for (let i = 0; i < vertsA.length; i++) {
      const n = normsA[i];
      const v = vertsA[i];

      let minProj = Infinity;
      for (let j = 0; j < vertsB.length; j++) {
        const proj = (vertsB[j].x - v.x) * n.x + (vertsB[j].y - v.y) * n.y;
        if (proj < minProj) minProj = proj;
      }

      if (minProj > bestDistance) {
        bestDistance = minProj;
        bestIndex = i;
      }
    }

    return { separation: bestDistance, faceIndex: bestIndex };
  }

  function clipSegmentToLine(vIn, normal, offset) {
    const out = [];
    const d0 = Vec2.dot(normal, vIn[0]) - offset;
    const d1 = Vec2.dot(normal, vIn[1]) - offset;

    if (d0 <= 0) out.push(vIn[0]);
    if (d1 <= 0) out.push(vIn[1]);

    if (d0 * d1 < 0) {
      const alpha = d0 / (d0 - d1);
      out.push({
        x: vIn[0].x + (vIn[1].x - vIn[0].x) * alpha,
        y: vIn[0].y + (vIn[1].y - vIn[0].y) * alpha,
      });
    }
    return out;
  }

  function collidePolygonPolygon(polyA, polyB) {
    const queryA = findAxisLeastPenetration(polyA, polyB);
    if (queryA.separation >= 0) return null;

    const queryB = findAxisLeastPenetration(polyB, polyA);
    if (queryB.separation >= 0) return null;

    let refPoly, incPoly, refIdx, flip;
    if (queryA.separation >= queryB.separation * 0.98 - 1e-4) {
      refPoly = polyA;
      incPoly = polyB;
      refIdx = queryA.faceIndex;
      flip = false;
    } else {
      refPoly = polyB;
      incPoly = polyA;
      refIdx = queryB.faceIndex;
      flip = true;
    }

    const refVerts = refPoly.worldVerts;
    const v1 = refVerts[refIdx];
    const v2 = refVerts[(refIdx + 1) % refVerts.length];
    const refNormal = refPoly.worldNormals[refIdx];
    const sideTangent = Vec2.normalize(Vec2.sub(v2, v1));

    let minDot = Infinity;
    let incIdx = 0;
    for (let i = 0; i < incPoly.worldNormals.length; i++) {
      const d = Vec2.dot(refNormal, incPoly.worldNormals[i]);
      if (d < minDot) {
        minDot = d;
        incIdx = i;
      }
    }

    let incidentEdge = [
      incPoly.worldVerts[incIdx],
      incPoly.worldVerts[(incIdx + 1) % incPoly.worldVerts.length],
    ];

    const negSide = { x: -sideTangent.x, y: -sideTangent.y };
    const offset1 = Vec2.dot(negSide, v1);
    incidentEdge = clipSegmentToLine(incidentEdge, negSide, offset1);
    if (incidentEdge.length < 2) return null;

    const offset2 = Vec2.dot(sideTangent, v2);
    incidentEdge = clipSegmentToLine(incidentEdge, sideTangent, offset2);
    if (incidentEdge.length < 2) return null;

    const frontOffset = Vec2.dot(refNormal, v1);
    const contacts = [];
    for (let i = 0; i < incidentEdge.length; i++) {
      const sep = Vec2.dot(refNormal, incidentEdge[i]) - frontOffset;
      if (sep <= 0) {
        contacts.push({
          point: incidentEdge[i],
          depth: -sep,
        });
      }
    }

    if (contacts.length === 0) return null;

    const normal = flip ? { x: -refNormal.x, y: -refNormal.y } : refNormal;
    return {
      bodyA: polyA,
      bodyB: polyB,
      normal,
      contacts,
    };
  }

  class ContactConstraint {
    constructor(manifold, h) {
      this.bodyA = manifold.bodyA;
      this.bodyB = manifold.bodyB;
      this.normal = manifold.normal;
      this.tangent = { x: -manifold.normal.y, y: manifold.normal.x };
      this.h = h;

      this.muStatic = Math.sqrt(this.bodyA.muStatic * this.bodyB.muStatic);
      this.muDynamic = Math.sqrt(this.bodyA.muDynamic * this.bodyB.muDynamic);
      this.restitution = Math.min(this.bodyA.restitution, this.bodyB.restitution);
      this.dissipatedHeat = 0;

      const a = this.bodyA;
      const b = this.bodyB;

      // Conveyor surface tangential velocity helper
      const beltSurfaceVel = (body, pt) => {
        if (body.shape !== "conveyor" || body.beltSpeed === 0) return { x: 0, y: 0 };
        const lp = body.worldToLocal(pt);
        const sign = lp.y >= 0 ? 1 : -1; // top belt run moves +local X, bottom return moves -local X
        const ux = Math.cos(body.angle);
        const uy = Math.sin(body.angle);
        return { x: ux * body.beltSpeed * sign, y: uy * body.beltSpeed * sign };
      };

      this.points = manifold.contacts.map((c) => {
        const rA = { x: c.point.x - a.x, y: c.point.y - a.y };
        const rB = { x: c.point.x - b.x, y: c.point.y - b.y };

        const rnA = Vec2.cross(rA, this.normal);
        const rnB = Vec2.cross(rB, this.normal);
        const kNormal =
          a.invMass + b.invMass + a.invInertia * rnA * rnA + b.invInertia * rnB * rnB;

        const rtA = Vec2.cross(rA, this.tangent);
        const rtB = Vec2.cross(rB, this.tangent);
        const kTangent =
          a.invMass + b.invMass + a.invInertia * rtA * rtA + b.invInertia * rtB * rtB;

        const surfA = beltSurfaceVel(a, c.point);
        const surfB = beltSurfaceVel(b, c.point);

        const vxA = a.vx - a.omega * rA.y + surfA.x;
        const vyA = a.vy + a.omega * rA.x + surfA.y;
        const vxB = b.vx - b.omega * rB.y + surfB.x;
        const vyB = b.vy + b.omega * rB.x + surfB.y;
        const rvx = vxB - vxA;
        const rvy = vyB - vyA;

        const vn = rvx * this.normal.x + rvy * this.normal.y;
        const vt0 = rvx * this.tangent.x + rvy * this.tangent.y;

        // At 3600 Hz (h = 1/3600s), smooth sliding along curved surfaces has |vn| = g_n*h < 0.004 m/s.
        // Using -0.025 m/s prevents artificial micro-bouncing on smooth curved tracks (dome/loop/bowl)
        // while preserving 100% lossless elastic restitution for all genuine impacts!
        const restThresh = this.restitution >= 0.99 ? -0.025 : -0.12;
        const velocityBias = vn < restThresh ? -this.restitution * vn : 0;

        return {
          point: c.point,
          depth: c.depth,
          rA,
          rB,
          surfDiffX: surfB.x - surfA.x,
          surfDiffY: surfB.y - surfA.y,
          massNormal: kNormal > 1e-12 ? 1 / kNormal : 0,
          massTangent: kTangent > 1e-12 ? 1 / kTangent : 0,
          velocityBias,
          vn0: vn,
          vt0,
          jn: 0,
          jt: 0,
          wasStatic: false,
        };
      });
    }

    solveVelocity() {
      const a = this.bodyA;
      const b = this.bodyB;
      const nx = this.normal.x;
      const ny = this.normal.y;
      const tx = this.tangent.x;
      const ty = this.tangent.y;

      for (let i = 0; i < this.points.length; i++) {
        const cp = this.points[i];

        // 1. Normal Non-Penetration + Restitution Impulse FIRST (so cp.jn is immediately available for Coulomb friction cone!)
        const rvxN = b.vx - b.omega * cp.rB.y - (a.vx - a.omega * cp.rA.y);
        const rvyN = b.vy + b.omega * cp.rB.x - (a.vy + a.omega * cp.rA.x);
        const vn = rvxN * nx + rvyN * ny;

        const dJn = (-vn + cp.velocityBias) * cp.massNormal;
        const newJn = Math.max(0, cp.jn + dJn);
        const applyJn = newJn - cp.jn;
        cp.jn = newJn;

        const pxN = applyJn * nx;
        const pyN = applyJn * ny;

        a.vx -= a.invMass * pxN;
        a.vy -= a.invMass * pyN;
        a.omega -= a.invInertia * (cp.rA.x * pyN - cp.rA.y * pxN);

        b.vx += b.invMass * pxN;
        b.vy += b.invMass * pyN;
        b.omega += b.invInertia * (cp.rB.x * pyN - cp.rB.y * pxN);

        // 2. Tangential Static/Kinetic Friction Impulse (includes Conveyor Belt surface velocity!)
        if (this.muStatic > 0 || this.muDynamic > 0) {
          const rvx =
            b.vx - b.omega * cp.rB.y - (a.vx - a.omega * cp.rA.y) + cp.surfDiffX;
          const rvy =
            b.vy + b.omega * cp.rB.x - (a.vy + a.omega * cp.rA.x) + cp.surfDiffY;
          const vt = rvx * tx + rvy * ty;
          const dJt = -vt * cp.massTangent;

          const candidateJt = cp.jt + dJt;
          const maxStatic = this.muStatic * cp.jn;
          const maxDynamic = this.muDynamic * cp.jn;

          let newJt;
          if (Math.abs(candidateJt) <= maxStatic && Math.abs(cp.vt0) < 0.06) {
            newJt = candidateJt;
            cp.wasStatic = true;
          } else {
            newJt = Vec2.clamp(candidateJt, -maxDynamic, maxDynamic);
            cp.wasStatic = false;
          }

          const applyJt = newJt - cp.jt;
          cp.jt = newJt;

          const pxT = applyJt * tx;
          const pyT = applyJt * ty;

          a.vx -= a.invMass * pxT;
          a.vy -= a.invMass * pyT;
          a.omega -= a.invInertia * (cp.rA.x * pyT - cp.rA.y * pxT);

          b.vx += b.invMass * pxT;
          b.vy += b.invMass * pyT;
          b.omega += b.invInertia * (cp.rB.x * pyT - cp.rB.y * pxT);
        }
      }
    }

    /**
     * Compute exact physical frictional + inelastic impact heat generated during substep h,
     * and record relative slip distance (chalk mark length!) on conveyor belts.
     */
    computeStepHeat(h) {
      const a = this.bodyA;
      const b = this.bodyB;
      const nx = this.normal.x;
      const ny = this.normal.y;
      const tx = this.tangent.x;
      const ty = this.tangent.y;
      let heat = 0;

      for (let i = 0; i < this.points.length; i++) {
        const cp = this.points[i];
        const rvx =
          b.vx - b.omega * cp.rB.y - (a.vx - a.omega * cp.rA.y) + cp.surfDiffX;
        const rvy =
          b.vy + b.omega * cp.rB.x - (a.vy + a.omega * cp.rA.x) + cp.surfDiffY;
        const vtPost = rvx * tx + rvy * ty;
        const vnPost = rvx * nx + rvy * ny;

        const vtAvg = 0.5 * (cp.vt0 + vtPost);
        // Kinetic sliding frictional heat = |F_f| * |ds_slip| = |jt| * |vt_avg| (Pure static rolling has Q ≡ 0!)
        if (!cp.wasStatic && Math.abs(cp.jt) > 1e-9 && Math.abs(vtAvg) > 1e-5) {
          heat += Math.abs(cp.jt * vtAvg);
        }

        // Track belt chalk/scratch mark length Δs on conveyor!
        if (!cp.wasStatic && a.shape === "conveyor" && b.type === "dynamic" && cp.jn > 1e-6) {
          b.relativeSlipDist += (Math.abs(vtAvg) * h) / this.points.length;
        } else if (!cp.wasStatic && b.shape === "conveyor" && a.type === "dynamic" && cp.jn > 1e-6) {
          a.relativeSlipDist += (Math.abs(vtAvg) * h) / this.points.length;
        }

        // Inelastic normal impact loss when restitution < 1: 1/2 * m_eff * (vn0² - vnPost²) -> exact via impulse work!
        if (this.restitution < 0.999 && cp.vn0 < -0.12 && cp.jn > 0) {
          const loss = 0.5 * cp.jn * (Math.abs(cp.vn0) - Math.abs(vnPost));
          if (loss > 0) heat += loss;
        }
      }
      return heat;
    }

    solvePosition() {
      const a = this.bodyA;
      const b = this.bodyB;
      const slop = 0.0002;
      const beta = 0.35;
      const nx = this.normal.x;
      const ny = this.normal.y;

      for (let i = 0; i < this.points.length; i++) {
        const cp = this.points[i];
        const rvx = b.vx - b.omega * cp.rB.y - (a.vx - a.omega * cp.rA.y);
        const rvy = b.vy + b.omega * cp.rB.x - (a.vy + a.omega * cp.rA.x);
        const vnPost = rvx * nx + rvy * ny;
        if (vnPost > 0.025) continue;

        const corr = Math.max(0, cp.depth - slop) * beta;
        if (corr <= 0) continue;

        const impulse = Math.min(corr, 0.08) * cp.massNormal;
        const px = impulse * nx;
        const py = impulse * ny;

        a.x -= a.invMass * px;
        a.y -= a.invMass * py;
        a.angle -= a.invInertia * (cp.rA.x * py - cp.rA.y * px);

        b.x += b.invMass * px;
        b.y += b.invMass * py;
        b.angle += b.invInertia * (cp.rB.x * py - cp.rB.y * px);
      }
    }
  }

  Physika.detectCollision = detectCollision;
  Physika.ContactConstraint = ContactConstraint;
})();
