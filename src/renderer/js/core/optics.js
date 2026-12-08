(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2 } = Physika;

  let nextRaySourceId = 1;

  const WHITE_SPECTRUM_NM = [680, 625, 585, 535, 492, 452, 410];

  function wavelengthToHex(nm) {
    if (nm >= 645) return "#ff4d5a";
    if (nm >= 600) return "#ff8c3a";
    if (nm >= 565) return "#ffd43b";
    if (nm >= 510) return "#38e578";
    if (nm >= 475) return "#2ad4f5";
    if (nm >= 435) return "#5c7cfa";
    return "#b166ff";
  }

  /**
   * Cauchy Dispersion Model n(λ):
   * Reference yellow D-line λ0 = 589 nm gives n = n0; shorter violet wavelengths have higher n.
   */
  function refractiveIndexAtWavelength(body, wavelengthNm) {
    const n0 = Math.max(1.0, body.refractiveIndex ?? 1.52);
    const disp = body.dispersion ?? 0.0;
    if (Math.abs(disp) < 1e-6) return n0;
    const lam = Math.max(380, Math.min(750, wavelengthNm || 589));
    // Normalized 1/λ² Cauchy term: 0 at 589nm, ~+1.05 at 410nm, ~-0.35 at 680nm
    const invLam2 = 1e6 / (lam * lam);
    const invD2 = 1e6 / (589 * 589);
    const cauchyNorm = (invLam2 - invD2) / 3.0;
    return Math.max(1.001, n0 + disp * cauchyNorm * 2.2);
  }

  /**
   * Optical Laser / Collimated Bundle / Point Fan / Polychromatic White-Light Source
   */
  class RaySource {
    constructor(opts = {}) {
      this.id = opts.id || nextRaySourceId++;
      if (this.id >= nextRaySourceId) nextRaySourceId = this.id + 1;

      this.name = opts.name || `光学光源_${this.id}`;
      this.x = opts.x ?? -5.5;
      this.y = opts.y ?? 2.5;
      this.angle = opts.angle ?? 0.0; // radians
      this.mode = opts.mode || "parallel"; // 'single' | 'parallel' | 'fan' | 'white'
      this.rayCount = Math.max(1, Math.min(25, Math.round(opts.rayCount ?? 7)));
      this.spread = opts.spread ?? 1.6; // aperture width (m) for 'parallel', full cone angle (rad) for 'fan'
      this.wavelengthNm = opts.wavelengthNm ?? 532; // 532nm green laser default
      this.maxBounces = opts.maxBounces ?? 16;
      this.enabled = opts.enabled !== false;
    }

    containsPoint(wx, wy, pad = 0.25) {
      return Math.hypot(wx - this.x, wy - this.y) <= 0.28 + pad;
    }

    emitInitialRays() {
      if (!this.enabled) return [];
      const rays = [];
      const cosA = Math.cos(this.angle);
      const sinA = Math.sin(this.angle);
      const perpX = -sinA;
      const perpY = cosA;

      if (this.mode === "single") {
        rays.push({
          ox: this.x,
          oy: this.y,
          dx: cosA,
          dy: sinA,
          wavelengthNm: this.wavelengthNm,
          color: wavelengthToHex(this.wavelengthNm),
          intensity: 1.0,
          depth: 0,
        });
      } else if (this.mode === "white") {
        // Coaxial or slightly ribboned polychromatic white beam that splits into 7 rainbow rays inside dispersive media!
        for (let i = 0; i < WHITE_SPECTRUM_NM.length; i++) {
          const nm = WHITE_SPECTRUM_NM[i];
          rays.push({
            ox: this.x,
            oy: this.y,
            dx: cosA,
            dy: sinA,
            wavelengthNm: nm,
            color: wavelengthToHex(nm),
            isWhiteParent: true,
            intensity: 0.95,
            depth: 0,
          });
        }
      } else if (this.mode === "parallel") {
        const count = Math.max(1, this.rayCount);
        const halfW = Math.max(0.05, this.spread * 0.5);
        for (let i = 0; i < count; i++) {
          const u = count === 1 ? 0 : (i / (count - 1)) * 2 - 1;
          const off = u * halfW;
          rays.push({
            ox: this.x + perpX * off,
            oy: this.y + perpY * off,
            dx: cosA,
            dy: sinA,
            wavelengthNm: this.wavelengthNm,
            color: wavelengthToHex(this.wavelengthNm),
            intensity: 0.92,
            depth: 0,
          });
        }
      } else if (this.mode === "fan") {
        const count = Math.max(2, this.rayCount);
        const halfCone = Math.max(0.05, Math.min(Math.PI * 0.95, this.spread * 0.5));
        for (let i = 0; i < count; i++) {
          const u = (i / (count - 1)) * 2 - 1;
          const ang = this.angle + u * halfCone;
          rays.push({
            ox: this.x,
            oy: this.y,
            dx: Math.cos(ang),
            dy: Math.sin(ang),
            wavelengthNm: this.wavelengthNm,
            color: wavelengthToHex(this.wavelengthNm),
            intensity: 0.9,
            depth: 0,
          });
        }
      }
      return rays;
    }

    serialize() {
      return {
        id: this.id,
        name: this.name,
        x: this.x,
        y: this.y,
        angle: this.angle,
        mode: this.mode,
        rayCount: this.rayCount,
        spread: this.spread,
        wavelengthNm: this.wavelengthNm,
        maxBounces: this.maxBounces,
        enabled: this.enabled,
      };
    }
  }

  /**
   * Exact Spherical Lens Geometry Parameterization (local frame: optical axis = X, aperture = height)
   */
  function getLensSpec(body) {
    const halfH = Math.max(0.2, body.height * 0.5);
    const R = Math.max(halfH * 1.06, body.lensRadius || 2.8);
    const sag = R - Math.sqrt(Math.max(0, R * R - halfH * halfH));
    if (body.lensType === "biconvex") {
      const tc = Math.max(2 * sag + 0.08, body.width);
      return {
        kind: "biconvex",
        halfH,
        R,
        sag,
        tc,
        cxL: R - tc * 0.5,
        cxR: -R + tc * 0.5,
        halfEdge: tc * 0.5 - sag,
      };
    }
    if (body.lensType === "planoconvex") {
      const tc = Math.max(sag + 0.1, body.width);
      const xFlat = -tc * 0.5;
      const cxR = xFlat + tc - R;
      return {
        kind: "planoconvex",
        halfH,
        R,
        sag,
        tc,
        xFlat,
        cxR,
        xRimR: cxR + Math.sqrt(Math.max(0, R * R - halfH * halfH)),
      };
    }
    // biconcave
    const tw = Math.max(0.12, Math.min(body.width * 0.45, 0.36));
    const halfEdge = tw * 0.5 + sag;
    return {
      kind: "biconcave",
      halfH,
      R,
      sag,
      tw,
      cxL: -R - tw * 0.5,
      cxR: R + tw * 0.5,
      halfEdge,
    };
  }

  function intersectRayLensLocal(ox, oy, dx, dy, spec) {
    const EPS = 1e-5;
    let bestT = Infinity;
    let bestNx = 0;
    let bestNy = 0;

    const tryCandidate = (t, nx, ny) => {
      if (t > EPS && t < bestT) {
        bestT = t;
        bestNx = nx;
        bestNy = ny;
      }
    };

    const solveCircle = (cx, rSign, checkInside) => {
      const fx = ox - cx;
      const fy = oy;
      const b = fx * dx + fy * dy;
      const c = fx * fx + fy * fy - spec.R * spec.R;
      const disc = b * b - c;
      if (disc < 0) return;
      const s = Math.sqrt(disc);
      for (const t of [-b - s, -b + s]) {
        if (t <= EPS) continue;
        const px = ox + dx * t;
        const py = oy + dy * t;
        if (Math.abs(py) <= spec.halfH + 1e-5 && checkInside(px, py)) {
          const invR = (1 / spec.R) * rSign;
          tryCandidate(t, (px - cx) * invR, py * invR);
        }
      }
    };

    if (spec.kind === "biconvex") {
      // Left convex spherical cap (center cxL, valid where dist to cxR <= R)
      solveCircle(
        spec.cxL,
        1,
        (px, py) => (px - spec.cxR) * (px - spec.cxR) + py * py <= spec.R * spec.R + 1e-4
      );
      // Right convex spherical cap
      solveCircle(
        spec.cxR,
        1,
        (px, py) => (px - spec.cxL) * (px - spec.cxL) + py * py <= spec.R * spec.R + 1e-4
      );
      // Top & bottom rim flats
      if (Math.abs(dy) > 1e-8 && spec.halfEdge > 1e-4) {
        for (const sy of [-1, 1]) {
          const t = (sy * spec.halfH - oy) / dy;
          const px = ox + dx * t;
          if (Math.abs(px) <= spec.halfEdge + 1e-5) {
            tryCandidate(t, 0, sy);
          }
        }
      }
    } else if (spec.kind === "planoconvex") {
      // Left flat face x = xFlat
      if (Math.abs(dx) > 1e-8) {
        const t = (spec.xFlat - ox) / dx;
        const py = oy + dy * t;
        if (Math.abs(py) <= spec.halfH + 1e-5) {
          tryCandidate(t, -1, 0);
        }
      }
      // Right spherical face
      solveCircle(spec.cxR, 1, (px) => px >= spec.xFlat - 1e-4);
      // Top & bottom rim flats
      if (Math.abs(dy) > 1e-8) {
        for (const sy of [-1, 1]) {
          const t = (sy * spec.halfH - oy) / dy;
          const px = ox + dx * t;
          if (px >= spec.xFlat - 1e-5 && px <= spec.xRimR + 1e-5) {
            tryCandidate(t, 0, sy);
          }
        }
      }
    } else {
      // Biconcave: Left & Right concave spherical cavities (outward normal points from glass into air cavity => rSign = -1)
      solveCircle(spec.cxL, -1, (px) => px <= 0);
      solveCircle(spec.cxR, -1, (px) => px >= 0);
      // Top & bottom rim flats |x| <= halfEdge
      if (Math.abs(dy) > 1e-8) {
        for (const sy of [-1, 1]) {
          const t = (sy * spec.halfH - oy) / dy;
          const px = ox + dx * t;
          if (Math.abs(px) <= spec.halfEdge + 1e-5) {
            tryCandidate(t, 0, sy);
          }
        }
      }
    }

    if (bestT === Infinity) return null;
    return { t: bestT, nx: bestNx, ny: bestNy };
  }

  function normalizeAnglePositive(a) {
    const TWO_PI = Math.PI * 2;
    let r = a % TWO_PI;
    if (r < 0) r += TWO_PI;
    return r;
  }

  function intersectRayBody(ox, oy, dx, dy, body) {
    const EPS = 1e-5;

    // 1. Analytical Spherical Lens
    if (
      body.opticalMode === "glass" &&
      body.lensType &&
      body.lensType !== "none"
    ) {
      const c = Math.cos(-body.angle);
      const s = Math.sin(-body.angle);
      const rx = ox - body.x;
      const ry = oy - body.y;
      const lox = rx * c - ry * s;
      const loy = rx * s + ry * c;
      const ldx = dx * c - dy * s;
      const ldy = dx * s + dy * c;
      const spec = getLensSpec(body);
      const hit = intersectRayLensLocal(lox, loy, ldx, ldy, spec);
      if (!hit) return null;
      const wc = Math.cos(body.angle);
      const ws = Math.sin(body.angle);
      return {
        t: hit.t,
        nx: hit.nx * wc - hit.ny * ws,
        ny: hit.nx * ws + hit.ny * wc,
        body,
      };
    }

    // 2. Analytical Circle / Cylindrical Rod Lens
    if (body.shape === "circle" || body.shape === "particle") {
      const fx = ox - body.x;
      const fy = oy - body.y;
      const R = body.radius;
      const b = fx * dx + fy * dy;
      const c = fx * fx + fy * fy - R * R;
      if (c > 0 && b > 0) return null;
      const disc = b * b - c;
      if (disc < 0) return null;
      const s = Math.sqrt(disc);
      let t = -b - s;
      if (t <= EPS) t = -b + s;
      if (t <= EPS) return null;
      const px = ox + dx * t;
      const py = oy + dy * t;
      return {
        t,
        nx: (px - body.x) / R,
        ny: (py - body.y) / R,
        body,
      };
    }

    // 3. Analytical Spherical / Circular Arc Mirror
    if (body.shape === "arc") {
      const wc = body.getWorldArcCenter();
      const R = body.radius;
      const fx = ox - wc.x;
      const fy = oy - wc.y;
      const b = fx * dx + fy * dy;
      const c = fx * fx + fy * fy - R * R;
      const disc = b * b - c;
      if (disc < 0) return null;
      const s = Math.sqrt(disc);
      const startA = normalizeAnglePositive(body.arcStart + body.angle);
      for (const t of [-b - s, -b + s]) {
        if (t <= EPS) continue;
        const px = ox + dx * t;
        const py = oy + dy * t;
        const ang = normalizeAnglePositive(Math.atan2(py - wc.y, px - wc.x));
        const rel = normalizeAnglePositive(ang - startA);
        if (rel <= body.arcSweep + 1e-4) {
          return {
            t,
            nx: (px - wc.x) / R,
            ny: (py - wc.y) / R,
            body,
          };
        }
      }
      return null;
    }

    // 4. Exact Convex Polygon (Prism, Glass Slab, Flat Mirror, Optical Baffle)
    const verts = body.worldVerts;
    const norms = body.worldNormals;
    if (!verts || verts.length < 3) return null;

    // Quick AABB/Bounding sphere reject
    const fbx = ox - body.x;
    const fby = oy - body.y;
    const proj = -(fbx * dx + fby * dy);
    const perp2 = fbx * fbx + fby * fby - proj * proj;
    const br = body.boundRadius + 0.05;
    if (perp2 > br * br) return null;

    let bestT = Infinity;
    let bestNx = 0;
    let bestNy = 0;
    const m = verts.length;

    for (let i = 0; i < m; i++) {
      const a = verts[i];
      const b = verts[(i + 1) % m];
      const ex = b.x - a.x;
      const ey = b.y - a.y;
      const denom = dx * ey - dy * ex;
      if (Math.abs(denom) < 1e-10) continue;
      const aox = a.x - ox;
      const aoy = a.y - oy;
      const t = (aox * ey - aoy * ex) / denom;
      if (t <= EPS || t >= bestT) continue;
      const u = (aox * dy - aoy * dx) / denom;
      if (u >= -1e-6 && u <= 1 + 1e-6) {
        bestT = t;
        bestNx = norms[i].x;
        bestNy = norms[i].y;
      }
    }

    if (bestT === Infinity) return null;
    return { t: bestT, nx: bestNx, ny: bestNy, body };
  }

  /**
   * Trace all active RaySources across optical bodies in the PhysicsWorld.
   */
  function traceWorldRays(world, maxRange = 28.0) {
    if (!world.raySources || world.raySources.length === 0) return [];

    const opticalBodies = [];
    for (let i = 0; i < world.bodies.length; i++) {
      const b = world.bodies[i];
      if (b.opticalMode && b.opticalMode !== "none") {
        opticalBodies.push(b);
      }
    }

    const segments = [];
    const queue = [];

    for (let s = 0; s < world.raySources.length; s++) {
      const src = world.raySources[s];
      const initRays = src.emitInitialRays();
      for (let k = 0; k < initRays.length; k++) {
        initRays[k].maxBounces = src.maxBounces;
        queue.push(initRays[k]);
      }
    }

    let guard = 0;
    while (queue.length > 0 && guard++ < 900) {
      const ray = queue.pop();
      if (ray.intensity < 0.03 || ray.depth > ray.maxBounces) continue;

      let closest = null;
      for (let i = 0; i < opticalBodies.length; i++) {
        const hit = intersectRayBody(
          ray.ox,
          ray.oy,
          ray.dx,
          ray.dy,
          opticalBodies[i]
        );
        if (hit && (!closest || hit.t < closest.t)) {
          closest = hit;
        }
      }

      if (!closest || closest.t > maxRange) {
        segments.push({
          x1: ray.ox,
          y1: ray.oy,
          x2: ray.ox + ray.dx * maxRange,
          y2: ray.oy + ray.dy * maxRange,
          color: ray.isWhiteParent && ray.depth === 0 ? "#fff8eb" : ray.color,
          intensity: ray.isWhiteParent && ray.depth === 0 ? 0.28 : ray.intensity,
          isWhiteCore: !!(ray.isWhiteParent && ray.depth === 0),
        });
        continue;
      }

      const hx = ray.ox + ray.dx * closest.t;
      const hy = ray.oy + ray.dy * closest.t;

      segments.push({
        x1: ray.ox,
        y1: ray.oy,
        x2: hx,
        y2: hy,
        color: ray.isWhiteParent && ray.depth === 0 ? "#fff8eb" : ray.color,
        intensity: ray.isWhiteParent && ray.depth === 0 ? 0.28 : ray.intensity,
        isWhiteCore: !!(ray.isWhiteParent && ray.depth === 0),
        hitNormal: { x: closest.nx, y: closest.ny },
      });

      const hitBody = closest.body;
      if (hitBody.opticalMode === "absorber") {
        continue;
      }

      const dotOut = ray.dx * closest.nx + ray.dy * closest.ny;
      const entering = dotOut < 0;
      const nx = entering ? closest.nx : -closest.nx;
      const ny = entering ? closest.ny : -closest.ny;
      const cosI = Math.min(1.0, Math.max(0.0, -(ray.dx * nx + ray.dy * ny)));

      // Reflected direction
      const rdx = ray.dx + 2 * cosI * nx;
      const rdy = ray.dy + 2 * cosI * ny;
      const rLen = Math.hypot(rdx, rdy) || 1;

      if (hitBody.opticalMode === "mirror") {
        queue.push({
          ox: hx + nx * 1e-4,
          oy: hy + ny * 1e-4,
          dx: rdx / rLen,
          dy: rdy / rLen,
          wavelengthNm: ray.wavelengthNm,
          color: ray.color,
          isWhiteParent: ray.isWhiteParent,
          intensity: ray.intensity * 0.97,
          depth: ray.depth + 1,
          maxBounces: ray.maxBounces,
        });
        continue;
      }

      // Dielectric Refraction (Snell's Law + Fresnel + Total Internal Reflection)
      const nGlass = refractiveIndexAtWavelength(hitBody, ray.wavelengthNm);
      const n1 = entering ? 1.0 : nGlass;
      const n2 = entering ? nGlass : 1.0;
      const eta = n1 / n2;
      const k = 1.0 - eta * eta * (1.0 - cosI * cosI);

      if (k < 0) {
        // Total Internal Reflection (全反射)!
        queue.push({
          ox: hx + nx * 1e-4,
          oy: hy + ny * 1e-4,
          dx: rdx / rLen,
          dy: rdy / rLen,
          wavelengthNm: ray.wavelengthNm,
          color: ray.color,
          isWhiteParent: false,
          intensity: ray.intensity * 0.98,
          depth: ray.depth + 1,
          maxBounces: ray.maxBounces,
        });
      } else {
        const cosT = Math.sqrt(k);
        // Unpolarized Fresnel Reflectance R = 0.5 * (Rs + Rp)
        const rs = (n1 * cosI - n2 * cosT) / (n1 * cosI + n2 * cosT + 1e-12);
        const rp = (n1 * cosT - n2 * cosI) / (n1 * cosT + n2 * cosI + 1e-12);
        const refl = Math.min(1.0, 0.5 * (rs * rs + rp * rp));

        let tdx = eta * ray.dx + (eta * cosI - cosT) * nx;
        let tdy = eta * ray.dy + (eta * cosI - cosT) * ny;
        const tLen = Math.hypot(tdx, tdy) || 1;
        tdx /= tLen;
        tdy /= tLen;

        // Transmitted refracted ray
        queue.push({
          ox: hx - nx * 1e-4,
          oy: hy - ny * 1e-4,
          dx: tdx,
          dy: tdy,
          wavelengthNm: ray.wavelengthNm,
          color: ray.color,
          isWhiteParent: false,
          intensity: ray.intensity * (1.0 - refl),
          depth: ray.depth + 1,
          maxBounces: ray.maxBounces,
        });

        // Partial Fresnel reflected ray (skip redundant 7x white surface glare on first hit except 1 ray)
        const allowPartialRefl =
          !ray.isWhiteParent || ray.depth > 0 || ray.wavelengthNm === 585;
        if (allowPartialRefl && ray.intensity * refl > 0.04 && ray.depth < 6) {
          queue.push({
            ox: hx + nx * 1e-4,
            oy: hy + ny * 1e-4,
            dx: rdx / rLen,
            dy: rdy / rLen,
            wavelengthNm: ray.wavelengthNm,
            color: ray.isWhiteParent && ray.depth === 0 ? "#e2e8f0" : ray.color,
            isWhiteParent: false,
            intensity: Math.max(0.08, ray.intensity * refl * 1.4),
            depth: ray.depth + 1,
            maxBounces: ray.maxBounces,
          });
        }
      }
    }

    return segments;
  }

  Physika.RaySource = RaySource;
  Physika.OpticsEngine = {
    WHITE_SPECTRUM_NM,
    wavelengthToHex,
    refractiveIndexAtWavelength,
    getLensSpec,
    traceWorldRays,
  };
})();
