"""Large-Scale Relativistic Spacetime Viewport & Relativistic Telemetry Oscilloscope (Native Qt 6 QPainter)."""

from __future__ import annotations

import math
from typing import Any, Callable

from PySide6.QtCore import QPointF, QRectF, Qt, Signal
from PySide6.QtGui import (
    QColor,
    QFont,
    QKeyEvent,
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
from ..relativity.world import RelativisticBody, RelativisticPhoton, RelativisticWorld
from .i18n import SettingsAndI18n
from .oscilloscope import _ScopeCanvas
from .theme import CANVAS_PALETTES


_LIGHT_ACCENTS = {
    "#f5a623": "#92400e",
    "#c084fc": "#6d28d9",
    "#38d9f5": "#0369a1",
    "#34d399": "#047857",
    "#fb7185": "#be123c",
    "#60a5fa": "#1d4ed8",
}


class RelativityOscilloscope(QFrame):
    """Floating 3-mode relativistic oscilloscope: 4-Energy/γ, GW Strain/Redshift, Proper Time τ vs t."""

    def __init__(self, i18n: SettingsAndI18n, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.setObjectName("scopeFrame")
        self.i18n = i18n
        self.mode: str = "dilation"  # 'dilation' | 'energy' | 'gw'
        self.max_samples: int = 240

        self._physics = ""
        self._last: dict[str, float] = {}
        self._ray_mode = False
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
        self._last = {}
        self.lbl_readout.clear()

    def set_mode(self, mode: str) -> None:
        self.mode = mode
        self.btn_dil.setChecked(mode == "dilation")
        self.btn_eng.setChecked(mode == "energy")
        self.btn_gw.setChecked(mode == "gw")
        self._refresh_legend()
        self._readout()
        self._redraw()

    def retranslate(self) -> None:
        L = self.i18n.L
        self.btn_dil.setText(L("光子", "Photon") if self._ray_mode else L("速度/时间", "Speed"))
        self.btn_eng.setText(L("能量", "Energy"))
        self.btn_gw.setText(L("宇宙学", "Cosmos") if self._physics == "cosmology_flrw" else L("引力波/红移", "GW / z"))
        self._refresh_legend()
        self._redraw()

    def _refresh_legend(self) -> None:
        L = self.i18n.L
        if self.mode == "dilation" and self._ray_mode:
            labels = ("λ / λ₀", "Eγ / mc²")
        elif self.mode == "dilation":
            labels = ("β = |v|/c", "dt/dτ" if self._physics.startswith("gr_") else "γ")
        elif self.mode == "energy":
            labels = (L("总能量 E", "Total E"), "E − Σm₀c²")
        elif self._physics == "cosmology_flrw":
            labels = (L("尺度因子 a(t)", "Scale a(t)"), "Hd/c")
        else:
            labels = (L("引力波 h+", "GW h+"), "z")
        self._colors = {
            "dilation": ("#f5a623", "#c084fc"),
            "energy": ("#f5a623", "#38d9f5"),
            "gw": ("#34d399" if self._physics == "cosmology_flrw" else "#c084fc", "#fb7185"),
        }[self.mode]
        if self.i18n.active_theme == "blueprint":
            self._colors = tuple(_LIGHT_ACCENTS[color] for color in self._colors)
        legend = zip(self._colors, labels)
        self.lbl_legend.setText(" &nbsp; ".join(f"<span style='color:{col}'>● {text}</span>" for col, text in legend))

    def push_sample(self, world: RelativisticWorld, selected_body: RelativisticBody | None,
                    photon: RelativisticPhoton | None = None) -> None:
        tel = world.compute_rel_telemetry(selected_body)
        physics = world.effective_physics_mode()
        if physics != self._physics:
            self._physics = physics
            cosmology = physics == "cosmology_flrw"
            self.btn_dil.setEnabled(not cosmology)
            self.btn_eng.setEnabled(not cosmology)
            self.retranslate()
            self.set_mode("gw" if cosmology or physics == "gr_binary_gw" else "dilation")
        if photon is None and world.photons and not any(b.role != "black_hole" and b.alive for b in world.bodies):
            photon = world.photons[0]
        if self._ray_mode != (photon is not None):
            self._ray_mode = photon is not None
            self.retranslate()
        if photon is not None:
            tel["wavelength"] = photon.obs_wavelength_nm
            tel["lambda_ratio"] = photon.obs_wavelength_nm / max(1e-12, photon.wavelength_nm)
            tel["photon_energy"] = photon.energy
            tel["target_z"] = tel["lambda_ratio"] - 1
        self._last = tel

        def push(buf: list[float], val: float) -> None:
            buf.append(val)
            if len(buf) > self.max_samples:
                del buf[: len(buf) - self.max_samples]

        push(self.buf_beta, tel["lambda_ratio"] if self._ray_mode else tel["target_beta"])
        push(self.buf_gamma, tel["photon_energy"] if self._ray_mode else tel["target_gamma"])
        push(self.buf_tau, tel["target_tau"])
        push(self.buf_t, world.time)
        push(self.buf_etot, tel["total_e"])
        push(self.buf_ek, tel["kinetic_e"])
        push(self.buf_gw, tel["gw_strain"])
        push(self.buf_a, tel["scale_a"])
        push(self.buf_z, tel["target_z"])

        self._readout()
        self._redraw()

    def _readout(self) -> None:
        if not self._last:
            return
        tel = self._last
        fmt = self.i18n.fmt
        if self.mode == "dilation" and self._ray_mode:
            self.lbl_readout.setText(f"λ={tel['wavelength']:.1f} nm")
        elif self.mode == "dilation":
            rate = "dt/dτ" if self._physics.startswith("gr_") else "γ"
            self.lbl_readout.setText(f"β={tel['target_beta']:.3f} · {rate}={tel['target_gamma']:.3g}")
        elif self.mode == "energy":
            self.lbl_readout.setText(f"E={fmt(tel['total_e'])} mc²")
        else:
            if self._physics == "cosmology_flrw":
                q = f"{tel['decel_q']:+.2g}" if tel["hubble_h"] else "—"
                self.lbl_readout.setText(f"a={tel['scale_a']:.3g} · q={q}")
            else:
                self.lbl_readout.setText(f"h+={tel['gw_strain']:+.3f} · f={tel['gw_freq']:.3f}")

    def _redraw(self) -> None:
        if self.mode == "dilation":
            first, second = self.buf_beta, self.buf_gamma
        elif self.mode == "energy":
            first, second = self.buf_etot, self.buf_ek
        else:
            first = self.buf_a if self._physics == "cosmology_flrw" else self.buf_gw
            second = self.buf_z
        gw = self.mode == "gw"
        self.canvas.set_data(
            [(first, self._colors[0], False), (second, self._colors[1], gw)],
            self.i18n.active_theme, zero_line=gw,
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
        push_undo_fn: Callable[[], None] | None = None,
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.world = world
        self.i18n = i18n
        self.is_running_fn = is_running_fn
        self.push_undo_fn = push_undo_fn

        self.setMouseTracking(True)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setMinimumSize(420, 320)

        self.cam_x: float = 0.0
        self.cam_y: float = 0.0
        self.zoom: float = 28.0  # px per relativistic length unit (r_s / ly / km / Gpc)

        self.tool: str = "select"
        self.selected_kind: str | None = None  # 'body' | 'photon' | None
        self.selected_id: int | None = None

        self._drag_mode: str | None = None
        self._drag_changed = False
        self._vector_handle = False
        self._vector_preview: tuple[float, float] | None = None
        self._press_px = (0.0, 0.0)
        self.auto_frame = True
        self._fit_zoom = self.zoom
        self._origin_shift = 0.0
        self._pan_sx = 0.0
        self._pan_sy = 0.0
        self._pan_cx = 0.0
        self._pan_cy = 0.0
        self._drag_start_w: tuple[float, float] = (0.0, 0.0)
        self._drag_curr_w: tuple[float, float] = (0.0, 0.0)
        self._drag_obj_orig: tuple[float, float] = (0.0, 0.0)
        self._drag_spring_orig: tuple[float, float] = (0.0, 0.0)
        self._drag_shift: bool = False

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
        self.hud_top.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.lbl_prompt.setWordWrap(True)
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

        self.warning = QLabel(self)
        self.warning.setObjectName("hudPill")
        self.warning.setStyleSheet("color:#fc9853; padding:4px 8px; background:#241b2a; border-radius:5px;")
        self.warning.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.warning.setWordWrap(True)
        self.warning.hide()
        self.scope = RelativityOscilloscope(self.i18n, self)
        self.retranslate()

    def _tool_prompt(self) -> str:
        L = self.i18n.L
        if self.is_running_fn():
            return L("运行中 · 点选查看实时数据 · 空格暂停 · Home 适应场景", "Live · Click to inspect · Space to pause · Home to fit")
        if self.tool == "select" and self.world.time:
            return L("已暂停 · 拖动或修改参数会将当前画面设为新初态", "Paused · Editing starts a new experiment at this frame")
        prompts = {
            "select": L("拖动移位 · I 调速度 · F 加外力 · 右键平移 · 滚轮缩放", "Drag to move · I velocity · F force · Right-drag to pan · Wheel to zoom"),
            "rel_velocity": L("拖动物体或选中后在空白处拖动设速度 · 光子只改方向 · Shift 锁轴 · 双击物体清零",
                              "Drag a body or drag anywhere after selecting it · Aim photons · Shift locks an axis · Double-click a body to stop"),
            "rel_force": L("拖动物体或选中后在空白处拖动设恒力 · Shift 锁轴 · Ctrl 微调 · 双击物体清零",
                           "Drag a body or drag anywhere after selecting it · Shift locks an axis · Ctrl for precision · Double-click to clear force"),
            "rel_bh": L("单击放置静止黑洞 · 拖动或 Shift 放置双星成员", "Click for a fixed black hole · Drag or Shift for a binary member"),
            "rel_kerr_bh": L("单击放置旋转黑洞 · 右侧可调自旋和半径", "Click for a Kerr black hole · Edit spin and radius on the right"),
            "rel_star": L("拖动设初速 · Shift 单击取圆轨道 · 拖动选顺逆方向", "Drag for velocity · Shift for a circular orbit · Drag for direction"),
            "rel_cluster": L("拖动发射 13 个星团质元 · 观察潮汐拉伸", "Drag to launch a 13-particle tidal cluster"),
            "rel_photon": L("拖动瞄准 · Shift 同时发射 5 束平行光", "Drag to aim · Shift for five parallel rays"),
            "rel_ship": L("拖动设巡航初速 · 狭义相对论下单击为匀加速", "Drag for cruise velocity · Click in SR for constant acceleration"),
            "rel_particle": L("拖动发射测试粒子 · 单黑洞场景中沿测地线运动，不参与碰撞", "Drag to launch a test particle · No collisions in single-hole models")
            if self.world.effective_physics_mode() in ("gr_schwarzschild", "gr_kerr")
            else L("拖动发射粒子 · 右侧可调碰撞模式和电荷", "Drag to launch · Set collision type and charge on the right"),
            "rel_electron": L("单击放置靶电子 · 在狭义相对论下用光子轰击", "Click to place a target electron · Shoot a photon in SR"),
            "rel_muon": L("单击向下发射 μ 子 · 拖动设定初速度", "Click to emit a downward muon · Drag for velocity"),
            "rel_spring": L("从锚点拖至振子释放位置", "Drag from the anchor to the release position"),
            "rel_clock": L("单击放置对照钟 · 静止钟须在静止极限外", "Click to place a clock outside the static limit"),
            "rel_galaxy": L("单击添加共动星系 · Shift 生成 12 个星系的圆环", "Click to add a galaxy · Shift for a ring of 12"),
        }
        return prompts.get(self.tool, prompts["select"])

    def refresh_warning(self, custom: str = "") -> None:
        self.lbl_prompt.setText(self._tool_prompt())
        L = self.i18n.L
        messages = {
            "kerr_newton": L("克尔场景不支持牛顿对照，请取消勾选或改用史瓦西模式。", "Disable Newtonian reference or use Schwarzschild mode."),
            "cosmo_limit": L("已到达宇宙学数值计算边界，仿真暂停。", "Cosmology integration limit reached. Simulation paused."),
            "single_bh": L("单黑洞场景需要一个固定黑洞。双星请放置两个动态黑洞并选自动模式。", "Use one fixed black hole, or two dynamic black holes in Auto mode."),
            "setup_binary": L("选中黑洞，点击右侧「设置双黑洞绕转初速」。若按钮不可用，请拉开间距。", "Select a black hole and click Set binary orbit. Move the pair apart if disabled."),
            "binary_only": L("双黑洞模式只计算两个动态黑洞。请移除其他对象或切换模式。", "Binary GW requires just two dynamic black holes."),
            "galaxies_only": L("宇宙学模式只计算共动星系。请分开搭建其他实验。", "FLRW evolves galaxies only. Keep other experiments separate."),
            "wrong_galaxy": L("星系需要宇宙学模式。请在右侧选择自动或 FLRW。", "Choose Auto or FLRW for galaxies."),
            "sr_only": L("单黑洞场景支持外力与推力。请关闭碰撞、衰变、弹簧或惯性折返后再运行。", "Use SR for collisions, decay, springs or inertial turnaround. Single-hole probes can use force and thrust."),
            "no_bh": L("狭义相对论不计算黑洞引力。请在右侧切换为自动模式。", "Select Auto to enable gravity around a black hole."),
            "static_limit": L("固定天体位于静止极限内。请将它移到 r > r_s。", "Move the stationary body outside the static limit (r > r_s)."),
        }
        self.warning.setText(custom or messages.get(self.world.scene_issue(), ""))
        self.warning.setVisible(bool(self.warning.text()))
        self._layout_overlays()

    def retranslate(self) -> None:
        self.btn_reset_view.setText(self.i18n.L("适应场景", "Fit scene"))
        self.btn_reset_view.setToolTip(self.i18n.L("Home 恢复自动取景，手动缩放或平移可固定镜头", "Home restores auto framing. Zoom or pan for a fixed camera."))
        self.scope.retranslate()
        self.refresh_warning()
        self.update()

    def set_tool(self, tid: str) -> None:
        if self._drag_changed:
            self._commit_drag()
        self.tool = tid
        self._drag_mode = None
        self._vector_preview = None
        self._reset_cursor()
        self.refresh_warning()
        self.update()

    def set_selection(self, bid: int | None, kind: str | None = None) -> None:
        if self._drag_mode in ("rel_velocity", "rel_force"):
            self._drag_mode = None
            self._vector_preview = None
        if bid is None:
            self.selected_kind = None
            self.selected_id = None
        else:
            self.selected_kind = kind or "body"
            self.selected_id = bid
        self.selection_changed.emit()
        self.update()

    def get_selected_body(self) -> RelativisticBody | None:
        if self.selected_kind != "body":
            return None
        return self.world.get_body_by_id(self.selected_id)

    def get_selected_photon(self) -> RelativisticPhoton | None:
        if self.selected_kind != "photon":
            return None
        return self.world.get_photon_by_id(self.selected_id)

    def reset_view(self) -> None:
        self.fit_scene()
        self.update()

    def fit_scene(self) -> None:
        self.auto_frame = True
        bodies = [b for b in self.world.bodies if b.alive]
        points = [(b.x, b.y, max(b.radius, b.r_s * 2.0)) for b in bodies]
        points.extend((ph.x, ph.y, 0.4) for ph in self.world.photons)
        for b in bodies:
            if b.spring_k:
                # Include the anchor and opposite turning point.
                points.append((2*b.spring_ax - b.x, 2*b.spring_ay - b.y, b.radius))
            if b.decay_tau0 and self.world.length_unit == "km":
                points.extend([(b.x, 0, 0.6), (b.x, 10, 0.6)])
            if b.turnaround_dist:
                points.append((*b.turnaround_origin, 0.5))
        self._origin_shift = 0.0
        if not points:
            self.cam_x, self.cam_y, self.zoom = 0.0, 0.0, 32.0
        else:
            min_x = min(x - r for x, y, r in points)
            max_x = max(x + r for x, y, r in points)
            min_y = min(y - r for x, y, r in points)
            max_y = max(y + r for x, y, r in points)
            self.cam_x = (min_x + max_x) / 2.0
            self.cam_y = (min_y + max_y) / 2.0
            mode = self.world.effective_physics_mode()
            bh = self.world.get_primary_black_hole()
            if bh and mode in ("gr_schwarzschild", "gr_kerr"):
                self.cam_x, self.cam_y = bh.x, bh.y
            elif mode == "cosmology_flrw":
                self.cam_x = self.cam_y = 0.0
            dx = max(self.cam_x - min_x, max_x - self.cam_x, 5.5)
            dy = max(self.cam_y - min_y, max_y - self.cam_y, 4.0)
            if mode == "cosmology_flrw":
                # Leave space to see expansion at constant scale before zooming out.
                dx, dy = max(12.0, dx), max(12.0, dy)
                if self.world.omega_lambda == 0.0 and self.world.omega_m > 1.0:
                    peak = self.world.omega_m / (self.world.omega_m - 1.0)
                    ratio = min(3.0, peak / self.world.scale_factor_a)
                    dx = dy = max(dx, dy, ratio * max(max_x, max_y, -min_x, -min_y))
            if bh and not self.world.photons:
                # A body placed at periapsis needs room to orbit on both axes.
                dy = dx = max(dx, dy)
                for b in bodies:
                    if b.newtonian_only:
                        r = math.hypot(b.x - bh.x, b.y - bh.y)
                        inv_a = 2 / r - 2 * b.speed()**2 / bh.r_s if r else 0
                        if inv_a > 0:
                            dy = dx = max(dx, min(2.5 * r, 2 / inv_a - r))
            # Fit inside the area above the scope on narrow windows. Keep
            # the transform symmetric for picking and for cursor-centred zoom.
            if self.i18n.settings.get("showOscilloscope", True):
                self._origin_shift = min(self.height() / 8.0, 78.0 if self.width() < 760 else 57.0)
            usable_h = max(150.0, self.height() - 148 - 2 * self._origin_shift)
            self.zoom = min(90.0, (self.width() - 80) / (2.3*dx), usable_h / (2.3*dy))
        self._fit_zoom = self.zoom
        self.keep_in_view()
        self.refresh_units()

    def refresh_units(self) -> None:
        self.lbl_zoom.setText(f"{self.zoom:.3g} px/{self.world.length_unit}")
        self.lbl_cursor.setText(f"X: 0.00 {self.world.length_unit}   Y: 0.00 {self.world.length_unit}")

    def keep_in_view(self) -> None:
        """Only widen the field when objects approach the edge. Manual navigation wins."""
        if not self.auto_frame or self._drag_mode:
            return
        limit = math.inf
        for obj in (*self.world.bodies, *self.world.photons):
            if obj.captured or (isinstance(obj, RelativisticBody) and not obj.alive):
                continue
            dx = max(1e-9, abs(obj.x - self.cam_x))
            dy = max(1e-9, abs(obj.y - self.cam_y))
            limit = min(limit, (self.width() / 2 - 54) / dx, (self.height() / 2 - 95 - self._origin_shift) / dy)
        # A soft transition keeps an expanding universe visibly expanding,
        # instead of locking all galaxies to the same pixels at the edge.
        if self.world.effective_physics_mode() == "cosmology_flrw":
            self.zoom = self._fit_zoom / (1.0 + (self._fit_zoom / limit)**4)**0.25
        elif limit < self.zoom:
            self.zoom = limit
        self.lbl_zoom.setText(f"{self.zoom:.3g} px/{self.world.length_unit}")

    def world_to_screen(self, wx: float, wy: float) -> tuple[float, float]:
        return (
            self.width() * 0.5 + (wx - self.cam_x) * self.zoom,
            self.height() * 0.5 - self._origin_shift - (wy - self.cam_y) * self.zoom,
        )

    def screen_to_world(self, sx: float, sy: float) -> tuple[float, float]:
        return (
            self.cam_x + (sx - self.width() * 0.5) / self.zoom,
            self.cam_y - (sy - self.height() * 0.5 + self._origin_shift) / self.zoom,
        )

    def resizeEvent(self, event: Any) -> None:
        super().resizeEvent(event)
        if self.auto_frame and self.world.time == 0.0:
            self.fit_scene()
        self._layout_overlays()

    def _layout_overlays(self) -> None:
        w, h = self.width(), self.height()
        top_w = min(w - 24, self.lbl_prompt.fontMetrics().horizontalAdvance(self.lbl_prompt.text()) + 26)
        top_h = max(25, self.lbl_prompt.heightForWidth(max(1, top_w - 22)) + 12)
        self.hud_top.setGeometry(12, 10, top_w, top_h)
        self.warning.setGeometry(12, 16 + top_h, w - 24, self.warning.heightForWidth(w - 24) + 4)
        self.hud_bottom.adjustSize()
        bw, bh = self.hud_bottom.sizeHint().width(), self.hud_bottom.sizeHint().height()
        self.hud_bottom.setGeometry(12, max(44, h - bh - 12), bw, bh)
        show_scope = bool(self.i18n.settings.get("showOscilloscope", True))
        self.scope.setVisible(show_scope)
        if show_scope:
            offset = bh + 8 if w < bw + self.scope.width() + 36 else 0
            self.scope.move(w - self.scope.width() - 12, max(44, h - self.scope.height() - 12 - offset))

    # ==================== MOUSE INTERACTION ====================

    def wheelEvent(self, event: QWheelEvent) -> None:
        d = event.angleDelta().y()
        if d == 0 or self._drag_mode:
            return
        pos = event.position()
        w0 = self.screen_to_world(pos.x(), pos.y())
        self.auto_frame = False
        self.zoom = max(1e-12, min(260.0, self.zoom * (1.13 if d > 0 else 1.0 / 1.13)))
        w1 = self.screen_to_world(pos.x(), pos.y())
        self.cam_x += w0[0] - w1[0]
        self.cam_y += w0[1] - w1[1]
        self.refresh_units()
        self.update()

    def _push_undo(self) -> None:
        if self.push_undo_fn is not None:
            self.push_undo_fn()

    def _reset_cursor(self) -> None:
        editing = self.tool in ("rel_velocity", "rel_force")
        self.setCursor(Qt.CursorShape.CrossCursor if editing else Qt.CursorShape.ArrowCursor)

    def _hit_entity(self, wx: float, wy: float) -> tuple[str | None, int | None]:
        tol = 14.0 / self.zoom
        nearest: tuple[str | None, int | None] = (None, None)
        best = math.inf
        for b in self.world.bodies:
            if b.alive and not b.captured:
                d = math.hypot(wx - b.x, wy - b.y)
                if d <= max(b.radius, tol) and d < best:
                    nearest, best = ("body", b.id), d
        for ray in self.world.photons:
            if not ray.captured:
                d = math.hypot(wx - ray.x, wy - ray.y)
                if d <= tol and d < best:
                    nearest, best = ("photon", ray.id), d
        return nearest

    def _can_force(self, b: RelativisticBody) -> bool:
        return b.can_apply_force() and self.world.effective_physics_mode() in (
            "sr_kinematics", "gr_schwarzschild", "gr_kerr"
        )

    def _force_per_pixel(self, b: RelativisticBody) -> float:
        # Scaling by rest mass makes a given gesture equally useful on a light
        # muon and on a starship. GR orbital accelerations need finer control.
        scale = 0.001 if self.world.effective_physics_mode() == "sr_kinematics" else 0.0001
        return scale * b.rest_mass * self.world.c

    def _force_handle_screen_pos(self, b: RelativisticBody, preview: tuple[float, float] | None = None) -> tuple[float, float] | None:
        fx, fy = preview or (b.force_x, b.force_y)
        force = math.hypot(fx, fy)
        if not force or not self._can_force(b):
            return None
        x, y = self.world_to_screen(b.x, b.y)
        length = self._handle_offset(b) + min(160.0, force / self._force_per_pixel(b))
        return x + length * fx / force, y - length * fy / force

    def _vector_issue(self, tool: str) -> str:
        L = self.i18n.L
        ray = self.get_selected_photon()
        if ray is not None:
            if ray.captured:
                return L("该光子已被捕获，请先回到初态。", "This photon was captured. Rewind first.")
            if tool == "rel_force":
                return L("光子不能施加恒力。按 I 拖动改变方向。", "Photons do not accept an applied force. Use I to aim.")
            return ""
        b = self.get_selected_body()
        if b is None:
            return L("先放置或选中一个可运动的对象，再拖动箭头。", "Place or select a moving body before drawing a vector.")
        if not b.alive or b.captured or b.decayed:
            return L("该对象已被捕获、并合或衰变，请先回到初态。", "The object was captured, merged or decayed. Rewind first.")
        if b.role == "galaxy":
            return L("共动星系随空间膨胀运动，请在「场景与参数」中调整宇宙学参数。", "Comoving galaxies follow expansion. Use Scene & physics to edit cosmology.")
        if b.fixed:
            return L("该对象已固定。请选中可运动的物体，或先在右侧取消固定。", "Choose a moving body or uncheck Fixed in Properties.")
        if tool == "rel_force" and not self._can_force(b):
            return L("恒力适用于狭义相对论粒子或单黑洞周围的测试天体。", "Apply force to a particle in SR or a probe around a single black hole.")
        return ""

    def _begin_vector(self, tool: str, handle: bool) -> None:
        issue = self._vector_issue(tool)
        self.refresh_warning(issue)
        if issue:
            return
        self._vector_handle = handle
        self._vector_preview = None
        self._drag_mode = tool
        self.setCursor(Qt.CursorShape.CrossCursor)

    def _preview_vector(self, event: QMouseEvent) -> tuple[float, float] | None:
        """Use screen displacements for both preview and commit, independent of zoom."""
        sx, sy = event.position().x(), event.position().y()
        if math.dist((sx, sy), self._press_px) < 4.0:
            return None
        b = self.get_selected_body()
        obj = b or self.get_selected_photon()
        if obj is None:
            return None
        x, y = self.world_to_screen(obj.x, obj.y) if self._vector_handle else self._press_px
        dx, dy = sx - x, y - sy
        if event.modifiers() & Qt.KeyboardModifier.ShiftModifier:
            if abs(dx) >= abs(dy):
                dy = 0.0
            else:
                dx = 0.0
        distance = math.hypot(dx, dy)
        if not b:
            return (dx / distance, dy / distance) if distance > 1e-6 else None
        length = max(0.0, distance - self._handle_offset(b)) if self._vector_handle else distance
        if event.modifiers() & Qt.KeyboardModifier.ControlModifier:
            length *= 0.1
        if self._drag_mode == "rel_force":
            scale = self._force_per_pixel(b)
            if self._vector_handle:
                scale = max(scale, math.hypot(b.force_x, b.force_y) / 160.0)
            magnitude = min(1000.0, length * scale)
        else:
            beta = length / (100.0 if self._vector_handle else 160.0)
            magnitude = min(5.0 if b.newtonian_only else 0.999, beta) * self.world.c
        scale = magnitude / max(distance, 1e-12)
        vx, vy = dx * scale, dy * scale
        if self._drag_mode == "rel_velocity" and not b.newtonian_only and b.role != "black_hole":
            return self.world.constrain_gr_velocity(b.x, b.y, vx, vy)
        return vx, vy

    def _commit_vector(self, tool: str, values: tuple[float, float]) -> None:
        b, ray = self.get_selected_body(), self.get_selected_photon()
        if self.is_running_fn() or self._vector_issue(tool):
            return
        if ray is not None:
            previous = ray.kx, ray.ky
        elif b is not None:
            previous = (b.force_x, b.force_y) if tool == "rel_force" else (b.vx, b.vy)
        else:
            return
        if math.dist(previous, values) < 1e-12:
            return
        self._push_undo()
        if ray is not None:
            ray.kx, ray.ky = values
            self.world.sync_gr_state_from_cartesian(ray)
        elif tool == "rel_force":
            b.force_x, b.force_y = values
        else:
            b.vx, b.vy = values
            if b.turnaround_dist:
                b.turnaround_origin = (b.x, b.y)
                b.turnaround_done = False
            self.world.sync_gr_state_from_cartesian(b)
        self._commit_drag()

    def _vel_handle_screen_pos(self, b: RelativisticBody, preview: tuple[float, float] | None = None) -> tuple[float, float] | None:
        if b.fixed or b.role == "galaxy" or not b.alive or b.captured or b.decayed:
            return None
        x0, y0 = self.world_to_screen(b.x, b.y)
        vx, vy = preview or (b.vx, b.vy)
        spd = math.hypot(vx, vy)
        ux, uy = (vx / spd, vy / spd) if spd else (1.0, 0.0)
        length = self._handle_offset(b) + 100.0 * spd / self.world.c
        return x0 + ux * length, y0 - uy * length

    def _handle_offset(self, b: RelativisticBody) -> float:
        return max(24.0, b.radius * self.zoom + 12.0)

    def _launch_velocity(self) -> tuple[float, float] | None:
        """One mapping for both the on-canvas preview and the released object."""
        x, y = self._drag_start_w
        dx, dy = self._drag_curr_w[0] - x, self._drag_curr_w[1] - y
        distance = math.hypot(dx, dy)
        pixels = distance * self.zoom
        if self.tool == "rel_star" and self._drag_shift:
            bh = self.world.get_primary_black_hole()
            clockwise = bool(bh and pixels >= 4 and (x - bh.x) * dy < (y - bh.y) * dx)
            return self.world.circular_orbit_velocity(x, y, clockwise)
        if pixels < 4:
            return (0.0, -0.995 * self.world.c) if self.tool == "rel_muon" else (0.0, 0.0)
        beta = min(0.55 if self.tool == "rel_bh" else 0.999, pixels / 160.0)
        factor = beta * self.world.c / distance
        if self.tool in ("rel_star", "rel_cluster", "rel_ship", "rel_particle"):
            return self.world.constrain_gr_velocity(x, y, dx * factor, dy * factor)
        return dx * factor, dy * factor

    def _commit_drag(self) -> None:
        self._drag_changed = False
        obj = self.get_selected_body()
        if obj and obj.role == "black_hole":
            self.world.sync_gr_state_from_cartesian(obj)
        self.world.capture_authored_state()
        self.selection_changed.emit()
        self.scene_modified.emit()

    def _photon_handle_screen_pos(self, ph: RelativisticPhoton) -> tuple[float, float]:
        x0, y0 = self.world_to_screen(ph.x, ph.y)
        length = 44.0 / max(1e-12, math.hypot(ph.kx, ph.ky))
        return (x0 + ph.kx * length, y0 - ph.ky * length)

    def _finish_body_spawn(self, b: RelativisticBody) -> None:
        if b.role == "galaxy":
            self.world.sync_cosmology()
        self.i18n.translate_world_entities(self.world)
        self.world.capture_authored_state()
        self.set_selection(b.id, "body")
        self.scene_modified.emit()

    def mousePressEvent(self, event: QMouseEvent) -> None:
        if self._drag_mode:
            return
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
        is_shift = bool(event.modifiers() & Qt.KeyboardModifier.ShiftModifier)
        self._drag_shift = is_shift
        self._press_px = (sx, sy)
        self._drag_changed = False
        if self.tool != "select" and self.is_running_fn():
            return

        if self.tool in ("select", "rel_velocity", "rel_force"):
            best_kind, best_id = self._hit_entity(wx, wy)
            if not self.is_running_fn() and (self.tool == "select" or best_id is None):
                body, ray = self.get_selected_body(), self.get_selected_photon()
                handles = {}
                if body:
                    handles["rel_velocity"] = self._vel_handle_screen_pos(body)
                    if self.tool == "rel_force" or self.i18n.settings.get("showForces", True):
                        handles["rel_force"] = self._force_handle_screen_pos(body)
                elif ray and not ray.captured:
                    handles["rel_velocity"] = self._photon_handle_screen_pos(ray)
                distances = [(math.dist((sx, sy), pt), mode) for mode, pt in handles.items()
                             if pt and self.tool in ("select", mode)]
                if distances and min(distances)[0] <= 12:
                    self._begin_vector(min(distances)[1], handle=True)
                    return
            if self.tool != "select":
                if best_id is not None and best_id != self.selected_id:
                    self.set_selection(best_id, best_kind)
                self._begin_vector(self.tool, handle=False)
                return
            self.set_selection(best_id, best_kind)
            if best_id is not None and not self.is_running_fn():
                self._drag_start_w = (wx, wy)
                self._drag_curr_w = (wx, wy)
                if best_kind == "body":
                    obj = self.world.get_body_by_id(best_id)
                    if obj is not None:
                        self._drag_mode = "move_body"
                        self._drag_obj_orig = (obj.x, obj.y)
                        self._drag_spring_orig = (obj.spring_ax, obj.spring_ay)
                elif best_kind == "photon":
                    ph_obj = self.world.get_photon_by_id(best_id)
                    if ph_obj is not None:
                        self._drag_mode = "move_photon"
                        self._drag_obj_orig = (ph_obj.x, ph_obj.y)
            return

        # Instant-place tools (click!)
        if self.tool == "rel_kerr_bh":
            self._push_undo()
            nb = self.world.add_body(
                {
                    "name": f"克尔旋转黑洞_{len(self.world.bodies) + 1}",
                    "role": "black_hole",
                    "fixed": True,
                    "x": wx,
                    "y": wy,
                    "r_s": 2.0,
                    "spin_a": 0.95,
                    "radius": 2.0,
                    "rest_mass": 1.0,
                    "color": "#a855f7",
                }
            )
            self._finish_body_spawn(nb)
            return

        if self.tool == "rel_clock":
            self._push_undo()
            nb = self.world.add_body(
                {
                    "name": f"引力原子钟_{len(self.world.bodies) + 1}",
                    "role": "clock",
                    "fixed": True,
                    "x": wx,
                    "y": wy,
                    "radius": 0.32,
                    "color": "#38d9f5",
                }
            )
            self._finish_body_spawn(nb)
            return

        if self.tool == "rel_electron":
            self._push_undo()
            nb = self.world.add_body(
                {
                    "name": f"自由散射电子_{len(self.world.bodies) + 1}",
                    "role": "electron",
                    "fixed": False,
                    "x": wx,
                    "y": wy,
                    "vx": 0.0,
                    "vy": 0.0,
                    "rest_mass": 1.0,
                    "radius": 0.34,
                    "color": "#38d9f5",
                }
            )
            self._finish_body_spawn(nb)
            return

        if self.tool == "rel_galaxy":
            self._push_undo()
            if not self.world.bodies and not self.world.photons:
                self.world.length_unit, self.world.time_unit = "Gpc", "Gyr"
            a_now = self.world.scale_factor_a
            if is_shift:
                r_ring = max(2.5, math.hypot(wx, wy))
                last_g = None
                for k in range(12):
                    ang = (k * math.tau) / 12.0
                    gx, gy = r_ring * math.cos(ang), r_ring * math.sin(ang)
                    last_g = self.world.add_body(
                        {
                            "name": f"共动星系_{len(self.world.bodies) + 1}",
                            "role": "galaxy",
                            "fixed": False,
                            "x": gx,
                            "y": gy,
                            "comoving_x": gx / a_now,
                            "comoving_y": gy / a_now,
                            "radius": 0.25,
                            "color": "#f5a623",
                        }
                    )
                if last_g is not None:
                    self._finish_body_spawn(last_g)
            else:
                nb = self.world.add_body(
                    {
                        "name": f"共动星系_{len(self.world.bodies) + 1}",
                        "role": "galaxy",
                        "fixed": False,
                        "x": wx,
                        "y": wy,
                        "comoving_x": wx / a_now,
                        "comoving_y": wy / a_now,
                        "radius": 0.28,
                        "color": "#60a5fa",
                    }
                )
                self._finish_body_spawn(nb)
            return

        # Drag-to-launch tools!
        if self.tool in ("rel_bh", "rel_star", "rel_cluster", "rel_photon", "rel_ship", "rel_particle", "rel_muon", "rel_spring"):
            self._drag_mode = f"spawn_{self.tool}"
            self._drag_start_w = (wx, wy)
            self._drag_curr_w = (wx, wy)
            self.update()

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:
        if (self.tool not in ("rel_velocity", "rel_force") or self.is_running_fn()
                or event.button() != Qt.MouseButton.LeftButton):
            super().mouseDoubleClickEvent(event)
            return
        pos = event.position()
        kind, oid = self._hit_entity(*self.screen_to_world(pos.x(), pos.y()))
        if oid is None:
            return
        self.set_selection(oid, kind)
        issue = self._vector_issue(self.tool)
        if kind == "photon" and not issue:
            issue = self.i18n.L("光子不能静止，请拖动改变方向。", "A photon cannot stop. Drag to aim.")
        self.refresh_warning(issue)
        if not issue:
            self._commit_vector(self.tool, (0.0, 0.0))

    def keyPressEvent(self, event: QKeyEvent) -> None:
        if event.key() == Qt.Key.Key_Escape and self._drag_mode in ("rel_velocity", "rel_force"):
            self._drag_mode = None
            self._vector_preview = None
            self._reset_cursor()
            self.update()
            return
        super().keyPressEvent(event)

    def mouseMoveEvent(self, event: QMouseEvent) -> None:
        sx, sy = event.position().x(), event.position().y()
        wx, wy = self.screen_to_world(sx, sy)
        u = self.world.length_unit
        p_dec = min(3, int(self.i18n.settings.get("precision", 3)))
        self.lbl_cursor.setText(f"X: {wx:.{p_dec}f} {u}   Y: {wy:.{p_dec}f} {u}")
        if self.hud_bottom.sizeHint().width() > self.hud_bottom.width():
            self._layout_overlays()
        if self._drag_mode == "pan":
            self.auto_frame = False
            self.cam_x = self._pan_cx - (sx - self._pan_sx) / self.zoom
            self.cam_y = self._pan_cy + (sy - self._pan_sy) / self.zoom
            self.update()
            return
        if not self._drag_mode:
            return
        if self._drag_mode in ("rel_velocity", "rel_force"):
            self._drag_curr_w = (wx, wy)
            self._vector_preview = self._preview_vector(event)
            self.update()
            return
        if self._drag_mode.startswith("spawn_"):
            self._drag_curr_w = (wx, wy)
            self.update()
            return
        # Selecting an object must never overwrite the initial state or consume undo.
        if not self._drag_changed:
            if math.dist(self._press_px, (sx, sy)) < 4.0:
                return
            self._push_undo()
            self._drag_changed = True
        self._apply_drag(wx, wy)

    def _apply_drag(self, wx: float, wy: float) -> None:
        if self._drag_mode == "move_body":
            b = self.get_selected_body()
            if b is not None:
                dx, dy = wx - self._drag_start_w[0], wy - self._drag_start_w[1]
                b.x = self._drag_obj_orig[0] + dx
                b.y = self._drag_obj_orig[1] + dy
                if b.spring_k > 0.0:
                    b.spring_ax = self._drag_spring_orig[0] + dx
                    b.spring_ay = self._drag_spring_orig[1] + dy
                if b.role == "galaxy":
                    a_now = self.world.scale_factor_a
                    b.comoving_x, b.comoving_y = b.x / a_now, b.y / a_now
                    self.world.sync_cosmology()
                if b.turnaround_dist:
                    b.turnaround_origin = (b.x, b.y)
                    b.turnaround_done = False
                b.trail = [(b.x, b.y)] if not b.fixed else []
                # Only the final source position should change the probes' initial data.
                if b.role != "black_hole":
                    self.world.sync_gr_state_from_cartesian(b)
                self.update()
        elif self._drag_mode == "move_photon":
            ph = self.get_selected_photon()
            if ph is not None:
                dx, dy = wx - self._drag_start_w[0], wy - self._drag_start_w[1]
                ph.x = self._drag_obj_orig[0] + dx
                ph.y = self._drag_obj_orig[1] + dy
                self.world.sync_gr_state_from_cartesian(ph)
                ph.trail = [(ph.x, ph.y)]
                self.update()

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:
        mode = self._drag_mode
        if not mode or (event.button() != Qt.MouseButton.LeftButton and mode != "pan"):
            return
        self._reset_cursor()
        if mode == "pan":
            self._drag_mode = None
            return
        # Qt can coalesce mouse moves. Always sample the actual release position.
        self.mouseMoveEvent(event)
        self._drag_mode = None
        if mode in ("rel_velocity", "rel_force"):
            values, self._vector_preview = self._vector_preview, None
            if values is not None:
                self._commit_vector(mode, values)
            self.update()
            return
        if not mode.startswith("spawn_"):
            if self._drag_changed:
                self._commit_drag()
            return

        x0, y0 = self._drag_start_w
        x1, y1 = self._drag_curr_w
        dx, dy = x1 - x0, y1 - y0
        drag_len = math.hypot(dx, dy)
        clicked = drag_len * self.zoom < 4.0
        is_shift = self._drag_shift
        velocity = self._launch_velocity()
        if velocity is None:
            self.refresh_warning(self.i18n.L(
                "该位置没有可用圆轨道。请先放置单个黑洞，再从更远处尝试。",
                "No circular orbit here. Place a single black hole and try farther away."
            ))
            self.update()
            return
        vx, vy = velocity
        self._push_undo()

        if mode == "spawn_rel_bh":
            is_dyn = is_shift or not clicked
            nb = self.world.add_body(
                {
                    "name": (f"双黑洞伴体_{len(self.world.bodies) + 1}" if is_dyn else f"史瓦西黑洞_{len(self.world.bodies) + 1}"),
                    "role": "black_hole",
                    "fixed": not is_dyn,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "r_s": 1.0,
                    "radius": 1.0,
                    "rest_mass": 0.5,
                    "color": "#a855f7" if (is_dyn and len(self.world.bodies) % 2 == 1) else "#f5a623",
                }
            )
            self._finish_body_spawn(nb)
        elif mode == "spawn_rel_photon":
            km = drag_len
            kx, ky = (dx / km, dy / km) if not clicked else (1.0, 0.0)
            nx, ny = -ky, kx
            offsets = (-2.4, -1.2, 0.0, 1.2, 2.4) if is_shift else (0.0,)
            last_ph = None
            for idx_r, off in enumerate(offsets):
                px, py = x0 + nx * off, y0 + ny * off
                last_ph = self.world.add_photon(
                    {
                        "name": f"{'透镜光束_' if is_shift else '光子_'}{len(self.world.photons) + 1}",
                        "x": px,
                        "y": py,
                        "kx": kx,
                        "ky": ky,
                        "energy": 1.0,
                        "wavelength_nm": 450.0 + (idx_r * 35.0 if is_shift else 60.0),
                        "color": "#fde047" if not is_shift else ("#38d9f5", "#60a5fa", "#fde047", "#f5a623", "#fb7185")[idx_r],
                    }
                )
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            if last_ph is not None:
                self.set_selection(last_ph.id, "photon")
            self.scene_modified.emit()
        elif mode == "spawn_rel_star":
            nb = self.world.add_body(
                {
                    "name": f"相对论天体_{len(self.world.bodies) + 1}",
                    "role": "star",
                    "fixed": False,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "rest_mass": 1.0,
                    "radius": 0.30,
                    "color": "#f5a623",
                }
            )
            self._finish_body_spawn(nb)
        elif mode == "spawn_rel_cluster":
            r_cl = 0.65
            core = self.world.add_body(
                {
                    "name": f"潮汐星团质元_{len(self.world.bodies) + 1}",
                    "role": "star",
                    "fixed": False,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "rest_mass": 1.0,
                    "radius": 0.16,
                    "color": "#fde047",
                    "max_trail": 450,
                }
            )
            for k in range(12):
                ang = (k * math.tau) / 12.0
                fx, fy = x0 + r_cl * math.cos(ang), y0 + r_cl * math.sin(ang)
                col = "#fb7185" if k % 3 == 0 else ("#38d9f5" if k % 3 == 1 else "#f5a623")
                self.world.add_body(
                    {
                        "name": f"潮汐星团质元_{len(self.world.bodies) + 1}",
                        "role": "particle",
                        "fixed": False,
                        "x": fx,
                        "y": fy,
                        "vx": vx,
                        "vy": vy,
                        "rest_mass": 0.1,
                        "radius": 0.12,
                        "color": col,
                        "max_trail": 400,
                    }
                )
            self._finish_body_spawn(core)
        elif mode == "spawn_rel_ship":
            # If clicked without dragging, default to a 1g Rindler starship; if dragged, cruise at drawn β!
            p_acc = 1.0 if clicked and self.world.effective_physics_mode() == "sr_kinematics" else 0.0
            nb = self.world.add_body(
                {
                    "name": f"光子星舰_{len(self.world.bodies) + 1}",
                    "role": "starship",
                    "fixed": False,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "proper_accel": p_acc,
                    "proper_accel_dir": (1.0, 0.0),
                    "rest_mass": 1.0,
                    "radius": 0.50,
                    "color": "#f5a623",
                }
            )
            self._finish_body_spawn(nb)
        elif mode == "spawn_rel_particle":
            nb = self.world.add_body(
                {
                    "name": f"高能对撞粒子_{len(self.world.bodies) + 1}",
                    "role": "particle",
                    "fixed": False,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "rest_mass": 1.0,
                    "radius": 0.36,
                    "collision_mode": "elastic" if self.world.effective_physics_mode() == "sr_kinematics" else "none",
                    "color": "#fb7185" if (len(self.world.bodies) % 2 == 1) else "#38d9f5",
                }
            )
            self._finish_body_spawn(nb)
        elif mode == "spawn_rel_muon":
            nb = self.world.add_body(
                {
                    "name": f"宇宙线μ子_{len(self.world.bodies) + 1}",
                    "role": "particle",
                    "fixed": False,
                    "x": x0,
                    "y": y0,
                    "vx": vx,
                    "vy": vy,
                    "rest_mass": 0.1057,
                    "decay_tau0": 0.66,
                    "radius": 0.26,
                    "color": "#34d399",
                }
            )
            self._finish_body_spawn(nb)
        elif mode == "spawn_rel_spring":
            bx, by = (x1, y1) if not clicked else (x0 + 3.0, y0)
            nb = self.world.add_body(
                {
                    "name": f"相对论弹簧振子_{len(self.world.bodies) + 1}",
                    "role": "particle",
                    "fixed": False,
                    "x": bx,
                    "y": by,
                    "vx": 0.0,
                    "vy": 0.0,
                    "rest_mass": 1.0,
                    "spring_k": 1.5,
                    "spring_ax": x0,
                    "spring_ay": y0,
                    "radius": 0.34,
                    "color": "#f5a623",
                }
            )
            self._finish_body_spawn(nb)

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

        eff_mode = self.world.effective_physics_mode()

        # 4. Gravitational-Wave Spiral Ripples (in binary inspiral mode)
        if eff_mode == "gr_binary_gw":
            self._draw_gw_ripples(p, pal)

        # 5. FLRW Hubble Sphere R_H = c / H(t)
        if eff_mode == "cosmology_flrw":
            self._draw_hubble_sphere(p, pal)

        # 6. SR Global Magnetic Field lattice, Atmospheric Muon Layers & Relativistic Springs
        if eff_mode == "sr_kinematics" and abs(self.world.magnetic_bz) > 1e-4:
            self._draw_sr_magnetic_lattice(p, pal, w, h)
        if self.world.length_unit == "km" and any(b.decay_tau0 > 0.0 for b in self.world.bodies):
            self._draw_muon_atmosphere(p, pal, w)
        if eff_mode == "sr_kinematics":
            self._draw_relativistic_springs(p, pal)

        # 7. Geodesic & Worldline Trails
        if self.i18n.settings.get("showTrails", True):
            self._draw_trails(p)

        # 8. Null-Geodesic Photons (luminous relativistic light rays)
        self._draw_photons(p, theme)

        # 9. Relativistic Bodies (Black Holes, Stars, Lorentz-Contracted Starships, Clocks, Galaxies)
        for b in self.world.bodies:
            if b.alive and not b.captured:
                self._draw_rel_body(p, b, pal, theme)

        # 10. Velocity Vectors & Interactive Selection Handles
        if self.i18n.settings.get("showVelocity", True):
            self._draw_rel_velocities(p, pal)
        if self.i18n.settings.get("showForces", True):
            self._draw_rel_forces(p, pal)
        if not self.is_running_fn() and self.tool in ("select", "rel_velocity", "rel_force"):
            self._draw_selection_handles(p, pal)

        # 11. Spawn drag preview (velocity vector / spring coil / lensing fan)
        if self._drag_mode and self._drag_mode.startswith("spawn_"):
            x0, y0 = self.world_to_screen(*self._drag_start_w)
            x1, y1 = self.world_to_screen(*self._drag_curr_w)
            velocity = self._launch_velocity()
            label = ""
            if self.tool == "rel_photon":
                angle = math.atan2(y0 - y1, x1 - x0)
                label = f"θ = {math.degrees(angle):+.1f}°"
                if self._drag_shift:
                    p.setPen(QPen(QColor(pal["selection"]), 1.3, Qt.PenStyle.DashLine))
                    for d in (-2.4, -1.2, 1.2, 2.4):
                        offset = QPointF(-math.sin(angle), -math.cos(angle)) * (d * self.zoom)
                        p.drawLine(QPointF(x0, y0) + offset, QPointF(x1, y1) + offset)
            elif self.tool == "rel_spring":
                label = f"Δr = {math.hypot(x1 - x0, y1 - y0) / self.zoom:.2f} {self.world.length_unit}"
            elif velocity is None:
                label = self.i18n.L("无可用圆轨道", "No circular orbit")
            else:
                vx, vy = velocity
                label = f"β = {math.hypot(vx, vy) / self.world.c:.3f}"
                if self.tool == "rel_star" and self._drag_shift:
                    bh = self.world.get_primary_black_hole()
                    if bh:
                        radius = math.dist(self._drag_start_w, (bh.x, bh.y)) * self.zoom
                        p.setPen(QPen(QColor(pal["selection"]), 1.3, Qt.PenStyle.DotLine))
                        p.setBrush(Qt.BrushStyle.NoBrush)
                        p.drawEllipse(QPointF(*self.world_to_screen(bh.x, bh.y)), radius, radius)
                        x1, y1 = x0 + 160 * vx / self.world.c, y0 - 160 * vy / self.world.c
            p.setPen(QPen(QColor(pal["selection"]), 2.0, Qt.PenStyle.DashLine))
            p.setFont(QFont("Segoe UI", 9, QFont.Weight.DemiBold))
            p.drawText(QPointF(min(w - 126, x1 + 10), max(52.0, y1 - 10)), label)
            p.drawLine(QPointF(x0, y0), QPointF(x1, y1))
            p.setBrush(QColor(pal["selection"]))
            p.drawEllipse(QPointF(x0, y0), 4.0, 4.0)
            p.drawEllipse(QPointF(x1, y1), 4.0, 4.0)

        # 11b. Empty Sandbox Hint when canvas has zero entities
        if not self.world.bodies and not self.world.photons and not self._drag_mode and self.tool == "select":
            p.setFont(QFont("Segoe UI", 12, QFont.Weight.DemiBold))
            c_h = QColor(pal["text_muted"])
            c_h.setAlpha(195)
            p.setPen(c_h)
            hint = self.i18n.L(
                "按 B 放置黑洞，再按 M 并按住 Shift 单击远处，建立圆轨道。\n也可以按 P 拖动发射粒子，或按 G 添加共动星系。",
                "Press B to place a black hole, then M and Shift-click farther away for a circular orbit.\nOr launch particles with P or place galaxies with G.",
            )
            p.drawText(QRectF(40.0, h * 0.44, w - 80.0, 60.0), Qt.AlignmentFlag.AlignCenter | Qt.TextFlag.TextWordWrap, hint)

        # 12. Scale bar & Active Spacetime Metric Badges
        self._draw_badges(p, pal, w)
        if self._vector_preview is not None:
            self._draw_vector_preview(p, pal)
        p.end()

    @staticmethod
    def _draw_arrow(p: QPainter, origin: tuple[float, float], tip: tuple[float, float],
                    color: QColor, handle: bool = False) -> None:
        start, end = QPointF(*origin), QPointF(*tip)
        length = math.dist(origin, tip)
        if length < 2:
            return
        along = (end - start) / length
        normal = QPointF(-along.y(), along.x())
        head = min(length, 13.0 if handle else 8.0)
        base = end - along * head
        p.setPen(QPen(color, 2.4 if handle else 1.7))
        p.drawLine(start, base)
        p.setBrush(color)
        p.setPen(Qt.PenStyle.NoPen)
        p.drawPolygon(QPolygonF([end, base + normal * (0.47 * head), base - normal * (0.47 * head)]))

    def _vector_label(self, p: QPainter, pal: dict[str, str], tip: tuple[float, float],
                      text: str, color: QColor, below: bool = False,
                      avoid: QRectF | None = None) -> QRectF:
        p.setFont(QFont("Consolas", 9, QFont.Weight.DemiBold))
        width = p.fontMetrics().horizontalAdvance(text) + 14
        height = p.fontMetrics().height() + 7
        obj = self.get_selected_body() or self.get_selected_photon()
        left = obj is not None and tip[0] < self.world_to_screen(obj.x, obj.y)[0] and tip[0] > width + 14
        x = tip[0] - width - 9 if left or tip[0] + width + 14 >= self.width() else tip[0] + 9
        y = tip[1] + 7 if below else tip[1] - height - 7
        rect = QRectF(max(5, min(self.width() - width - 5, x)), max(50, min(self.height() - height - 5, y)), width, height)
        if self.scope.isVisible() and rect.intersects(QRectF(self.scope.geometry())):
            rect.moveBottom(self.scope.y() - 5)
        if avoid is not None and rect.intersects(avoid.adjusted(-3, -3, 3, 3)):
            if avoid.top() > 55 + height:
                rect.moveBottom(avoid.top() - 5)
            else:
                rect.moveTop(avoid.bottom() + 5)
        p.setPen(QPen(color, 1))
        p.setBrush(QColor(pal["hud_bg"]))
        p.drawRoundedRect(rect, 4, 4)
        p.setPen(QColor(pal["text_main"]))
        p.drawText(rect, Qt.AlignmentFlag.AlignCenter, text)
        return rect

    def _draw_vector_preview(self, p: QPainter, pal: dict[str, str]) -> None:
        target = self.get_selected_body() or self.get_selected_photon()
        if target is None or self._vector_preview is None:
            return
        force = self._drag_mode == "rel_force"
        color = QColor(pal["force_color" if force else "vel_color"])
        x, y = self._vector_preview
        cursor = self.world_to_screen(*self._drag_curr_w)
        origin = self.world_to_screen(target.x, target.y)
        length = math.dist(self._press_px, cursor)
        if isinstance(target, RelativisticPhoton):
            label = f"θ = {math.degrees(math.atan2(y, x)):+.1f}°"
            tip = (origin[0] + 44 * x, origin[1] - 44 * y)
        elif force:
            label = f"F = {math.hypot(x, y):.5g}   Fx {x:+.5g}   Fy {y:+.5g}"
            tip = self._force_handle_screen_pos(target, self._vector_preview)
        else:
            vx, vy = x / self.world.c, y / self.world.c
            label = f"β = {math.hypot(vx, vy):.5g}   βx {vx:+.5g}   βy {vy:+.5g}"
            tip = self._vel_handle_screen_pos(target, self._vector_preview) if x or y else None
        if tip:
            self._draw_arrow(p, origin, tip, color, handle=True)
        if not self._vector_handle and length > 4.0:
            p.setPen(QPen(color, 1.3, Qt.PenStyle.DotLine))
            p.setBrush(color)
            p.drawEllipse(QPointF(*self._press_px), 2.4, 2.4)
            p.drawLine(QPointF(*self._press_px), QPointF(*cursor))
        self._vector_label(p, pal, cursor, label, color, below=cursor[1] < 135)

    def _draw_selection_handles(self, p: QPainter, pal: dict[str, str]) -> None:
        if self._vector_preview is not None:
            return
        sel_b = self.get_selected_body()
        if sel_b is not None:
            origin = self.world_to_screen(sel_b.x, sel_b.y)
            vh = self._vel_handle_screen_pos(sel_b)
            speed_label = None
            if vh is not None and self.tool != "rel_force":
                color = QColor(pal["vel_color"])
                if sel_b.speed():
                    self._draw_arrow(p, origin, vh, color, handle=True)
                else:
                    p.setPen(QPen(color, 1.5, Qt.PenStyle.DashLine))
                    p.drawLine(QPointF(*origin), QPointF(*vh))
                    p.setBrush(color)
                    p.drawEllipse(QPointF(*vh), 5, 5)
                speed_label = self._vector_label(p, pal, vh, f"β = {sel_b.speed()/self.world.c:.4g}", color)
            if self.tool == "rel_force" or (self.tool == "select" and self.i18n.settings.get("showForces", True)):
                fh = self._force_handle_screen_pos(sel_b)
                if fh:
                    color = QColor(pal["force_color"])
                    self._draw_arrow(p, origin, fh, color, handle=True)
                    self._vector_label(p, pal, fh, f"F = {math.hypot(sel_b.force_x, sel_b.force_y):.4g}",
                                       color, below=True, avoid=speed_label)
        sel_ph = self.get_selected_photon()
        if sel_ph is not None and not sel_ph.captured and self.tool != "rel_force":
            x0, y0 = self.world_to_screen(sel_ph.x, sel_ph.y)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(QColor(pal["selection"]), 2.0))
            p.drawEllipse(QPointF(x0, y0), 9.0, 9.0)
            self._draw_arrow(p, (x0, y0), self._photon_handle_screen_pos(sel_ph), QColor(pal["selection"]), handle=True)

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
        raw = 72.0 / max(1e-12, self.zoom)
        exp10 = 10.0 ** math.floor(math.log10(max(1e-6, raw)))
        step = exp10
        for m in (1.0, 2.0, 5.0, 10.0):
            if m * exp10 >= raw:
                step = m * exp10
                break
        if self.world.effective_physics_mode() == "cosmology_flrw":
            step = max(step / 5.0, 4.0 * self.world.scale_factor_a)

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
        bhs = [b for b in self.world.bodies if b.alive and b.role == "black_hole" and not b.fixed]
        if len(bhs) < 2:
            return
        b1, b2 = bhs[0], bhs[1]
        m1, m2 = b1.rest_mass, b2.rest_mass
        M = m1 + m2
        cmx, cmy = (m1 * b1.x + m2 * b2.x) / M, (m1 * b1.y + m2 * b2.y) / M
        phi = math.atan2(b1.y - b2.y, b1.x - b2.x) if not self.world.gw_merged else 0.0
        amp_scale = 0.35 if self.world.gw_merged else min(1.4, 0.45 + self.world.gw_freq * 4.0)
        for arm in (0.0, math.pi):
            path = QPainterPath()
            for k in range(1, 95):
                r_w = 2.2 + k * 0.24
                ang = phi + arm - r_w * max(0.28, self.world.gw_freq * 6.5) + self.world.time * 0.08
                sx, sy = self.world_to_screen(cmx + r_w * math.cos(ang), cmy + r_w * math.sin(ang))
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
        r_h = self.world.cosmology_c / h_abs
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
            lbl = f"de Sitter Horizon R_H = {r_h:.2f} {self.world.length_unit}"
        elif is_contracting:
            lbl = f"Contracting Sphere |c/H| = {r_h:.1f} {self.world.length_unit} (Blueshift)"
        else:
            lbl = f"Hubble Sphere R_H = {r_h:.1f} {self.world.length_unit} (v = c)"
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
        p.drawText(QPointF(18.0, y_top - 6.0), self.i18n.L("高空产生层 (h = 10 km)", "Upper atmosphere (h = 10 km)"))

        c_gnd = QColor("#34d399")
        c_gnd.setAlpha(190)
        p.setPen(QPen(c_gnd, 2.0, Qt.PenStyle.SolidLine))
        p.drawLine(QPointF(0.0, y_gnd), QPointF(w, y_gnd))
        p.setPen(c_gnd)
        p.drawText(QPointF(18.0, y_gnd + 14.0), self.i18n.L("海平面探测器 (h = 0 km)", "Sea-level detector (h = 0 km)"))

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
            if self.i18n.settings.get("showTrails", True) and len(ph.trail) >= 2:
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
        is_sel = (self.selected_kind == "body" and self.selected_id == b.id)
        is_dark = theme != "blueprint"

        # ---- 1. SCHWARZSCHILD / KERR SPINNING BLACK HOLE ----
        if b.role == "black_hole" and b.r_s > 0.0:
            is_kerr = self.world.effective_physics_mode() == "gr_kerr" and abs(b.spin_a) > 1e-4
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
                p.drawText(QPointF(sx + ergo_px * 0.72, sy - ergo_px * 0.78), self.i18n.L("能层", "Ergosphere") + f" 2M (a*={b.spin_a:.2f})")
            elif self.world.effective_physics_mode() == "gr_schwarzschild":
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
            is_sr = self.world.effective_physics_mode() == "sr_kinematics"
            contraction = 1.0 / max(1.0, b.gamma) if is_sr else 1.0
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
                f"β={spd/self.world.c:.3f}  {'γ' if is_sr else 'dt/dτ'}={b.gamma:.2f}  τ={b.proper_time:.2f}",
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
            p.drawText(QPointF(sx + 10.0, sy + 4.0), self.i18n.L("衰变", "Decay") + f" y={b.y:.2f} {self.world.length_unit}")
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
            if (not b.alive or b.fixed or b.captured or b.decayed
                    or (b is self.get_selected_body() and self.tool in ("select", "rel_velocity") and not self.is_running_fn() and b.role != "galaxy")):
                continue
            spd = b.speed()
            if spd < 0.02:
                continue
            x0, y0 = self.world_to_screen(b.x, b.y)
            scale = 34.0 / max(0.3, min(1.0, spd)) if b.role == "galaxy" else 46.0
            len_px = min(72.0, spd * scale)
            ux, uy = b.vx / spd, b.vy / spd
            x1, y1 = x0 + ux * len_px, y0 - uy * len_px
            self._draw_arrow(p, (x0, y0), (x1, y1), v_col)

    def _draw_rel_forces(self, p: QPainter, pal: dict[str, str]) -> None:
        color = QColor(pal["force_color"])
        selected = self.get_selected_body() if self.tool in ("select", "rel_force") and not self.is_running_fn() else None
        for b in self.world.bodies:
            if b is selected or not (b.force_x or b.force_y):
                continue
            tip = self._force_handle_screen_pos(b)
            if tip is not None:
                self._draw_arrow(p, self.world_to_screen(b.x, b.y), tip, color)

    def _draw_badges(self, p: QPainter, pal: dict[str, str], w: float) -> None:
        eff_mode = self.world.effective_physics_mode()
        auto_tag = " [AUTO]" if self.world.physics_mode == "auto" else ""
        c_value = self.world.cosmology_c if eff_mode == "cosmology_flrw" else self.world.c
        badges: list[tuple[str, str]] = [
            (f"RELATIVITY{auto_tag} · c = {c_value:.4g} ({self.world.length_unit}, {self.world.time_unit})", "#f5a623")
        ]
        if eff_mode == "gr_schwarzschild":
            badges.append(("Schwarzschild · photon sphere 1.5 r_s · ISCO 3 r_s", "#c084fc"))
        elif eff_mode == "gr_kerr":
            bh = self.world.get_primary_black_hole()
            sa = bh.spin_a if bh else 0.95
            M = 0.5 * (bh.r_s if bh else 2.0)
            rp = M + math.sqrt(max(1e-6, M * M - (sa * M) ** 2))
            badges.append((f"Kerr Metric · a*={sa:.2f} · r₊={rp/M:.2f}M · Ergo=2.00M", "#c084fc"))
        elif eff_mode == "gr_binary_gw":
            badges.append(
                (f"2.5PN Peters-Mathews GW · f={self.world.gw_freq:.4f} · e={self.world.gw_eccentricity:.3f}", "#c084fc")
            )
        elif eff_mode == "cosmology_flrw":
            if self.world.omega_k < -0.01:
                tag = "FLRW (k=+1)"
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
        elif abs(self.world.magnetic_bz) > 1e-4 or abs(self.world.electric_x) > 1e-4 or abs(self.world.electric_y) > 1e-4:
            badges.append((f"SR Lorentz Boris · Bz={self.world.magnetic_bz:+.2f} Ex={self.world.electric_x:+.2f}", "#38d9f5"))

        y_cur = 14.0
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        widest = max(p.fontMetrics().horizontalAdvance(t) for t, _ in badges)
        if self.hud_top.geometry().right() + widest + 42 > w:
            y_cur = self.hud_top.geometry().bottom() + 6
        if not self.warning.isHidden():
            y_cur = self.warning.geometry().bottom() + 6
        for txt, c_hex in badges:
            if self.i18n.active_theme == "blueprint":
                c_hex = _LIGHT_ACCENTS.get(c_hex, c_hex)
            tw = p.fontMetrics().horizontalAdvance(txt) + 14.0
            rect = QRectF(w - 14.0 - tw, y_cur, tw, 20.0)
            p.setBrush(QColor(pal["hud_bg"]))
            p.setPen(QPen(QColor(c_hex), 1.0))
            p.drawRoundedRect(rect, 4.0, 4.0)
            p.setPen(QColor(c_hex))
            p.drawText(rect, Qt.AlignmentFlag.AlignCenter, txt)
            y_cur += 24.0
