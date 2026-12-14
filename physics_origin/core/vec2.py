"""2D vector helpers and exact polygon mass-property geometry."""

from __future__ import annotations

import math
from typing import Iterable, Sequence

Pt = tuple[float, float]


def clamp(val: float, lo: float, hi: float) -> float:
    return lo if val < lo else (hi if val > hi else val)


def normalize(x: float, y: float) -> Pt:
    length = math.hypot(x, y)
    if length > 1e-12:
        return (x / length, y / length)
    return (1.0, 0.0)


def rotate(x: float, y: float, angle: float) -> Pt:
    c = math.cos(angle)
    s = math.sin(angle)
    return (x * c - y * s, x * s + y * c)


def compute_polygon_mass_props(raw_verts: Sequence[Pt]) -> dict:
    """Compute exact shoelace area, centroid, recentered CCW vertices,
    outward edge normals, unit-mass moment of inertia I/m, and bounding radius.
    """
    verts: list[Pt] = [(float(v[0]), float(v[1])) for v in raw_verts]
    n = len(verts)

    twice_area = 0.0
    for i in range(n):
        x1, y1 = verts[i]
        x2, y2 = verts[(i + 1) % n]
        twice_area += x1 * y2 - y1 * x2

    if twice_area < 0.0:
        verts.reverse()
        twice_area = -twice_area

    area = max(1e-8, 0.5 * twice_area)
    cx = 0.0
    cy = 0.0
    for i in range(n):
        x1, y1 = verts[i]
        x2, y2 = verts[(i + 1) % n]
        cr = x1 * y2 - y1 * x2
        cx += (x1 + x2) * cr
        cy += (y1 + y2) * cr
    cx /= 6.0 * area
    cy /= 6.0 * area

    centered: list[Pt] = [(x - cx, y - cy) for (x, y) in verts]

    numer = 0.0
    denom = 0.0
    for i in range(n):
        x1, y1 = centered[i]
        x2, y2 = centered[(i + 1) % n]
        cr = abs(x1 * y2 - y1 * x2)
        term = x1 * x1 + y1 * y1 + x1 * x2 + y1 * y2 + x2 * x2 + y2 * y2
        numer += cr * term
        denom += cr

    unit_inertia = numer / (6.0 * denom) if denom > 1e-12 else 0.01

    normals: list[Pt] = []
    for i in range(n):
        x1, y1 = centered[i]
        x2, y2 = centered[(i + 1) % n]
        ex = x2 - x1
        ey = y2 - y1
        normals.append(normalize(ey, -ex))

    bound_radius = 0.0
    for x, y in centered:
        r = math.hypot(x, y)
        if r > bound_radius:
            bound_radius = r

    return {
        "area": area,
        "centroid_offset": (cx, cy),
        "local_verts": centered,
        "local_normals": normals,
        "unit_inertia": unit_inertia,
        "bound_radius": bound_radius,
    }
