"""Large-Scale Relativistic Spacetime Viewport & Relativistic Telemetry Oscilloscope (Native Qt 6 QPainter)."""

from __future__ import annotations

import math
from typing import Any, Callable

from PySide6.QtCore import QPointF, QRectF, Qt, Signal
from PySide6.QtGui import (
    QColor,
    QFont,
    QMouseEvent,
    QPainter,
    QPainterPath,
    QPen,
    QPolygonF,
    QRadialGradient,
    QWheelEvent,
)
from PySide6.QtWidgets import QFrame, QHBoxLayout, QLabel, QPushButton, QVBoxLayout, QWidget

from ..core.optics import wavelength_to_hex
from ..relativity.world import RelativisticBody, RelativisticWorld
from .i18n import SettingsAndI18n
from .oscilloscope import _ScopeCanvas
from .theme import CANVAS_PALETTES


class RelativityOscilloscope(QFrame):
    """Floating 3-mode relativistic oscilloscope: 4-Energy/γ, GW Strain/Redshift, Proper Time τ vs t."""

    def __init__(self, i18n: SettingsAndI18n, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.setObjectName("scopeFrame")
        self.i18n = i18n
        self.mode: str = "dilation"  # 'dilation' | 'energy' | 'gw'
        self.max_samples: int = 240

        self.buf_beta: list[float] = []
        self.buf_gamma: list[float] = []
        self.buf_tau: list[float] = []
        self.buf_t: list[float] = []
        self.buf_etot: list[float] = []
        self.buf_ek: list[float] = []
        self.buf_gw: list[float] = []
        self.buf_a: list[float] = []
        self.buf_z: list[float] = []

        self.setFixedSize(338, 168)
        root = QVBoxLayout(self)
        root.setContentsMargins(8, 6, 8, 6)
        root.setSpacing(4)

        top = QHBoxLayout()
        top.setSpacing(4)
        self.btn_dil = QPushButton()
        self.btn_eng = QPushButton()
        self.btn_gw = QPushButton()
        for b, m in ((self.btn_dil, "dilation"), (self.btn_eng, "energy"), (self.btn_gw, "gw")):
            b.setCheckable(True)
            b.setFixedHeight(22)
            b.setStyleSheet("padding: 1px 6px; font-size: 10px;")
            b.clicked.connect(lambda _=False, mode=m: self.set_mode(mode))
            top.addWidget(b)
        self.btn_dil.setChecked(True)
        top.addStretch(1)
        self.lbl_readout = QLabel("γ = 1.000")
        self.lbl_readout.setObjectName("telemetryReadout")
        self.lbl_readout.setStyleSheet("font-size: 10px;")
        top.addWidget(self.lbl_readout)
        root.addLayout(top)

        self.canvas = _ScopeCanvas(self)
        root.addWidget(self.canvas, 1)

        self.lbl_legend = QLabel()
        self.lbl_legend.setStyleSheet("font-size: 10px;")
        root.addWidget(self.lbl_legend)
        self.retranslate()

    def clear(self) -> None:
        for buf in (
            self.buf_beta,
            self.buf_gamma,
            self.buf_tau,
            self.buf_t,
            self.buf_etot,
            self.buf_ek,
            self.buf_gw,
            self.buf_a,
            self.buf_z,
        ):
            buf.clear()
        self.canvas.set_data([], self.i18n.active_theme)

    def set_mode(self, mode: str) -> None:
        self.mode = mode
        self.btn_dil.setChecked(mode == "dilation")
        self.btn_eng.setChecked(mode == "energy")
        self.btn_gw.setChecked(mode == "gw")
        self._refresh_legend()
        self._redraw()

    def retranslate(self) -> None:
        L = self.i18n.L
        self.btn_dil.setText(L("时空/γ", "Time && γ"))
        self.btn_eng.setText(L("四维能量", "4-Energy"))
        self.btn_gw.setText(L("引力波/宇宙", "GW / a(t)"))
        self._refresh_legend()

    def _refresh_legend(self) -> None:
        L = self.i18n.L
        if self.mode == "dilation":
            self.lbl_legend.setText(
                f"<span style='color:#f5a623'>● β=v/c</span> &nbsp;"
                f"<span style='color:#c084fc'>● γ</span> &nbsp;"
                f"<span style='color:#38d9f5'>┄ {L('固有时 τ', 'Proper τ')}</span>"
            )
        elif self.mode == "energy":
            self.lbl_legend.setText(
                f"<span style='color:#f5a623'>● {L('总能 E', 'Total E')}</span> &nbsp;"
                f"<span style='color:#38d9f5'>● {L('相对论动能', 'Rel Ek')}</span>"
            )
        else:
            self.lbl_legend.setText(
                f"<span style='color:#c084fc'>● {L('引力波 h+', 'GW h+')}</span> &nbsp;"
                f"<span style='color:#34d399'>● {L('尺度因子 a(t)', 'Scale a(t)')}</span> &nbsp;"
                f"<span style='color:#fb7185'>┄ z</span>"
            )

    def push_sample(self, world: RelativisticWorld, selected_body: RelativisticBody | None) -> None:
        tel = world.compute_rel_telemetry(selected_body)

        def push(buf: list[float], val: float) -> None:
            buf.append(val)
            if len(buf) > self.max_samples:
                del buf[: len(buf) - self.max_samples]

        push(self.buf_beta, tel["target_beta"])
        push(self.buf_gamma, min(15.0, tel["target_gamma"]))
        push(self.buf_tau, tel["target_tau"])
        push(self.buf_t, world.time)
        push(self.buf_etot, tel["total_e"])
        push(self.buf_ek, tel["kinetic_e"])
        push(self.buf_gw, tel["gw_strain"])
        push(self.buf_a, tel["scale_a"])
        push(self.buf_z, min(10.0, tel["target_z"]))

        fmt = self.i18n.fmt
        if self.mode == "dilation":
            self.lbl_readout.setText(f"β={fmt(tel['target_beta'])}c · γ={fmt(tel['target_gamma'])}")
        elif self.mode == "energy":
            self.lbl_readout.setText(f"E={fmt(tel['total_e'])} mc²")
        else:
            if world.physics_mode == "cosmology_flrw":
                self.lbl_readout.setText(f"a={fmt(tel['scale_a'])} · q={tel['decel_q']:+.2f}")
            else:
                self.lbl_readout.setText(f"h+={tel['gw_strain']:+.3f} · f={tel['gw_freq']:.3f}")
        self._redraw()

    def _redraw(self) -> None:
        theme = self.i18n.active_theme
        if self.mode == "dilation":
            self.canvas.set_data(
                [
                    (self.buf_beta, "#f5a623", False),
                    (self.buf_gamma, "#c084fc", False),
                ],
                theme,
                zero_line=False,
            )
        elif self.mode == "energy":
            self.canvas.set_data(
                [
                    (self.buf_etot, "#f5a623", False),
                    (self.buf_ek, "#38d9f5", False),
                ],
                theme,
                zero_line=False,
            )
        else:
            self.canvas.set_data(
                [
                    (self.buf_gw, "#c084fc", False),
                    (self.buf_a, "#34d399", False),
                    (self.buf_z, "#fb7185", True),
                ],
                theme,
                zero_line=True,
            )


class RelativityViewport(QWidget):
    """Curved-Spacetime & Large-Scale Relativistic Interactive QPainter Viewport."""

    selection_changed = Signal()
    scene_modified = Signal()

    def __init__(
        self,
        world: RelativisticWorld,
        i18n: SettingsAndI18n,
        is_running_fn: Callable[[], bool],
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.world = world
        self.i18n = i18n
        self.is_running_fn = is_running_fn

        self.setMouseTracking(True)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setMinimumSize(420, 320)

        self.cam_x: float = 0.0
        self.cam_y: float = 0.0
        self.zoom: float = 28.0  # px per relativistic length unit (r_s / ly / km / Gpc)

        self.tool: str = "select"  # 'select' | 'rel_star' | 'rel_photon' | 'rel_bh' | 'rel_clock'
        self.selected_id: int | None = None

        self._drag_mode: str | None = None
        self._pan_sx = 0.0
        self._pan_sy = 0.0
        self._pan_cx = 0.0
        self._pan_cy = 0.0
        self._drag_start_w: tuple[float, float] = (0.0, 0.0)
        self._drag_curr_w: tuple[float, float] = (0.0, 0.0)

        # Deterministic starfield points in normalized [0,1]x[0,1]
        self._stars: list[tuple[float, float, float, int]] = []
        seed = 4219
        for _ in range(130):
            seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
            sx = (seed % 10000) / 10000.0
            seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
            sy = (seed % 10000) / 10000.0
            seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
            rad = 0.7 + (seed % 100) / 85.0
            alpha = 65 + (seed % 140)
            self._stars.append((sx, sy, rad, alpha))

        # Top HUD prompt
        self.hud_top = QFrame(self)
        self.hud_top.setObjectName("hudPill")
        tl = QHBoxLayout(self.hud_top)
        tl.setContentsMargins(10, 4, 10, 4)
        self.lbl_prompt = QLabel()
        self.lbl_prompt.setObjectName("mutedLabel")
        tl.addWidget(self.lbl_prompt)

        # Bottom-Left HUD
        self.hud_bottom = QFrame(self)
        self.hud_bottom.setObjectName("hudPill")
        bl = QHBoxLayout(self.hud_bottom)
        bl.setContentsMargins(10, 3, 6, 3)
        bl.setSpacing(10)
        self.lbl_cursor = QLabel("X: 0.00 r_s  Y: 0.00 r_s")
        self.lbl_cursor.setObjectName("telemetryReadout")
        self.lbl_zoom = QLabel("28 px/r_s")
        self.lbl_zoom.setObjectName("mutedLabel")
        self.btn_reset_view = QPushButton()
        self.btn_reset_view.setFixedHeight(22)
        self.btn_reset_view.setStyleSheet("padding: 1px 8px; font-size: 11px;")
        self.btn_reset_view.clicked.connect(self.reset_view)
        bl.addWidget(self.lbl_cursor)
        bl.addWidget(self.lbl_zoom)
        bl.addWidget(self.btn_reset_view)

        self.scope = RelativityOscilloscope(self.i18n, self)
        self.retranslate()

    def _tool_prompt(self) -> str:
        L = self.i18n.L
        prompts = {
            "select": L(
                "相对论观测/选择 (V)：点击选中黑洞、恒星、飞船或原子钟检视四维物理量；右键拖拽平移、滚轮缩放",
                "Relativity Select (V): Click any black hole, star, starship or clock; right-drag pan, wheel zoom",
            ),
            "rel_star": L(
                "发射测试星体 (M)：按住拖拽以相对论速度 v < c 发射大尺度轨道测试体",
                "Launch Orbiting Probe (M): Drag to launch relativistic test body (v < c)",
            ),
            "rel_photon": L(
                "发射类光光子 (O)：按住拖拽方向发射严格遵循史瓦西零测地线的光线",
                "Fire Null Photon (O): Drag direction to shoot exact Schwarzschild null-geodesic photon",
            ),
            "rel_bh": L(
                "放置黑洞 (B)：点击放置史瓦西黑洞奇点（自动弯曲周围时空度规网格）",
                "Place Black Hole (B): Click to place Schwarzschild horizon curving spacetime",
            ),
            "rel_clock": L(
                "放置原子钟 (K)：点击放置静止引力时间膨胀观测原子钟 dτ/dt = √(1-r_s/r)",
                "Place Atomic Clock (K): Click to place gravitational time-dilation clock",
            ),
        }
        return prompts.get(self.tool, prompts["select"])

    def retranslate(self) -> None:
        self.lbl_prompt.setText(self._tool_prompt())
        self.btn_reset_view.setText(self.i18n.L("归中视界", "Reset View"))
        self.scope.retranslate()
        self._layout_overlays()
        self.update()

    def set_tool(self, tid: str) -> None:
        self.tool = tid
        self._drag_mode = None
        self.lbl_prompt.setText(self._tool_prompt())
        self._layout_overlays()
        self.update()

    def set_selection(self, bid: int | None) -> None:
        self.selected_id = bid
        self.selection_changed.emit()
        self.update()

    def get_selected_body(self) -> RelativisticBody | None:
        return self.world.get_body_by_id(self.selected_id)

    def reset_view(self) -> None:
        self.fit_scene()
        self.update()

    def fit_scene(self) -> None:
        min_x, max_x = math.inf, -math.inf
        min_y, max_y = math.inf, -math.inf
        for b in self.world.bodies:
            if not b.alive:
                continue
            r = max(b.radius, b.r_s * 3.0 if b.r_s > 0 else 1.5)
            min_x = min(min_x, b.x - r)
            max_x = max(max_x, b.x + r)
            min_y = min(min_y, b.y - r)
            max_y = max(max_y, b.y + r)
        for ph in self.world.photons:
            min_x = min(min_x, ph.x - 1.5)
            max_x = max(max_x, ph.x + 1.5)
            min_y = min(min_y, ph.y - 1.5)
            max_y = max(max_y, ph.y + 1.5)

        if not math.isfinite(min_x):
            self.cam_x, self.cam_y, self.zoom = 0.0, 0.0, 28.0
        else:
            has_muon = any(b.decay_tau0 > 0.0 for b in self.world.bodies)
            has_spring = any(b.spring_k > 0.0 for b in self.world.bodies)
            if self.world.physics_mode == "gr_kerr":
                span_x, span_y = 15.5, 13.5
                self.cam_x, self.cam_y = 0.0, 0.0
            elif self.world.physics_mode == "gr_schwarzschild" and self.world.photons:
                span_x = max(35.0, (max_x - min_x) * 1.15)
                span_y = max(19.0, (max_y - min_y) * 1.3)
                self.cam_x = 0.0 if abs(self.world.bodies[0].x) < 1.0 else 0.5 * (min_x + max_x)
                self.cam_y = 0.0
            elif self.world.physics_mode == "cosmology_flrw":
                span_x, span_y = 28.0, 22.0
                self.cam_x, self.cam_y = 0.0, 0.0
            elif has_muon:
                span_x, span_y = 16.0, 13.2
                self.cam_x, self.cam_y = 0.0, 4.9
            elif has_spring:
                span_x, span_y = 10.5, 8.2
                self.cam_x, self.cam_y = 0.0, 0.0
            else:
                span_x = max(14.0, (max_x - min_x) * 1.45)
                span_y = max(10.0, (max_y - min_y) * 1.45)
                self.cam_x = 0.5 * (min_x + max_x)
                self.cam_y = 0.5 * (min_y + max_y)
            vw = max(320.0, float(self.width()) - 60.0)
            vh = max(240.0, float(self.height()) - 90.0)
            self.zoom = max(8.0, min(90.0, min(vw / span_x, vh / span_y)))
        self.lbl_zoom.setText(f"{round(self.zoom)} px/{self.world.length_unit}")
        self.lbl_cursor.setText(f"X: 0.00 {self.world.length_unit}   Y: 0.00 {self.world.length_unit}")

    def world_to_screen(self, wx: float, wy: float) -> tuple[float, float]:
        return (
            self.width() * 0.5 + (wx - self.cam_x) * self.zoom,
            self.height() * 0.5 - (wy - self.cam_y) * self.zoom,
        )

    def screen_to_world(self, sx: float, sy: float) -> tuple[float, float]:
        return (
            self.cam_x + (sx - self.width() * 0.5) / self.zoom,
            self.cam_y - (sy - self.height() * 0.5) / self.zoom,
        )

    def resizeEvent(self, event: Any) -> None:
        super().resizeEvent(event)
        self._layout_overlays()

    def _layout_overlays(self) -> None:
        w, h = self.width(), self.height()
        self.hud_top.adjustSize()
        top_w = min(max(240, self.hud_top.sizeHint().width()), max(240, w - 24))
        self.hud_top.setGeometry(12, 10, top_w, self.hud_top.sizeHint().height())
        self.hud_bottom.adjustSize()
        bw, bh = self.hud_bottom.sizeHint().width(), self.hud_bottom.sizeHint().height()
        self.hud_bottom.setGeometry(12, max(44, h - bh - 12), bw, bh)
        show_scope = bool(self.i18n.settings.get("showOscilloscope", True))
        self.scope.setVisible(show_scope)
        if show_scope:
            self.scope.move(max(12, w - self.scope.width() - 12), max(44, h - self.scope.height() - 12))

    # ==================== MOUSE INTERACTION ====================

    def wheelEvent(self, event: QWheelEvent) -> None:
        d = event.angleDelta().y()
        if d == 0:
            return
        pos = event.position()
        w0 = self.screen_to_world(pos.x(), pos.y())
        self.zoom = max(4.0, min(260.0, self.zoom * (1.13 if d > 0 else 1.0 / 1.13)))
        w1 = self.screen_to_world(pos.x(), pos.y())
        self.cam_x += w0[0] - w1[0]
        self.cam_y += w0[1] - w1[1]
        self.lbl_zoom.setText(f"{round(self.zoom)} px/{self.world.length_unit}")
        self.lbl_cursor.setText(f"X: 0.00 {self.world.length_unit}   Y: 0.00 {self.world.length_unit}")
        self.update()

    def mousePressEvent(self, event: QMouseEvent) -> None:
        self.setFocus()
        sx, sy = event.position().x(), event.position().y()
        if event.button() in (Qt.MouseButton.RightButton, Qt.MouseButton.MiddleButton):
            self._drag_mode = "pan"
            self._pan_sx, self._pan_sy = sx, sy
            self._pan_cx, self._pan_cy = self.cam_x, self.cam_y
            self.setCursor(Qt.CursorShape.ClosedHandCursor)
            return
        if event.button() != Qt.MouseButton.LeftButton:
            return

        wx, wy = self.screen_to_world(sx, sy)
        if self.tool == "select":
            tol = 18.0 / max(4.0, self.zoom)
            best_b = None
            best_d = math.inf
            for b in self.world.bodies:
                if not b.alive:
                    continue
                d = math.hypot(wx - b.x, wy - b.y)
                if d <= max(b.radius, tol) and d < best_d:
                    best_d = d
                    best_b = b
            self.set_selection(best_b.id if best_b else None)
            return

        if self.tool == "rel_bh":
            nb = self.world.add_body(
                {
                    "name": f"史瓦西黑洞_{len(self.world.bodies) + 1}",
                    "role": "black_hole",
                    "fixed": True,
                    "x": wx,
                    "y": wy,
                    "r_s": 1.0,
                    "radius": 1.0,
                    "rest_mass": 0.5,
                    "color": "#f5a623",
                }
            )
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            self.set_selection(nb.id)
            self.scene_modified.emit()
            return

        if self.tool == "rel_clock":
            nb = self.world.add_body(
                {
                    "name": f"引力原子钟_{len(self.world.bodies) + 1}",
                    "role": "clock",
                    "fixed": True,
                    "x": wx,
                    "y": wy,
                    "radius": 0.30,
                    "color": "#38d9f5",
                }
            )
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            self.set_selection(nb.id)
            self.scene_modified.emit()
            return

        if self.tool in ("rel_star", "rel_photon"):
            self._drag_mode = f"spawn_{self.tool}"
            self._drag_start_w = (wx, wy)
            self._drag_curr_w = (wx, wy)
            self.update()

    def mouseMoveEvent(self, event: QMouseEvent) -> None:
        sx, sy = event.position().x(), event.position().y()
        wx, wy = self.screen_to_world(sx, sy)
        u = self.world.length_unit
        p_dec = min(3, int(self.i18n.settings.get("precision", 3)))
        self.lbl_cursor.setText(f"X: {wx:.{p_dec}f} {u}   Y: {wy:.{p_dec}f} {u}")
        if self._drag_mode == "pan":
            self.cam_x = self._pan_cx - (sx - self._pan_sx) / self.zoom
            self.cam_y = self._pan_cy + (sy - self._pan_sy) / self.zoom
            self.update()
        elif self._drag_mode and self._drag_mode.startswith("spawn_"):
            self._drag_curr_w = (wx, wy)
            self.update()

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:
        mode = self._drag_mode
        self._drag_mode = None
        self.setCursor(Qt.CursorShape.ArrowCursor)
        if not mode or mode == "pan":
            return
        x0, y0 = self._drag_start_w
        x1, y1 = self._drag_curr_w
        dx, dy = x1 - x0, y1 - y0
        if mode == "spawn_rel_photon":
            km = math.hypot(dx, dy)
            kx, ky = (dx / km, dy / km) if km > 0.1 else (1.0, 0.0)
            self.world.add_photon(
                {
                    "name": f"光子_{len(self.world.photons) + 1}",
                    "x": x0,
                    "y": y0,
                    "kx": kx,
                    "ky": ky,
                    "wavelength_nm": 510.0,
                    "color": "#fde047",
                }
            )
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            self.scene_modified.emit()
        elif mode == "spawn_rel_star":
            vx = dx * 0.08
            vy = dy * 0.08
            spd = math.hypot(vx, vy)
            if spd > 0.92:
                vx *= 0.92 / spd
                vy *= 0.92 / spd
            nb = self.world.add_body(
                {
                    "name": f"相对论天体_{len(self.world.bodies) + 1}",
                    "role": "star",
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "ux": vx,
                    "uy": vy,
                    "rest_mass": 1.0,
                    "radius": 0.30,
                    "color": "#f5a623",
                }
            )
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            self.set_selection(nb.id)
            self.scene_modified.emit()

    # ==================== CURVED SPACETIME RENDERING ====================

    def paintEvent(self, event: Any) -> None:
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing, True)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing, True)

        theme = self.i18n.active_theme
        pal = CANVAS_PALETTES.get(theme, CANVAS_PALETTES["cosmos"])
        w, h = float(self.width()), float(self.height())

        # 1. Cosmic / Engineering Background Gradient
        grad = QRadialGradient(w * 0.5, h * 0.48, max(w, h) * 0.72)
        grad.setColorAt(0.0, QColor(pal["bg_center"]))
        grad.setColorAt(1.0, QColor(pal["bg_edge"]))
        p.fillRect(self.rect(), grad)

        # 2. Subtle deep-space starfield in dark/cosmos themes
        if theme != "blueprint":
            p.setPen(Qt.PenStyle.NoPen)
            for sx_n, sy_n, rad, alpha in self._stars:
                sc = QColor("#f5e6c8" if theme == "cosmos" else "#cbd5e1")
                sc.setAlpha(alpha)
                p.setBrush(sc)
                p.drawEllipse(QPointF(sx_n * w, sy_n * h), rad, rad)

        # 3. Physically Warped Spacetime Curvature Grid (or FLRW expanding comoving grid)
        if self.i18n.settings.get("showGrid", True):
            self._draw_spacetime_grid(p, pal, w, h)

        # 4. Gravitational-Wave Spiral Ripples (in binary inspiral mode)
        if self.world.physics_mode == "gr_binary_gw":
            self._draw_gw_ripples(p, pal)

        # 5. FLRW Hubble Sphere R_H = c / H(t)
        if self.world.physics_mode == "cosmology_flrw":
            self._draw_hubble_sphere(p, pal)

        # 6. SR Global Magnetic Field lattice, Atmospheric Muon Layers & Relativistic Springs
        if abs(self.world.magnetic_bz) > 1e-4:
            self._draw_sr_magnetic_lattice(p, pal, w, h)
        if any(b.decay_tau0 > 0.0 for b in self.world.bodies):
            self._draw_muon_atmosphere(p, pal, w)
        self._draw_relativistic_springs(p, pal)

        # 7. Geodesic & Worldline Trails
        if self.i18n.settings.get("showTrails", True):
            self._draw_trails(p)

        # 8. Null-Geodesic Photons (luminous relativistic light rays)
        self._draw_photons(p, theme)

        # 9. Relativistic Bodies (Black Holes, Stars, Lorentz-Contracted Starships, Clocks, Galaxies)
        for b in self.world.bodies:
            if b.alive:
                self._draw_rel_body(p, b, pal, theme)

        # 10. Velocity Vectors
        if self.i18n.settings.get("showVelocity", True):
            self._draw_rel_velocities(p, pal)

        # 11. Spawn drag arrow
        if self._drag_mode and self._drag_mode.startswith("spawn_"):
            x0, y0 = self.world_to_screen(*self._drag_start_w)
            x1, y1 = self.world_to_screen(*self._drag_curr_w)
            p.setPen(QPen(QColor(pal["selection"]), 2.0, Qt.PenStyle.DashLine))
            p.drawLine(QPointF(x0, y0), QPointF(x1, y1))

        # 12. Scale bar & Active Spacetime Metric Badges
        self._draw_badges(p, pal, w)
        p.end()

    def _warp_point(self, wx: float, wy: float, bhs: list[RelativisticBody]) -> tuple[float, float]:
        """Visually deform spacetime grid toward massive Schwarzschild horizons."""
        if not bhs:
            return (wx, wy)
        ox, oy = wx, wy
        for bh in bhs:
            dx = wx - bh.x
            dy = wy - bh.y
            r2 = dx * dx + dy * dy
            r = math.sqrt(r2 + 0.35 * bh.r_s * bh.r_s)
            pull = min(0.68, (1.35 * bh.r_s) / (r + 0.55 * bh.r_s))
            ox -= dx * pull * 0.42
            oy -= dy * pull * 0.42
        return (ox, oy)

    def _draw_spacetime_grid(self, p: QPainter, pal: dict[str, str], w: float, h: float) -> None:
        p.setBrush(Qt.BrushStyle.NoBrush)
        bhs = [b for b in self.world.bodies if b.alive and b.r_s > 0.0]
        raw = 72.0 / max(1.0, self.zoom)
        exp10 = 10.0 ** math.floor(math.log10(max(1e-6, raw)))
        step = exp10
        for m in (1.0, 2.0, 5.0, 10.0):
            if m * exp10 >= raw:
                step = m * exp10
                break
        if self.world.physics_mode == "cosmology_flrw":
            step = max(0.5, 4.0 * self.world.scale_factor_a)

        wl, wt = self.screen_to_world(0.0, 0.0)
        wr, wb = self.screen_to_world(w, h)

        pen_grid = QPen(QColor(pal["grid_major"]), 1.0)
        pen_axis = QPen(QColor(pal["axis_x"]), 1.4)

        # Vertical warped grid curves
        x = math.floor(wl / step) * step
        samples = 42 if bhs else 2
        while x <= wr:
            is_ax = abs(x) < step * 0.05
            p.setPen(pen_axis if is_ax else pen_grid)
            path = QPainterPath()
            for k in range(samples + 1):
                yy = wb + (wt - wb) * (k / samples)
                ux, uy = self._warp_point(x, yy, bhs) if bhs else (x, yy)
                sx, sy = self.world_to_screen(ux, uy)
                if k == 0:
                    path.moveTo(sx, sy)
                else:
                    path.lineTo(sx, sy)
            p.drawPath(path)
            x += step

        # Horizontal warped grid curves
        y = math.floor(wb / step) * step
        while y <= wt:
            is_ax = abs(y) < step * 0.05
            p.setPen(pen_axis if is_ax else pen_grid)
            path = QPainterPath()
            for k in range(samples + 1):
                xx = wl + (wr - wl) * (k / samples)
                ux, uy = self._warp_point(xx, y, bhs) if bhs else (xx, y)
                sx, sy = self.world_to_screen(ux, uy)
                if k == 0:
                    path.moveTo(sx, sy)
                else:
                    path.lineTo(sx, sy)
            p.drawPath(path)
            y += step

    def _draw_gw_ripples(self, p: QPainter, pal: dict[str, str]) -> None:
        if len(self.world.bodies) < 2:
            return
        b1, b2 = self.world.bodies[0], self.world.bodies[1]
        cx, cy = self.world_to_screen(0.0, 0.0)
        phi = math.atan2(b1.y - b2.y, b1.x - b2.x) if not self.world.gw_merged else 0.0
        amp_scale = 0.35 if self.world.gw_merged else min(1.4, 0.45 + self.world.gw_freq * 4.0)
        # Draw expanding quadrupole spiral wave crests h_+ ~ cos(2*(theta - phi) + k*r)
        for arm in (0.0, math.pi):
            path = QPainterPath()
            for k in range(1, 95):
                r_w = 2.2 + k * 0.24
                ang = phi + arm - r_w * max(0.28, self.world.gw_freq * 6.5) + self.world.time * 0.08
                sx, sy = self.world_to_screen(r_w * math.cos(ang), r_w * math.sin(ang))
                if k == 1:
                    path.moveTo(sx, sy)
                else:
                    path.lineTo(sx, sy)
            c_gw = QColor("#a855f7")
            c_gw.setAlpha(int(min(180, 95 * amp_scale)))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(c_gw, 2.2))
            p.drawPath(path)

    def _draw_hubble_sphere(self, p: QPainter, pal: dict[str, str]) -> None:
        h_abs = abs(self.world.hubble_h)
        if h_abs <= 1e-5:
            return
        r_h = self.world.c / h_abs
        cx, cy = self.world_to_screen(0.0, 0.0)
        r_px = r_h * self.zoom
        is_contracting = self.world.hubble_h < 0.0
        col = QColor("#60a5fa" if is_contracting else "#a855f7")
        col.setAlpha(155)
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.setPen(QPen(col, 1.8, Qt.PenStyle.DashLine))
        p.drawEllipse(QPointF(cx, cy), r_px, r_px)
        p.setPen(col)
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        if self.world.omega_m <= 1e-4 and self.world.omega_lambda > 0.5:
            lbl = f"de Sitter Horizon R_H = {r_h:.2f} Gpc"
        elif is_contracting:
            lbl = f"Contracting Sphere |c/H| = {r_h:.1f} Gpc (Blueshift)"
        else:
            lbl = f"Hubble Sphere R_H = {r_h:.1f} Gpc (v = c)"
        p.drawText(QPointF(cx + r_px * 0.65, cy - r_px * 0.65), lbl)

    def _draw_muon_atmosphere(self, p: QPainter, pal: dict[str, str], w: float) -> None:
        _, y_top = self.world_to_screen(0.0, 10.0)
        _, y_gnd = self.world_to_screen(0.0, 0.0)
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        c_top = QColor("#a855f7")
        c_top.setAlpha(170)
        p.setPen(QPen(c_top, 1.5, Qt.PenStyle.DashLine))
        p.drawLine(QPointF(0.0, y_top), QPointF(w, y_top))
        p.setPen(c_top)
        p.drawText(QPointF(18.0, y_top - 6.0), "Upper Atmosphere Creation Layer (h = 10.0 km)")

        c_gnd = QColor("#34d399")
        c_gnd.setAlpha(190)
        p.setPen(QPen(c_gnd, 2.0, Qt.PenStyle.SolidLine))
        p.drawLine(QPointF(0.0, y_gnd), QPointF(w, y_gnd))
        p.setPen(c_gnd)
        p.drawText(QPointF(18.0, y_gnd + 14.0), "Earth Sea-Level Muon Detector (h = 0.0 km)")

    def _draw_relativistic_springs(self, p: QPainter, pal: dict[str, str]) -> None:
        for b in self.world.bodies:
            if not b.alive or b.spring_k <= 0.0:
                continue
            ax, ay = self.world_to_screen(b.spring_ax, b.spring_ay)
            bx, by = self.world_to_screen(b.x, b.y)
            dx, dy = bx - ax, by - ay
            dist = math.hypot(dx, dy)
            if dist < 4.0:
                continue
            ux, uy = dx / dist, dy / dist
            nx, ny = -uy, ux
            coils = 12
            amp = 7.5
            path = QPainterPath()
            path.moveTo(ax, ay)
            for k in range(1, coils):
                t = k / coils
                side = amp if (k % 2 == 1) else -amp
                path.lineTo(ax + dx * t + nx * side, ay + dy * t + ny * side)
            path.lineTo(bx, by)
            col = QColor(b.color)
            col.setAlpha(195)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(col, 1.9))
            p.drawPath(path)
            p.setBrush(QColor(pal["static_fill"]))
            p.setPen(QPen(col, 1.8))
            p.drawRect(QRectF(ax - 5.0, ay - 9.0, 10.0, 18.0))

    def _draw_sr_magnetic_lattice(self, p: QPainter, pal: dict[str, str], w: float, h: float) -> None:
        col = QColor("#38d9f5" if self.world.magnetic_bz >= 0 else "#a855f7")
        col.setAlpha(90)
        p.setPen(QPen(col, 1.2))
        step = 56
        for sx in range(28, int(w), step):
            for sy in range(44, int(h) - 36, step):
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.drawEllipse(QPointF(sx, sy), 4.5, 4.5)
                if self.world.magnetic_bz >= 0:
                    p.setBrush(col)
                    p.drawEllipse(QPointF(sx, sy), 1.4, 1.4)
                else:
                    p.drawLine(QPointF(sx - 3, sy - 3), QPointF(sx + 3, sy + 3))
                    p.drawLine(QPointF(sx - 3, sy + 3), QPointF(sx + 3, sy - 3))

    def _draw_trails(self, p: QPainter) -> None:
        for b in self.world.bodies:
            if len(b.trail) < 2:
                continue
            pts = b.trail
            n = len(pts)
            base = QColor(b.color)
            chunks = 4
            for ch in range(chunks):
                i0 = (n * ch) // chunks
                i1 = min(n - 1, (n * (ch + 1)) // chunks)
                if i1 <= i0:
                    continue
                path = QPainterPath()
                path.moveTo(*self.world_to_screen(*pts[i0]))
                for k in range(i0 + 1, i1 + 1):
                    path.lineTo(*self.world_to_screen(*pts[k]))
                col = QColor(base)
                col.setAlpha(int(45 + 185 * ((ch + 1) / chunks)))
                style = Qt.PenStyle.DashLine if b.newtonian_only else Qt.PenStyle.SolidLine
                p.setPen(QPen(col, 2.0 if not b.newtonian_only else 1.5, style))
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.drawPath(path)

    def _draw_photons(self, p: QPainter, theme: str) -> None:
        is_dark = theme != "blueprint"
        for ph in self.world.photons:
            col_hex = (
                wavelength_to_hex(max(380.0, min(700.0, ph.obs_wavelength_nm)))
                if abs(ph.obs_wavelength_nm - ph.wavelength_nm) > 8.0
                else ph.color
            )
            col = QColor(col_hex)
            if len(ph.trail) >= 2:
                path = QPainterPath()
                path.moveTo(*self.world_to_screen(*ph.trail[0]))
                for pt in ph.trail[1:]:
                    path.lineTo(*self.world_to_screen(*pt))
                halo = QColor(col)
                halo.setAlpha(80 if is_dark else 50)
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.setPen(QPen(halo, 5.2, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
                p.drawPath(path)
                p.setPen(QPen(col, 2.0, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
                p.drawPath(path)
            if not ph.captured:
                sx, sy = self.world_to_screen(ph.x, ph.y)
                p.setBrush(QColor("#ffffff" if is_dark else col_hex))
                p.setPen(QPen(col, 1.5))
                p.drawEllipse(QPointF(sx, sy), 3.6, 3.6)

    def _draw_rel_body(self, p: QPainter, b: RelativisticBody, pal: dict[str, str], theme: str) -> None:
        sx, sy = self.world_to_screen(b.x, b.y)
        is_sel = self.selected_id == b.id
        is_dark = theme != "blueprint"

        # ---- 1. SCHWARZSCHILD / KERR SPINNING BLACK HOLE ----
        if b.role == "black_hole" and b.r_s > 0.0:
            is_kerr = abs(b.spin_a) > 1e-4
            if is_kerr:
                M = 0.5 * b.r_s
                a = b.spin_a * M
                r_plus = M + math.sqrt(max(1e-6, M * M - a * a))
                horizon_px = max(11.0, r_plus * self.zoom)
                ergo_px = max(horizon_px + 6.0, b.r_s * self.zoom)
            else:
                horizon_px = max(12.0, b.r_s * self.zoom)
                ergo_px = horizon_px

            # Outer accretion glow halo
            halo = QRadialGradient(sx, sy, ergo_px * 3.2)
            c1 = QColor("#a855f7" if is_kerr else "#f5a623")
            c1.setAlpha(140 if is_dark else 90)
            c2 = QColor("#38d9f5" if is_kerr else "#a855f7")
            c2.setAlpha(55 if is_dark else 35)
            c3 = QColor("#000000")
            c3.setAlpha(0)
            halo.setColorAt(0.24, c1)
            halo.setColorAt(0.56, c2)
            halo.setColorAt(1.0, c3)
            p.setBrush(halo)
            p.setPen(Qt.PenStyle.NoPen)
            p.drawEllipse(QPointF(sx, sy), ergo_px * 3.2, ergo_px * 3.2)

            if is_kerr:
                # Kerr 2M Ergosphere Region (Frame-Dragging Zone where g_tt > 0!)
                c_ergo_fill = QColor("#a855f7")
                c_ergo_fill.setAlpha(52 if is_dark else 36)
                c_ergo_rim = QColor("#c084fc")
                c_ergo_rim.setAlpha(210)
                p.setBrush(c_ergo_fill)
                p.setPen(QPen(c_ergo_rim, 1.8, Qt.PenStyle.DashLine))
                p.drawEllipse(QPointF(sx, sy), ergo_px, ergo_px)

                # Rotating frame-dragging spin arcs inside ergosphere
                p.setBrush(Qt.BrushStyle.NoBrush)
                c_swirl = QColor("#38d9f5")
                c_swirl.setAlpha(165)
                p.setPen(QPen(c_swirl, 1.5))
                r_arc = 0.5 * (horizon_px + ergo_px)
                phase_deg = (self.world.time * (32.0 if b.spin_a > 0 else -32.0)) % 360.0
                for off in (0.0, 120.0, 240.0):
                    p.drawArc(
                        QRectF(sx - r_arc, sy - r_arc, 2.0 * r_arc, 2.0 * r_arc),
                        int((phase_deg + off) * 16),
                        int(65 * 16),
                    )
                p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
                p.setPen(c_ergo_rim)
                p.drawText(QPointF(sx + ergo_px * 0.72, sy - ergo_px * 0.78), f"Ergosphere 2M (a*={b.spin_a:.2f})")
            elif self.world.physics_mode == "gr_schwarzschild":
                p.setBrush(Qt.BrushStyle.NoBrush)
                c_ph = QColor("#fde047")
                c_ph.setAlpha(135)
                p.setPen(QPen(c_ph, 1.3, Qt.PenStyle.DashLine))
                p.drawEllipse(QPointF(sx, sy), horizon_px * 1.5, horizon_px * 1.5)

                c_isco = QColor("#c084fc")
                c_isco.setAlpha(105)
                p.setPen(QPen(c_isco, 1.2, Qt.PenStyle.DotLine))
                p.drawEllipse(QPointF(sx, sy), horizon_px * 3.0, horizon_px * 3.0)

            # Pitch-black Event Horizon Core (r_+ for Kerr, r_s for Schwarzschild)
            p.setBrush(QColor("#020207"))
            p.setPen(QPen(QColor(pal["selection"] if is_sel else ("#c084fc" if is_kerr else "#f5a623")), 3.0 if is_sel else 2.2))
            p.drawEllipse(QPointF(sx, sy), horizon_px, horizon_px)
            return

        # ---- 2. GRAVITATIONAL / PROPER-TIME ATOMIC CLOCK ----
        if b.role == "clock":
            r_px = max(13.0, b.radius * self.zoom)
            p.setBrush(QColor(pal["static_fill"]))
            p.setPen(QPen(QColor(pal["selection"] if is_sel else b.color), 2.5 if is_sel else 2.0))
            p.drawEllipse(QPointF(sx, sy), r_px, r_px)
            # Animated proper-time hand!
            ang = -math.pi * 0.5 + b.proper_time * 1.2
            p.setPen(QPen(QColor(b.color), 2.0))
            p.drawLine(QPointF(sx, sy), QPointF(sx + math.cos(ang) * r_px * 0.72, sy + math.sin(ang) * r_px * 0.72))
            p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
            p.setPen(QColor(pal["text_main"]))
            p.drawText(QPointF(sx - 28.0, sy + r_px + 13.0), f"τ={b.proper_time:.2f}")
            return

        # ---- 3. LORENTZ-CONTRACTED RELATIVISTIC STARSHIP ----
        if b.role == "starship":
            spd = b.speed()
            heading = math.atan2(b.vy, b.vx) if spd > 1e-4 else 0.0
            contraction = 1.0 / max(1.0, b.gamma)
            L0 = max(24.0, b.radius * self.zoom * 1.4)
            L_eff = max(6.0, L0 * contraction)
            H_eff = L0 * 0.42

            p.save()
            p.translate(sx, sy)
            p.rotate(-math.degrees(heading))

            # Ghost rest-length dashed frame L0 so user visually sees Lorentz length contraction!
            c_g = QColor(pal["text_muted"])
            c_g.setAlpha(110)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(c_g, 1.2, Qt.PenStyle.DashLine))
            p.drawRect(QRectF(-L0 * 0.5, -H_eff * 0.65, L0, H_eff * 1.3))

            # Contracted fuselage polygon
            ship_poly = QPolygonF(
                [
                    QPointF(L_eff * 0.55, 0.0),
                    QPointF(-L_eff * 0.45, -H_eff * 0.5),
                    QPointF(-L_eff * 0.30, 0.0),
                    QPointF(-L_eff * 0.45, H_eff * 0.5),
                ]
            )
            p.setBrush(QColor(b.color))
            p.setPen(QPen(QColor(pal["selection"] if is_sel else pal["body_stroke"]), 2.2 if is_sel else 1.5))
            p.drawPolygon(ship_poly)
            p.restore()

            p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
            p.setPen(QColor(b.color))
            p.drawText(
                QPointF(sx - 44.0, sy - H_eff - 10.0),
                f"β={spd/self.world.c:.3f}c  γ={b.gamma:.2f}  τ={b.proper_time:.2f}",
            )
            return

        # ---- 4. GALAXY / STAR / ELECTRON / MUON / RELATIVISTIC PARTICLE ----
        r_px = max(5.5, b.radius * self.zoom)
        col = QColor(b.color)
        if b.role == "galaxy":
            if b.redshift_z > 0.01:
                lam_vis = min(700.0, 460.0 + b.redshift_z * 210.0)
                col = QColor(wavelength_to_hex(lam_vis))
            elif b.redshift_z < -0.01:
                # Big Crunch cosmological blueshift!
                lam_vis = max(395.0, 470.0 + b.redshift_z * 220.0)
                col = QColor(wavelength_to_hex(lam_vis))

        if b.decayed:
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(QColor("#fb7185"), 2.0))
            p.drawLine(QPointF(sx - 6.0, sy - 6.0), QPointF(sx + 6.0, sy + 6.0))
            p.drawLine(QPointF(sx - 6.0, sy + 6.0), QPointF(sx + 6.0, sy - 6.0))
            p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
            p.drawText(QPointF(sx + 10.0, sy + 4.0), f"DECAY y={b.y:.2f}km")
            return

        glow = QRadialGradient(sx, sy, r_px * 2.4)
        g1 = QColor(col)
        g1.setAlpha(105 if is_dark else 60)
        g2 = QColor(col)
        g2.setAlpha(0)
        glow.setColorAt(0.0, g1)
        glow.setColorAt(1.0, g2)
        p.setBrush(glow)
        p.setPen(Qt.PenStyle.NoPen)
        p.drawEllipse(QPointF(sx, sy), r_px * 2.4, r_px * 2.4)

        p.setBrush(col)
        p.setPen(QPen(QColor(pal["selection"] if is_sel else pal["body_stroke"]), 2.5 if is_sel else 1.4))
        p.drawEllipse(QPointF(sx, sy), r_px, r_px)

        if b.role == "electron":
            p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
            p.setPen(QColor("#020617"))
            p.drawText(QRectF(sx - r_px, sy - r_px, 2.0 * r_px, 2.0 * r_px), Qt.AlignmentFlag.AlignCenter, "e⁻")

    def _draw_rel_velocities(self, p: QPainter, pal: dict[str, str]) -> None:
        v_col = QColor(pal["vel_color"])
        for b in self.world.bodies:
            if not b.alive or b.fixed or b.captured or b.role == "black_hole":
                continue
            spd = b.speed()
            if spd < 0.02:
                continue
            x0, y0 = self.world_to_screen(b.x, b.y)
            scale = 34.0 / max(0.3, min(1.0, spd)) if b.role == "galaxy" else 46.0
            len_px = min(72.0, spd * scale)
            ux, uy = b.vx / spd, b.vy / spd
            x1, y1 = x0 + ux * len_px, y0 - uy * len_px
            p.setPen(QPen(v_col, 1.8))
            p.drawLine(QPointF(x0, y0), QPointF(x1, y1))

    def _draw_badges(self, p: QPainter, pal: dict[str, str], w: float) -> None:
        badges: list[tuple[str, str]] = [
            (f"RELATIVITY · c = 1 ({self.world.length_unit}, {self.world.time_unit})", "#f5a623")
        ]
        if self.world.physics_mode == "gr_schwarzschild":
            badges.append(("Schwarzschild ds² = -(1-r_s/r)dt² + dr²/(1-r_s/r)", "#c084fc"))
        elif self.world.physics_mode == "gr_kerr":
            bh = self.world.get_primary_black_hole()
            sa = bh.spin_a if bh else 0.95
            M = 0.5 * (bh.r_s if bh else 2.0)
            rp = M + math.sqrt(max(1e-6, M * M - (sa * M) ** 2))
            badges.append((f"Kerr Metric · a*={sa:.2f} · r₊={rp:.2f}M · Ergo=2.00M", "#c084fc"))
        elif self.world.physics_mode == "gr_binary_gw":
            badges.append(
                (f"2.5PN Peters-Mathews GW · f={self.world.gw_freq:.4f} · e={self.world.gw_eccentricity:.3f}", "#c084fc")
            )
        elif self.world.physics_mode == "cosmology_flrw":
            if self.world.omega_k < -0.01:
                tag = "FLRW Big Crunch (k=+1)"
                b_col = "#60a5fa" if self.world.hubble_h < 0 else "#fb7185"
            elif self.world.omega_m <= 1e-4 and self.world.omega_lambda > 0.5:
                tag = "de Sitter Inflation (q≡-1)"
                b_col = "#c084fc"
            else:
                tag = "FLRW ΛCDM"
                b_col = "#34d399"
            badges.append(
                (f"{tag}: a={self.world.scale_factor_a:.3f} · H={self.world.hubble_h:+.3f} · Ωm={self.world.omega_m:.2f} ΩΛ={self.world.omega_lambda:.2f}", b_col)
            )
        elif abs(self.world.magnetic_bz) > 1e-4:
            badges.append((f"SR Lorentz Boris · Bz = {self.world.magnetic_bz:+.2f}", "#38d9f5"))

        y_cur = 14.0
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        for txt, c_hex in badges:
            tw = p.fontMetrics().horizontalAdvance(txt) + 14.0
            rect = QRectF(w - 14.0 - tw, y_cur, tw, 20.0)
            p.setBrush(QColor(pal["hud_bg"]))
            p.setPen(QPen(QColor(c_hex), 1.0))
            p.drawRoundedRect(rect, 4.0, 4.0)
            p.setPen(QColor(c_hex))
            p.drawText(rect, Qt.AlignmentFlag.AlignCenter, txt)
            y_cur += 24.0
