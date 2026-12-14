"""Spatially Bounded Electromagnetic Field Zones (B, E, gradB, RF AC)."""

from __future__ import annotations

import math
from typing import Any

_next_field_id = 1


def _alloc_field_id(requested: int | None = None) -> int:
    global _next_field_id
    if requested is not None and requested > 0:
        if requested >= _next_field_id:
            _next_field_id = requested + 1
        return int(requested)
    val = _next_field_id
    _next_field_id += 1
    return val


class FieldZone:
    __slots__ = (
        "id",
        "name",
        "shape",
        "x",
        "y",
        "width",
        "height",
        "radius",
        "angle",
        "ex",
        "ey",
        "bz",
        "grad_bx",
        "grad_by",
        "waveform",
        "freq",
        "phase_deg",
        "enabled",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(camel: str, snake: str, default: Any = None) -> Any:
            if camel in opts and opts[camel] is not None:
                return opts[camel]
            if snake in opts and opts[snake] is not None:
                return opts[snake]
            return default

        self.id: int = _alloc_field_id(opts.get("id"))
        self.name: str = str(opts.get("name") or f"电磁场区_{self.id}")
        self.shape: str = str(opts.get("shape") or "rect")
        self.x: float = float(opts.get("x", 0.0))
        self.y: float = float(opts.get("y", 2.4))
        self.width: float = max(0.2, float(opts.get("width", 3.6)))
        self.height: float = max(0.2, float(opts.get("height", 2.8)))
        self.radius: float = max(0.2, float(opts.get("radius", 1.8)))
        self.angle: float = float(opts.get("angle", 0.0))

        self.ex: float = float(opts.get("ex", 0.0))
        self.ey: float = float(opts.get("ey", 0.0))
        self.bz: float = float(opts.get("bz", 1.0))
        self.grad_bx: float = float(g("gradBx", "grad_bx", 0.0))
        self.grad_by: float = float(g("gradBy", "grad_by", 0.0))

        self.waveform: str = str(opts.get("waveform") or "constant")
        self.freq: float = float(opts.get("freq", 1.0))
        self.phase_deg: float = float(g("phaseDeg", "phase_deg", 0.0))
        self.enabled: bool = opts.get("enabled", True) is not False
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def contains_point(self, wx: float, wy: float) -> bool:
        if not self.enabled:
            return False
        dx = wx - self.x
        dy = wy - self.y
        if self.shape == "circle":
            return dx * dx + dy * dy <= self.radius * self.radius
        if self.angle == 0.0:
            return abs(dx) <= self.width * 0.5 and abs(dy) <= self.height * 0.5
        c = math.cos(-self.angle)
        s = math.sin(-self.angle)
        lx = dx * c - dy * s
        ly = dx * s + dy * c
        return abs(lx) <= self.width * 0.5 and abs(ly) <= self.height * 0.5

    def sample_at(self, wx: float, wy: float, eval_time: float = 0.0) -> tuple[float, float, float] | None:
        if not self.enabled:
            return None
        dx = wx - self.x
        dy = wy - self.y
        if self.shape == "circle":
            if dx * dx + dy * dy > self.radius * self.radius:
                return None
            if self.angle == 0.0:
                lx, ly = dx, dy
            else:
                c = math.cos(-self.angle)
                s = math.sin(-self.angle)
                lx = dx * c - dy * s
                ly = dx * s + dy * c
        else:
            if self.angle == 0.0:
                lx, ly = dx, dy
            else:
                c = math.cos(-self.angle)
                s = math.sin(-self.angle)
                lx = dx * c - dy * s
                ly = dx * s + dy * c
            if abs(lx) > self.width * 0.5 or abs(ly) > self.height * 0.5:
                return None

        mod = 1.0
        if self.waveform == "sine":
            mod = math.cos(math.tau * (self.freq or 1.0) * eval_time + math.radians(self.phase_deg))

        bz_base = self.bz
        if self.grad_bx != 0.0 or self.grad_by != 0.0:
            bz_base += self.grad_bx * lx + self.grad_by * ly

        bz_out = bz_base * (mod if (self.waveform == "sine" and self.ex == 0.0 and self.ey == 0.0) else 1.0)
        return (self.ex * mod, self.ey * mod, bz_out)

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "shape": self.shape,
            "x": self.x,
            "y": self.y,
            "width": self.width,
            "height": self.height,
            "radius": self.radius,
            "angle": self.angle,
            "ex": self.ex,
            "ey": self.ey,
            "bz": self.bz,
            "gradBx": self.grad_bx,
            "gradBy": self.grad_by,
            "waveform": self.waveform,
            "freq": self.freq,
            "phaseDeg": self.phase_deg,
            "enabled": self.enabled,
        }
