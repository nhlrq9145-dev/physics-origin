"""Live 3-Mode Native QPainter Telemetry Oscilloscope (Energy / Momentum / Kinematics)."""

from __future__ import annotations

import math
from typing import Any

from PySide6.QtCore import QPointF, Qt
from PySide6.QtGui import QColor, QFont, QPainter, QPainterPath, QPen
from PySide6.QtWidgets import (
    QFrame,
    QHBoxLayout,
    QLabel,
    QPushButton,
    QVBoxLayout,
    QWidget,
)

from .i18n import SettingsAndI18n
from .theme import CANVAS_PALETTES


class _ScopeCanvas(QWidget):
    def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.setMinimumHeight(94)
        self.theme: str = "obsidian"
        self.series: list[tuple[list[float], str, bool]] = []  # (values, color_hex, dashed)
        self.zero_line: bool = False

    def set_data(
        self,
        series: list[tuple[list[float], str, bool]],
        theme: str,
        zero_line: bool = False,
    ) -> None:
        self.series = series
        self.theme = theme
        self.zero_line = zero_line
        self.update()

    def paintEvent(self, event: Any) -> None:
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing, True)
        pal = CANVAS_PALETTES.get(self.theme, CANVAS_PALETTES["obsidian"])

        w = float(self.width())
        h = float(self.height())
        p.fillRect(self.rect(), QColor(pal["scope_bg"]))

        # Subtle oscilloscope grid
        grid_pen = QPen(QColor(pal["scope_grid"]), 1.0)
        p.setPen(grid_pen)
        for i in range(1, 4):
            y = h * i / 4.0
            p.drawLine(QPointF(0.0, y), QPointF(w, y))
        for i in range(1, 6):
            x = w * i / 6.0
            p.drawLine(QPointF(x, 0.0), QPointF(x, h))

        # Compute min/max across all series
        v_min = math.inf
        v_max = -math.inf
        max_len = 0
        for vals, _, _ in self.series:
            if not vals:
                continue
            max_len = max(max_len, len(vals))
            for v in vals:
                if math.isfinite(v):
                    if v < v_min:
                        v_min = v
                    if v > v_max:
                        v_max = v

        if max_len < 2 or not math.isfinite(v_min):
            p.setPen(QColor(pal["text_muted"]))
            p.setFont(QFont("Consolas", 9))
            p.drawText(self.rect(), Qt.AlignmentFlag.AlignCenter, "—")
            p.end()
            return

        if self.zero_line:
            v_min = min(v_min, 0.0)
            v_max = max(v_max, 0.0)

        span = v_max - v_min
        if span < 1e-4:
            pad = max(1.0, abs(v_max) * 0.15)
            v_min -= pad
            v_max += pad
        else:
            v_min -= span * 0.12
            v_max += span * 0.12

        pad_x = 6.0
        pad_y = 6.0
        usable_w = max(10.0, w - 2.0 * pad_x)
        usable_h = max(10.0, h - 2.0 * pad_y)
        inv_span = 1.0 / (v_max - v_min)

        if v_min < 0.0 < v_max:
            y0 = pad_y + (1.0 - (0.0 - v_min) * inv_span) * usable_h
            zpen = QPen(QColor(pal["axis_x"]), 1.0, Qt.PenStyle.DashLine)
            p.setPen(zpen)
            p.drawLine(QPointF(pad_x, y0), QPointF(w - pad_x, y0))

        for vals, col_hex, dashed in self.series:
            if len(vals) < 2:
                continue
            path = QPainterPath()
            n = len(vals)
            for idx, v in enumerate(vals):
                if not math.isfinite(v):
                    continue
                x = pad_x + (idx / max(1, n - 1)) * usable_w
                y = pad_y + (1.0 - (v - v_min) * inv_span) * usable_h
                if idx == 0:
                    path.moveTo(x, y)
                else:
                    path.lineTo(x, y)
            pen = QPen(
                QColor(col_hex),
                1.6 if not dashed else 1.4,
                Qt.PenStyle.DashLine if dashed else Qt.PenStyle.SolidLine,
            )
            p.setPen(pen)
            p.drawPath(path)

        # Min/Max labels
        p.setPen(QColor(pal["text_muted"]))
        p.setFont(QFont("Consolas", 8))
        p.drawText(QPointF(6.0, 13.0), f"{v_max:.2f}")
        p.drawText(QPointF(6.0, h - 5.0), f"{v_min:.2f}")
        p.end()


class TelemetryOscilloscope(QFrame):
    """Floating 3-mode real-time oscilloscope docked at bottom-right of the viewport."""

    def __init__(self, i18n: SettingsAndI18n, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.setObjectName("scopeFrame")
        self.i18n = i18n
        self.mode: str = "energy"  # 'energy' | 'momentum' | 'kinematics'
        self.max_samples: int = 240

        self.buf_ek: list[float] = []
        self.buf_ep: list[float] = []
        self.buf_es: list[float] = []
        self.buf_etot: list[float] = []
        self.buf_px: list[float] = []
        self.buf_py: list[float] = []
        self.buf_pmag: list[float] = []
        self.buf_lz: list[float] = []
        self.buf_v: list[float] = []
        self.buf_a: list[float] = []
        self.buf_w: list[float] = []

        self.setFixedSize(332, 166)

        root = QVBoxLayout(self)
        root.setContentsMargins(8, 6, 8, 6)
        root.setSpacing(4)

        top_row = QHBoxLayout()
        top_row.setSpacing(4)

        self.btn_energy = QPushButton()
        self.btn_energy.setCheckable(True)
        self.btn_energy.setChecked(True)
        self.btn_energy.clicked.connect(lambda: self.set_mode("energy"))

        self.btn_momentum = QPushButton()
        self.btn_momentum.setCheckable(True)
        self.btn_momentum.clicked.connect(lambda: self.set_mode("momentum"))

        self.btn_kinematics = QPushButton()
        self.btn_kinematics.setCheckable(True)
        self.btn_kinematics.clicked.connect(lambda: self.set_mode("kinematics"))

        for b in (self.btn_energy, self.btn_momentum, self.btn_kinematics):
            b.setFixedHeight(22)
            b.setStyleSheet("padding: 1px 6px; font-size: 10px;")
            top_row.addWidget(b)

        top_row.addStretch(1)
        self.lbl_readout = QLabel("ΔE 0.000 J")
        self.lbl_readout.setObjectName("telemetryReadout")
        self.lbl_readout.setStyleSheet("font-size: 10px;")
        top_row.addWidget(self.lbl_readout)
        root.addLayout(top_row)

        self.canvas = _ScopeCanvas(self)
        root.addWidget(self.canvas, 1)

        self.lbl_legend = QLabel()
        self.lbl_legend.setStyleSheet("font-size: 10px;")
        root.addWidget(self.lbl_legend)

        self.retranslate()

    def clear(self) -> None:
        for buf in (
            self.buf_ek,
            self.buf_ep,
            self.buf_es,
            self.buf_etot,
            self.buf_px,
            self.buf_py,
            self.buf_pmag,
            self.buf_lz,
            self.buf_v,
            self.buf_a,
            self.buf_w,
        ):
            buf.clear()
        self.canvas.set_data([], self.i18n.active_theme)

    def set_mode(self, mode: str) -> None:
        self.mode = mode
        self.btn_energy.setChecked(mode == "energy")
        self.btn_momentum.setChecked(mode == "momentum")
        self.btn_kinematics.setChecked(mode == "kinematics")
        self._refresh_legend()
        self._redraw()

    def retranslate(self) -> None:
        L = self.i18n.L
        self.btn_energy.setText(L("能量守恒", "Energy"))
        self.btn_momentum.setText(L("动量守恒", "Momentum"))
        self.btn_kinematics.setText(L("运动学", "Kinematics"))
        self._refresh_legend()

    def _refresh_legend(self) -> None:
        L = self.i18n.L
        if self.mode == "energy":
            self.lbl_legend.setText(
                f"<span style='color:#38d9f5'>● {L('动能 Ek', 'Ek')}</span> &nbsp;"
                f"<span style='color:#f5ae52'>● {L('势能 Ep', 'Ep')}</span> &nbsp;"
                f"<span style='color:#a78bfa'>● {L('弹势 Es', 'Es')}</span> &nbsp;"
                f"<span style='color:#34d399'>┄ {L('总能 E₀', 'Total E')}</span>"
            )
        elif self.mode == "momentum":
            self.lbl_legend.setText(
                f"<span style='color:#38d9f5'>● Px</span> &nbsp;"
                f"<span style='color:#34d399'>● Py</span> &nbsp;"
                f"<span style='color:#f5ae52'>● |P|</span> &nbsp;"
                f"<span style='color:#e2e8f0'>┄ Lz</span>"
            )
        else:
            self.lbl_legend.setText(
                f"<span style='color:#34d399'>● {L('速率 |v|', '|v|')}</span> &nbsp;"
                f"<span style='color:#fb7185'>● {L('加速度 |a|', '|a|')}</span> &nbsp;"
                f"<span style='color:#f5ae52'>┄ {L('角速度 ω', 'ω')}</span>"
            )

    def push_sample(self, world: Any, selected_body: Any | None) -> None:
        e = world.compute_energies()
        m = world.compute_momentum()

        def push(buf: list[float], val: float) -> None:
            buf.append(val)
            if len(buf) > self.max_samples:
                del buf[: len(buf) - self.max_samples]

        push(self.buf_ek, e["ek"])
        push(self.buf_ep, e["ep"])
        push(self.buf_es, e["es"])
        push(self.buf_etot, e["total"])

        push(self.buf_px, m["px"])
        push(self.buf_py, m["py"])
        push(self.buf_pmag, m["pMag"])
        push(self.buf_lz, m["lz"])

        target = selected_body
        if target is None:
            for b in world.bodies:
                if b.type == "dynamic":
                    target = b
                    break
        if target is not None:
            push(self.buf_v, math.hypot(target.vx, target.vy))
            push(self.buf_a, math.hypot(target.ax, target.ay))
            push(self.buf_w, target.omega)
        else:
            push(self.buf_v, 0.0)
            push(self.buf_a, 0.0)
            push(self.buf_w, 0.0)

        self._update_readout(world, e, m, target)
        self._redraw()

    def _update_readout(self, world: Any, e: dict[str, float], m: dict[str, float], target: Any | None) -> None:
        fmt = self.i18n.fmt
        if self.mode == "energy":
            de = e["total"] - world.initial_energy
            self.lbl_readout.setText(f"ΔE {de:+.{int(self.i18n.settings.get('precision', 3))}f} J")
        elif self.mode == "momentum":
            self.lbl_readout.setText(f"Px {fmt(m['px'])} · Py {fmt(m['py'])}")
        else:
            if target is not None:
                v = math.hypot(target.vx, target.vy)
                a = math.hypot(target.ax, target.ay)
                self.lbl_readout.setText(f"v {fmt(v)} · a {fmt(a)}")
            else:
                self.lbl_readout.setText("v 0.00 · a 0.00")

    def _redraw(self) -> None:
        theme = self.i18n.active_theme
        if self.mode == "energy":
            self.canvas.set_data(
                [
                    (self.buf_ek, "#38d9f5", False),
                    (self.buf_ep, "#f5ae52", False),
                    (self.buf_es, "#a78bfa", False),
                    (self.buf_etot, "#34d399", True),
                ],
                theme,
                zero_line=False,
            )
        elif self.mode == "momentum":
            lz_col = "#e2e8f0" if theme != "blueprint" else "#334155"
            self.canvas.set_data(
                [
                    (self.buf_px, "#38d9f5", False),
                    (self.buf_py, "#34d399", False),
                    (self.buf_pmag, "#f5ae52", False),
                    (self.buf_lz, lz_col, True),
                ],
                theme,
                zero_line=True,
            )
        else:
            self.canvas.set_data(
                [
                    (self.buf_v, "#34d399", False),
                    (self.buf_a, "#fb7185", False),
                    (self.buf_w, "#f5ae52", True),
                ],
                theme,
                zero_line=True,
            )
