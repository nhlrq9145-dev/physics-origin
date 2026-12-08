(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});

  const Vec2 = {
    create(x = 0, y = 0) {
      return { x, y };
    },
    clone(v) {
      return { x: v.x, y: v.y };
    },
    add(a, b) {
      return { x: a.x + b.x, y: a.y + b.y };
    },
    sub(a, b) {
      return { x: a.x - b.x, y: a.y - b.y };
    },
    scale(v, s) {
      return { x: v.x * s, y: v.y * s };
    },
    dot(a, b) {
      return a.x * b.x + a.y * b.y;
    },
    cross(a, b) {
      return a.x * b.y - a.y * b.x;
    },
    // scalar omega cross vector r: (-w * r.y, w * r.x)
    crossSV(s, v) {
      return { x: -s * v.y, y: s * v.x };
    },
    lenSq(v) {
      return v.x * v.x + v.y * v.y;
    },
    len(v) {
      return Math.hypot(v.x, v.y);
    },
    dist(a, b) {
      return Math.hypot(b.x - a.x, b.y - a.y);
    },
    normalize(v) {
      const l = Math.hypot(v.x, v.y);
      return l > 1e-12 ? { x: v.x / l, y: v.y / l } : { x: 1, y: 0 };
    },
    rotate(v, angle) {
      const c = Math.cos(angle);
      const s = Math.sin(angle);
      return { x: v.x * c - v.y * s, y: v.x * s + v.y * c };
    },
    clamp(val, min, max) {
      return val < min ? min : val > max ? max : val;
    },
  };

  /**
   * Compute exact shoelace area, centroid, recentered CCW vertices,
   * and unit-mass moment of inertia I/m about the centroid.
   */
  function computePolygonMassProps(rawVerts) {
    let verts = rawVerts.map((v) => ({ x: v.x, y: v.y }));
    const n = verts.length;

    let twiceArea = 0;
    for (let i = 0; i < n; i++) {
      const p1 = verts[i];
      const p2 = verts[(i + 1) % n];
      twiceArea += p1.x * p2.y - p1.y * p2.x;
    }

    if (twiceArea < 0) {
      verts.reverse();
      twiceArea = -twiceArea;
    }

    const area = Math.max(1e-8, 0.5 * twiceArea);
    let cx = 0;
    let cy = 0;
    for (let i = 0; i < n; i++) {
      const p1 = verts[i];
      const p2 = verts[(i + 1) % n];
      const cr = p1.x * p2.y - p1.y * p2.x;
      cx += (p1.x + p2.x) * cr;
      cy += (p1.y + p2.y) * cr;
    }
    cx /= 6 * area;
    cy /= 6 * area;

    const centered = verts.map((v) => ({ x: v.x - cx, y: v.y - cy }));

    // Unit-mass rotational inertia about centroid (0, 0)
    let numer = 0;
    let denom = 0;
    for (let i = 0; i < n; i++) {
      const q1 = centered[i];
      const q2 = centered[(i + 1) % n];
      const cr = Math.abs(q1.x * q2.y - q1.y * q2.x);
      const term =
        q1.x * q1.x +
        q1.y * q1.y +
        q1.x * q2.x +
        q1.y * q2.y +
        q2.x * q2.x +
        q2.y * q2.y;
      numer += cr * term;
      denom += cr;
    }

    const unitInertia = denom > 1e-12 ? numer / (6 * denom) : 0.01;

    // Outward edge normals in local CCW order (edge i -> i+1 has outward normal (dy, -dx)/len)
    const normals = [];
    for (let i = 0; i < n; i++) {
      const q1 = centered[i];
      const q2 = centered[(i + 1) % n];
      const ex = q2.x - q1.x;
      const ey = q2.y - q1.y;
      normals.push(Vec2.normalize({ x: ey, y: -ex }));
    }

    let boundRadius = 0;
    for (const q of centered) {
      boundRadius = Math.max(boundRadius, Math.hypot(q.x, q.y));
    }

    return {
      area,
      centroidOffset: { x: cx, y: cy },
      localVerts: centered,
      localNormals: normals,
      unitInertia,
      boundRadius,
    };
  }

  Physika.Vec2 = Vec2;
  Physika.computePolygonMassProps = computePolygonMassProps;
})();
