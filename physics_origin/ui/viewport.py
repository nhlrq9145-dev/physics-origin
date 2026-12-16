"""Native Qt 6 QPainter 2D CAD & Physics Viewport with 17 Interactive Tools & NumPy Wave Field."""

from __future__ import annotations

import math
from typing import Any, Callable

import numpy as np
from PySide6.QtCore import QPointF, QRectF, Qt, Signal
from PySide6.QtGui import (
    QBrush,
    QColor,
    QFont,
    QImage,
    QLinearGradient,
    QMouseEvent,
    QPainter,
    QPainterPath,
    QPen,
    QPolygonF,
    QRadialGradient,
    QWheelEvent,
)
from PySide6.QtWidgets import QFrame, QHBoxLayout, QLabel, QPushButton, QWidget

from ..core.body import RigidBody
from ..core.constraints import (
    DistanceJoint,
    PinJoint,
    PrismaticJoint,
    PulleyJoint,
    SpringJoint,
    WeldJoint,
)
from ..core.fields import FieldZone
from ..core.optics import RaySource, get_lens_spec, trace_world_rays, wavelength_to_hex
from ..core.world import PhysicsWorld
from .i18n import SettingsAndI18n
from .oscilloscope import TelemetryOscilloscope
from .theme import CANVAS_PALETTES


class PhysicsViewport(QWidget):
    """Hardware-accelerated Qt 6 2D CAD & Classical Physics Interactive Canvas."""

    selection_changed = Signal()
    scene_modified = Signal()

    def __init__(
        self,
        world: PhysicsWorld,
        i18n: SettingsAndI18n,
        is_running_fn: Callable[[], bool],
        push_undo_fn: Callable[[], None],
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

        # Camera state (world meters -> screen pixels; +Y points UP)
        self.cam_x: float = 0.0
        self.cam_y: float = 2.2
        self.zoom: float = 72.0  # px per meter

        # Active CAD tool & selection
        self.tool: str = "select"
        self.selected_kind: str | None = None  # 'body' | 'field' | 'optics' | 'constraint'
        self.selected_id: int | None = None

        # Pointer interaction state
        self._drag_mode: str | None = None
        self._pan_start_sx: float = 0.0
        self._pan_start_sy: float = 0.0
        self._pan_cam_x: float = 0.0
        self._pan_cam_y: float = 0.0

        self._drag_start_w: tuple[float, float] = (0.0, 0.0)
        self._drag_curr_w: tuple[float, float] = (0.0, 0.0)
        self._drag_obj_orig: tuple[float, float, float] = (0.0, 0.0, 0.0)
        self._drag_offset: tuple[float, float] = (0.0, 0.0)
        self._drag_body_id: int | None = None
        self._drag_local_a: tuple[float, float] = (0.0, 0.0)
        self._pulley_stage: int = 0
        self._pulley_a: tuple[int | None, tuple[float, float], tuple[float, float]] | None = None
        self._pulley_pivot: tuple[float, float] | None = None
        self._cursor_w: tuple[float, float] = (0.0, 0.0)
        self._tug_target_w: tuple[float, float] | None = None
        self._tug_body_id: int | None = None

        # Preallocated buffer for fast NumPy 2D interference map
        self._wave_buf: np.ndarray | None = None

        # Floating Top Tool Prompt HUD
        self.hud_top = QFrame(self)
        self.hud_top.setObjectName("hudPill")
        top_lay = QHBoxLayout(self.hud_top)
        top_lay.setContentsMargins(10, 4, 10, 4)
        self.lbl_prompt = QLabel()
        self.lbl_prompt.setObjectName("mutedLabel")
        top_lay.addWidget(self.lbl_prompt)

        # Floating Bottom-Left Cursor / Scale / Reset View HUD
        self.hud_bottom = QFrame(self)
        self.hud_bottom.setObjectName("hudPill")
        bot_lay = QHBoxLayout(self.hud_bottom)
        bot_lay.setContentsMargins(10, 3, 6, 3)
        bot_lay.setSpacing(10)
        self.lbl_cursor = QLabel("X: 0.00 m  Y: 0.00 m")
        self.lbl_cursor.setObjectName("telemetryReadout")
        self.lbl_zoom = QLabel("72 px/m")
        self.lbl_zoom.setObjectName("mutedLabel")
        self.btn_reset_view = QPushButton()
        self.btn_reset_view.setFixedHeight(22)
        self.btn_reset_view.setStyleSheet("padding: 1px 8px; font-size: 11px;")
        self.btn_reset_view.clicked.connect(self.reset_view)
        bot_lay.addWidget(self.lbl_cursor)
        bot_lay.addWidget(self.lbl_zoom)
        bot_lay.addWidget(self.btn_reset_view)

        # Floating Bottom-Right Telemetry Oscilloscope
        self.scope = TelemetryOscilloscope(self.i18n, self)

        self.retranslate()

    def retranslate(self) -> None:
        self.lbl_prompt.setText(self.i18n.tool_prompt(self.tool))
        self.btn_reset_view.setText(self.i18n.L("归中视角", "Reset View"))
        self.scope.retranslate()
        self._layout_overlays()
        self.update()

    def set_tool(self, tool_id: str) -> None:
        self.tool = tool_id
        self._drag_mode = None
        self._pulley_stage = 0
        self._pulley_a = None
        self._pulley_pivot = None
        self.lbl_prompt.setText(self.i18n.tool_prompt(tool_id))
        self._layout_overlays()
        self.update()

    def set_selection(self, kind: str | None, obj_id: int | None) -> None:
        self.selected_kind = kind
        self.selected_id = obj_id
        self.selection_changed.emit()
        self.update()

    def get_selected_body(self) -> RigidBody | None:
        if self.selected_kind == "body" and self.selected_id is not None:
            return self.world.get_body_by_id(self.selected_id)
        return None

    def reset_view(self) -> None:
        self.fit_scene()
        self.update()

    def fit_scene(self) -> None:
        """Auto-frame all bodies, fields, and ray sources comfortably in viewport."""
        min_x, max_x = math.inf, -math.inf
        min_y, max_y = math.inf, -math.inf

        for b in self.world.bodies:
            if b.type == "static" and (b.width > 16.0 or b.height > 16.0):
                # Do not let a giant floor over-zoom the camera out
                min_y = min(min_y, b.aabb_min_y)
                max_y = max(max_y, b.aabb_max_y)
                continue
            min_x = min(min_x, b.aabb_min_x)
            max_x = max(max_x, b.aabb_max_x)
            min_y = min(min_y, b.aabb_min_y)
            max_y = max(max_y, b.aabb_max_y)

        for fz in self.world.fields:
            if fz.shape == "circle":
                min_x = min(min_x, fz.x - fz.radius)
                max_x = max(max_x, fz.x + fz.radius)
                min_y = min(min_y, fz.y - fz.radius)
                max_y = max(max_y, fz.y + fz.radius)
            else:
                min_x = min(min_x, fz.x - fz.width * 0.5)
                max_x = max(max_x, fz.x + fz.width * 0.5)
                min_y = min(min_y, fz.y - fz.height * 0.5)
                max_y = max(max_y, fz.y + fz.height * 0.5)

        for rs in self.world.ray_sources:
            min_x = min(min_x, rs.x - 0.8)
            max_x = max(max_x, rs.x + 0.8)
            min_y = min(min_y, rs.y - 0.8)
            max_y = max(max_y, rs.y + 0.8)

        if not math.isfinite(min_x) or not math.isfinite(min_y):
            self.cam_x, self.cam_y, self.zoom = 0.0, 2.2, 72.0
        else:
            span_x = max(6.0, max_x - min_x)
            span_y = max(4.5, max_y - min_y)
            self.cam_x = 0.5 * (min_x + max_x)
            self.cam_y = 0.5 * (min_y + max_y)
            vw = max(320.0, float(self.width()) - 60.0)
            vh = max(240.0, float(self.height()) - 90.0)
            zx = vw / (span_x * 1.24)
            zy = vh / (span_y * 1.28)
            self.zoom = max(28.0, min(110.0, min(zx, zy)))
        self._update_zoom_label()

    def _update_zoom_label(self) -> None:
        self.lbl_zoom.setText(f"{round(self.zoom)} px/m")
        if self.hud_bottom.sizeHint().width() > self.hud_bottom.width():
            self._layout_overlays()

    def world_to_screen(self, wx: float, wy: float) -> tuple[float, float]:
        sx = self.width() * 0.5 + (wx - self.cam_x) * self.zoom
        sy = self.height() * 0.5 - (wy - self.cam_y) * self.zoom
        return (sx, sy)

    def screen_to_world(self, sx: float, sy: float) -> tuple[float, float]:
        wx = self.cam_x + (sx - self.width() * 0.5) / self.zoom
        wy = self.cam_y - (sy - self.height() * 0.5) / self.zoom
        return (wx, wy)

    def _grid_step(self) -> float:
        target_px = 64.0
        raw = target_px / max(1.0, self.zoom)
        exp10 = 10.0 ** math.floor(math.log10(max(1e-6, raw)))
        for m in (1.0, 2.0, 5.0, 10.0):
            if m * exp10 >= raw:
                return m * exp10
        return 1.0

    def snap_world(self, wx: float, wy: float, alt_held: bool = False) -> tuple[float, float]:
        snap = bool(self.i18n.settings.get("snapToGrid", True))
        if alt_held:
            snap = not snap
        if not snap:
            return (wx, wy)
        step = self._grid_step() * 0.25
        return (round(wx / step) * step, round(wy / step) * step)

    def resizeEvent(self, event: Any) -> None:
        super().resizeEvent(event)
        self._layout_overlays()

    def _layout_overlays(self) -> None:
        w = self.width()
        h = self.height()
        self.hud_top.adjustSize()
        top_w = min(max(240, self.hud_top.sizeHint().width()), max(240, w - 24))
        self.hud_top.setGeometry(12, 10, top_w, self.hud_top.sizeHint().height())

        self.hud_bottom.adjustSize()
        bw = self.hud_bottom.sizeHint().width()
        bh = self.hud_bottom.sizeHint().height()
        self.hud_bottom.setGeometry(12, max(44, h - bh - 12), bw, bh)

        show_scope = bool(self.i18n.settings.get("showOscilloscope", True))
        self.scope.setVisible(show_scope)
        if show_scope:
            sw, sh = self.scope.width(), self.scope.height()
            # Keep the reset button reachable when the two panels no longer fit side by side.
            offset = bh + 8 if w < bw + sw + 36 else 0
            self.scope.move(max(12, w - sw - 12), max(44, h - sh - 12 - offset))

    # ==================== LIVE SIMULATION TUG ====================

    def apply_live_tug(self) -> None:
        """Gently pull grabbed dynamic body toward cursor while simulation is running."""
        if self._tug_body_id is None or self._tug_target_w is None:
            return
        b = self.world.get_body_by_id(self._tug_body_id)
        if b is None or b.type != "dynamic":
            return
        tx, ty = self._tug_target_w
        dx = tx - b.x
        dy = ty - b.y
        b.vx = b.vx * 0.85 + dx * 6.0
        b.vy = b.vy * 0.85 + dy * 6.0

    # ==================== HIT TESTING ====================

    def _hit_body(self, wx: float, wy: float) -> RigidBody | None:
        pad = 10.0 / max(10.0, self.zoom)
        # Dynamic bodies first, then static
        for pass_dyn in (True, False):
            for b in reversed(self.world.bodies):
                if (b.type == "dynamic") != pass_dyn:
                    continue
                if b.contains_point(wx, wy, pad=pad if b.shape == "particle" else 0.04):
                    return b
        return None

    def _hit_ray_source(self, wx: float, wy: float) -> RaySource | None:
        pad = 12.0 / max(10.0, self.zoom)
        for rs in reversed(self.world.ray_sources):
            if rs.contains_point(wx, wy, pad=pad):
                return rs
        return None

    def _hit_field(self, wx: float, wy: float) -> FieldZone | None:
        for fz in reversed(self.world.fields):
            if fz.contains_point(wx, wy):
                return fz
        return None

    def _hit_constraint(self, wx: float, wy: float) -> Any | None:
        tol = 14.0 / max(10.0, self.zoom)
        for c in reversed(self.world.constraints):
            anc = c.get_world_anchors(self.world)
            pa = anc.get("pA")
            pb = anc.get("pB")
            if pa and math.hypot(wx - pa[0], wy - pa[1]) <= tol:
                return c
            if pb and math.hypot(wx - pb[0], wy - pb[1]) <= tol:
                return c
            if pa and pb:
                ex, ey = pb[0] - pa[0], pb[1] - pa[1]
                l2 = ex * ex + ey * ey
                if l2 > 1e-6:
                    t = max(0.0, min(1.0, ((wx - pa[0]) * ex + (wy - pa[1]) * ey) / l2))
                    px, py = pa[0] + ex * t, pa[1] + ey * t
                    if math.hypot(wx - px, wy - py) <= tol * 0.75:
                        return c
        return None

    def _hit_gizmo(self, sx: float, sy: float) -> str | None:
        """Check if screen point hits selected entity's X/Y axis handle, rotation ring, or velocity tip."""
        if self.selected_kind is None or self.selected_id is None:
            return None

        if self.selected_kind == "body":
            b = self.world.get_body_by_id(self.selected_id)
            if b is None:
                return None
            # Velocity arrow tip drag
            if self.i18n.settings.get("showVelocity", True) and b.type == "dynamic":
                v_scale = float(self.i18n.settings.get("velScale", 0.22))
                spd = math.hypot(b.vx, b.vy)
                if spd > 0.05:
                    vx_end, vy_end = self.world_to_screen(b.x + b.vx * v_scale, b.y + b.vy * v_scale)
                    if math.hypot(sx - vx_end, sy - vy_end) <= 13.0:
                        return "vel_tip"
            cx, cy = self.world_to_screen(b.x, b.y)
        elif self.selected_kind == "field":
            fz = self.world.get_field_by_id(self.selected_id)
            if fz is None:
                return None
            cx, cy = self.world_to_screen(fz.x, fz.y)
        elif self.selected_kind == "optics":
            rs = self.world.get_ray_source_by_id(self.selected_id)
            if rs is None:
                return None
            cx, cy = self.world_to_screen(rs.x, rs.y)
            # Aim tip handle for ray source
            ax = cx + math.cos(rs.angle) * 56.0
            ay = cy - math.sin(rs.angle) * 56.0
            if math.hypot(sx - ax, sy - ay) <= 12.0:
                return "gizmo_rot"
        else:
            return None

        # Axis arrows (len 52 px)
        if abs(sy - cy) <= 10.0 and cx + 14.0 <= sx <= cx + 62.0:
            return "gizmo_x"
        if abs(sx - cx) <= 10.0 and cy - 62.0 <= sy <= cy - 14.0:
            return "gizmo_y"
        # Rotation ring (radius 44 px)
        dist = math.hypot(sx - cx, sy - cy)
        if self.selected_kind in ("body", "optics") and abs(dist - 44.0) <= 8.0:
            return "gizmo_rot"
        return None

    # ==================== MOUSE EVENTS ====================

    def wheelEvent(self, event: QWheelEvent) -> None:
        delta = event.angleDelta().y()
        if delta == 0:
            return
        pos = event.position()
        wx_before, wy_before = self.screen_to_world(pos.x(), pos.y())
        factor = 1.12 if delta > 0 else (1.0 / 1.12)
        self.zoom = max(14.0, min(420.0, self.zoom * factor))
        wx_after, wy_after = self.screen_to_world(pos.x(), pos.y())
        self.cam_x += wx_before - wx_after
        self.cam_y += wy_before - wy_after
        self._update_zoom_label()
        self.update()

    def mousePressEvent(self, event: QMouseEvent) -> None:
        self.setFocus()
        sx = event.position().x()
        sy = event.position().y()
        btn = event.button()
        mods = event.modifiers()
        alt_held = bool(mods & Qt.KeyboardModifier.AltModifier)
        shift_held = bool(mods & Qt.KeyboardModifier.ShiftModifier)

        # Right or Middle button pans the viewport
        if btn in (Qt.MouseButton.RightButton, Qt.MouseButton.MiddleButton):
            self._drag_mode = "pan"
            self._pan_start_sx = sx
            self._pan_start_sy = sy
            self._pan_cam_x = self.cam_x
            self._pan_cam_y = self.cam_y
            self.setCursor(Qt.CursorShape.ClosedHandCursor)
            return

        if btn != Qt.MouseButton.LeftButton:
            return

        wx, wy = self.screen_to_world(sx, sy)
        swx, swy = self.snap_world(wx, wy, alt_held)
        self._drag_start_w = (swx, swy)
        self._drag_curr_w = (swx, swy)

        # ---- SELECT / TRANSFORM TOOL ----
        if self.tool == "select":
            if not self.is_running_fn():
                gz = self._hit_gizmo(sx, sy)
                if gz is not None:
                    self.push_undo_fn()
                    self._drag_mode = gz
                    self._drag_start_w = (wx, wy)
                    if self.selected_kind == "body":
                        b = self.world.get_body_by_id(self.selected_id)
                        if b:
                            self._drag_obj_orig = (b.x, b.y, b.angle)
                    elif self.selected_kind == "field":
                        fz = self.world.get_field_by_id(self.selected_id)
                        if fz:
                            self._drag_obj_orig = (fz.x, fz.y, 0.0)
                    elif self.selected_kind == "optics":
                        rs = self.world.get_ray_source_by_id(self.selected_id)
                        if rs:
                            self._drag_obj_orig = (rs.x, rs.y, rs.angle)
                    return

            # Priority: Optics source -> Body -> Constraint -> FieldZone
            rs = self._hit_ray_source(wx, wy)
            if rs is not None:
                self.set_selection("optics", rs.id)
                if not self.is_running_fn():
                    self.push_undo_fn()
                    self._drag_mode = "move_optics"
                    self._drag_offset = (rs.x - wx, rs.y - wy)
                return

            b = self._hit_body(wx, wy)
            if b is not None:
                self.set_selection("body", b.id)
                if self.is_running_fn():
                    if b.type == "dynamic":
                        self._drag_mode = "live_tug"
                        self._tug_body_id = b.id
                        self._tug_target_w = (wx, wy)
                else:
                    self.push_undo_fn()
                    self._drag_mode = "move_body"
                    self._drag_offset = (b.x - wx, b.y - wy)
                return

            c = self._hit_constraint(wx, wy)
            if c is not None:
                self.set_selection("constraint", c.id)
                return

            fz = self._hit_field(wx, wy)
            if fz is not None:
                self.set_selection("field", fz.id)
                if not self.is_running_fn():
                    self.push_undo_fn()
                    self._drag_mode = "move_field"
                    self._drag_offset = (fz.x - wx, fz.y - wy)
                return

            self.set_selection(None, None)
            return

        # ---- BODY / FIELD / OPTICS CREATION TOOLS ----
        if self.tool in ("particle", "box", "circle", "wedge", "arc", "conveyor", "field", "optics"):
            self._drag_mode = f"create_{self.tool}"
            self._drag_start_w = (swx, swy)
            self._drag_curr_w = (swx, swy)
            self._drag_obj_orig = (1.0 if shift_held else 0.0, 0.0, 0.0)
            self.update()
            return

        # ---- VELOCITY / FORCE VECTOR TOOLS ----
        if self.tool in ("velocity", "force"):
            b = self._hit_body(wx, wy)
            if b is not None:
                self.set_selection("body", b.id)
                self._drag_mode = f"assign_{self.tool}"
                self._drag_body_id = b.id
                self._drag_local_a = b.world_to_local(wx, wy)
                self._drag_start_w = (b.x, b.y) if self.tool == "velocity" else (wx, wy)
                self._drag_curr_w = (wx, wy)
                self.update()
            return

        # ---- JOINT CREATION TOOLS ----
        if self.tool == "pin":
            hits = [b for b in reversed(self.world.bodies) if b.contains_point(wx, wy, 0.08)]
            if hits:
                self.push_undo_fn()
                b1 = hits[0]
                b2 = hits[1] if len(hits) >= 2 else None
                if b2 is not None:
                    la = b1.world_to_local(wx, wy)
                    lb = b2.world_to_local(wx, wy)
                    c = PinJoint(
                        {
                            "bodyAId": b1.id,
                            "localA": {"x": la[0], "y": la[1]},
                            "bodyBId": b2.id,
                            "localB": {"x": lb[0], "y": lb[1]},
                        }
                    )
                else:
                    lb = b1.world_to_local(wx, wy)
                    c = PinJoint(
                        {
                            "bodyAId": None,
                            "localA": {"x": wx, "y": wy},
                            "bodyBId": b1.id,
                            "localB": {"x": lb[0], "y": lb[1]},
                        }
                    )
                self.world.add_constraint(c)
                self.i18n.translate_world_entities(self.world)
                self.world.capture_authored_state()
                self.set_selection("constraint", c.id)
                self.scene_modified.emit()
            return

        if self.tool == "weld":
            hits = [b for b in reversed(self.world.bodies) if b.contains_point(wx, wy, 0.10)]
            if len(hits) >= 2:
                self.push_undo_fn()
                b1, b2 = hits[0], hits[1]
                la = b1.world_to_local(wx, wy)
                lb = b2.world_to_local(wx, wy)
                c = WeldJoint(
                    {
                        "bodyAId": b1.id,
                        "localA": {"x": la[0], "y": la[1]},
                        "bodyBId": b2.id,
                        "localB": {"x": lb[0], "y": lb[1]},
                    }
                )
                self.world.add_constraint(c)
                self.i18n.translate_world_entities(self.world)
                self.world.capture_authored_state()
                self.set_selection("constraint", c.id)
                self.scene_modified.emit()
            return

        if self.tool == "prismatic":
            b = self._hit_body(wx, wy)
            if b is not None and b.type == "dynamic":
                self._drag_mode = "create_prismatic"
                self._drag_body_id = b.id
                self._drag_start_w = (b.x, b.y)
                self._drag_curr_w = (wx, wy)
                self.update()
            return

        if self.tool in ("spring", "rod"):
            b = self._hit_body(wx, wy)
            self._drag_mode = f"create_{self.tool}"
            if b is not None:
                self._drag_body_id = b.id
                self._drag_local_a = b.world_to_local(wx, wy)
                self._drag_start_w = (wx, wy)
            else:
                self._drag_body_id = None
                self._drag_local_a = (swx, swy)
                self._drag_start_w = (swx, swy)
            self._drag_curr_w = self._drag_start_w
            self.update()
            return

        if self.tool == "pulley":
            b = self._hit_body(wx, wy)
            if self._pulley_stage == 0:
                if b is not None:
                    self._pulley_a = (b.id, b.world_to_local(wx, wy), (wx, wy))
                    self._pulley_stage = 1
                    self.update()
            elif self._pulley_stage == 1:
                self._pulley_pivot = (swx, swy)
                self._pulley_stage = 2
                self.update()
            elif self._pulley_stage == 2:
                if b is not None and self._pulley_a is not None and self._pulley_pivot is not None:
                    ba_id, la, pa_w = self._pulley_a
                    if ba_id != b.id:
                        self.push_undo_fn()
                        lb = b.world_to_local(wx, wy)
                        pv = self._pulley_pivot
                        p_ax = pa_w[0]
                        p_bx = wx
                        p_y = pv[1]
                        tot = math.hypot(pa_w[0] - p_ax, pa_w[1] - p_y) + math.hypot(wx - p_bx, wy - p_y)
                        c = PulleyJoint(
                            {
                                "bodyAId": ba_id,
                                "localA": {"x": la[0], "y": la[1]},
                                "pulleyA": {"x": p_ax, "y": p_y},
                                "bodyBId": b.id,
                                "localB": {"x": lb[0], "y": lb[1]},
                                "pulleyB": {"x": p_bx, "y": p_y},
                                "totalLength": max(0.5, tot),
                            }
                        )
                        self.world.add_constraint(c)
                        self.i18n.translate_world_entities(self.world)
                        self.world.capture_authored_state()
                        self.set_selection("constraint", c.id)
                        self.scene_modified.emit()
                self._pulley_stage = 0
                self._pulley_a = None
                self._pulley_pivot = None
                self.update()

    def mouseMoveEvent(self, event: QMouseEvent) -> None:
        sx = event.position().x()
        sy = event.position().y()
        wx, wy = self.screen_to_world(sx, sy)
        self._cursor_w = (wx, wy)
        p_dec = int(self.i18n.settings.get("precision", 3))
        self.lbl_cursor.setText(f"X: {wx:.{p_dec}f} m   Y: {wy:.{p_dec}f} m")
        if self.hud_bottom.sizeHint().width() > self.hud_bottom.width():
            self._layout_overlays()

        alt_held = bool(event.modifiers() & Qt.KeyboardModifier.AltModifier)
        swx, swy = self.snap_world(wx, wy, alt_held)

        if self._drag_mode is None:
            return

        if self._drag_mode == "pan":
            dx = (sx - self._pan_start_sx) / self.zoom
            dy = (sy - self._pan_start_sy) / self.zoom
            self.cam_x = self._pan_cam_x - dx
            self.cam_y = self._pan_cam_y + dy
            self.update()
            return

        if self._drag_mode == "live_tug":
            self._tug_target_w = (wx, wy)
            self.update()
            return

        if self._drag_mode == "move_body":
            b = self.world.get_body_by_id(self.selected_id)
            if b is not None:
                nx, ny = self.snap_world(wx + self._drag_offset[0], wy + self._drag_offset[1], alt_held)
                b.x, b.y = nx, ny
                b.update_world_transform()
                self.update()
            return

        if self._drag_mode == "move_field":
            fz = self.world.get_field_by_id(self.selected_id)
            if fz is not None:
                nx, ny = self.snap_world(wx + self._drag_offset[0], wy + self._drag_offset[1], alt_held)
                fz.x, fz.y = nx, ny
                self.update()
            return

        if self._drag_mode == "move_optics":
            rs = self.world.get_ray_source_by_id(self.selected_id)
            if rs is not None:
                nx, ny = self.snap_world(wx + self._drag_offset[0], wy + self._drag_offset[1], alt_held)
                rs.x, rs.y = nx, ny
                self.update()
            return

        if self._drag_mode in ("gizmo_x", "gizmo_y"):
            dx = wx - self._drag_start_w[0]
            dy = wy - self._drag_start_w[1]
            ox, oy, _ = self._drag_obj_orig
            nx = ox + dx if self._drag_mode == "gizmo_x" else ox
            ny = oy + dy if self._drag_mode == "gizmo_y" else oy
            nx, ny = self.snap_world(nx, ny, alt_held)
            if self.selected_kind == "body":
                b = self.world.get_body_by_id(self.selected_id)
                if b:
                    b.x, b.y = nx, ny
                    b.update_world_transform()
            elif self.selected_kind == "field":
                fz = self.world.get_field_by_id(self.selected_id)
                if fz:
                    fz.x, fz.y = nx, ny
            elif self.selected_kind == "optics":
                rs = self.world.get_ray_source_by_id(self.selected_id)
                if rs:
                    rs.x, rs.y = nx, ny
            self.update()
            return

        if self._drag_mode == "gizmo_rot":
            ox, oy, _ = self._drag_obj_orig
            ang = math.atan2(wy - oy, wx - ox)
            if self.i18n.settings.get("snapToGrid", True) and not alt_held:
                step = math.radians(5.0)
                ang = round(ang / step) * step
            if self.selected_kind == "body":
                b = self.world.get_body_by_id(self.selected_id)
                if b:
                    b.angle = ang
                    b.update_world_transform()
            elif self.selected_kind == "optics":
                rs = self.world.get_ray_source_by_id(self.selected_id)
                if rs:
                    rs.angle = ang
            self.update()
            return

        if self._drag_mode == "vel_tip":
            b = self.world.get_body_by_id(self.selected_id)
            if b is not None:
                v_scale = max(0.05, float(self.i18n.settings.get("velScale", 0.22)))
                b.vx = (wx - b.x) / v_scale
                b.vy = (wy - b.y) / v_scale
                self.update()
            return

        # Creation / vector drag preview
        if self._drag_mode.startswith("create_") or self._drag_mode.startswith("assign_"):
            self._drag_curr_w = (swx, swy) if self._drag_mode.startswith("create_") else (wx, wy)
            self.update()

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:
        if self._drag_mode is None:
            return
        mode = self._drag_mode
        self._drag_mode = None
        self.setCursor(Qt.CursorShape.ArrowCursor)

        if mode == "pan":
            return

        if mode == "live_tug":
            self._tug_body_id = None
            self._tug_target_w = None
            return

        if mode in ("move_body", "move_field", "move_optics", "gizmo_x", "gizmo_y", "gizmo_rot", "vel_tip"):
            self.world.capture_authored_state()
            self.scene_modified.emit()
            return

        x0, y0 = self._drag_start_w
        x1, y1 = self._drag_curr_w
        is_static = self._drag_obj_orig[0] > 0.5

        if mode == "create_particle":
            self.push_undo_fn()
            v_scale = max(0.05, float(self.i18n.settings.get("velScale", 0.22)))
            vx = (x1 - x0) / v_scale if math.hypot(x1 - x0, y1 - y0) > 0.15 else 0.0
            vy = (y1 - y0) / v_scale if math.hypot(x1 - x0, y1 - y0) > 0.15 else 0.0
            b = self.world.add_body(
                {
                    "name": f"理想质点_{len(self.world.bodies) + 1}",
                    "shape": "particle",
                    "type": "static" if is_static else "dynamic",
                    "x": x0,
                    "y": y0,
                    "vx": 0.0 if is_static else vx,
                    "vy": 0.0 if is_static else vy,
                    "radius": 0.18,
                    "customMass": True,
                    "mass": 2.0,
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_box":
            self.push_undo_fn()
            w = max(0.35, abs(x1 - x0))
            h = max(0.35, abs(y1 - y0))
            b = self.world.add_body(
                {
                    "name": f"矩形刚体_{len(self.world.bodies) + 1}",
                    "shape": "box",
                    "type": "static" if is_static else "dynamic",
                    "x": 0.5 * (x0 + x1) if abs(x1 - x0) > 0.1 else x0,
                    "y": 0.5 * (y0 + y1) if abs(y1 - y0) > 0.1 else y0,
                    "width": w,
                    "height": h,
                    "material": "ideal",
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_circle":
            self.push_undo_fn()
            r = max(0.25, math.hypot(x1 - x0, y1 - y0))
            b = self.world.add_body(
                {
                    "name": f"圆柱刚体_{len(self.world.bodies) + 1}",
                    "shape": "circle",
                    "type": "static" if is_static else "dynamic",
                    "x": x0,
                    "y": y0,
                    "radius": r,
                    "material": "ideal",
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_wedge":
            self.push_undo_fn()
            w = max(0.6, abs(x1 - x0))
            h = max(0.5, abs(y1 - y0))
            b = self.world.add_body(
                {
                    "name": f"楔形斜面_{len(self.world.bodies) + 1}",
                    "shape": "wedge",
                    "type": "static" if is_static else "dynamic",
                    "x": 0.5 * (x0 + x1) if abs(x1 - x0) > 0.1 else x0,
                    "y": 0.5 * (y0 + y1) if abs(y1 - y0) > 0.1 else y0,
                    "width": w,
                    "height": h,
                    "flipX": x1 < x0,
                    "material": "ideal",
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_arc":
            self.push_undo_fn()
            r = max(0.6, math.hypot(x1 - x0, y1 - y0))
            b = self.world.add_body(
                {
                    "name": f"圆弧轨道_{len(self.world.bodies) + 1}",
                    "shape": "arc",
                    "type": "static",
                    "x": x0,
                    "y": y0,
                    "radius": r,
                    "wallThickness": 0.2,
                    "arcStart": math.pi,
                    "arcSweep": math.pi,
                    "material": "ideal",
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_conveyor":
            self.push_undo_fn()
            length = max(2.2, math.hypot(x1 - x0, y1 - y0))
            ang = math.atan2(y1 - y0, x1 - x0) if math.hypot(x1 - x0, y1 - y0) > 0.25 else 0.0
            b = self.world.add_body(
                {
                    "name": f"传送带_{len(self.world.bodies) + 1}",
                    "shape": "conveyor",
                    "type": "static",
                    "x": 0.5 * (x0 + x1) if math.hypot(x1 - x0, y1 - y0) > 0.25 else x0,
                    "y": 0.5 * (y0 + y1) if math.hypot(x1 - x0, y1 - y0) > 0.25 else y0,
                    "angle": ang,
                    "width": length,
                    "height": 0.64,
                    "beltSpeed": 3.5,
                    "muStatic": 0.5,
                    "muDynamic": 0.4,
                    "restitution": 0.0,
                }
            )
            self._finalize_creation("body", b.id)
            return

        if mode == "create_field":
            self.push_undo_fn()
            w = max(1.6, abs(x1 - x0))
            h = max(1.4, abs(y1 - y0))
            fz = self.world.add_field(
                {
                    "name": f"电磁场区_{len(self.world.fields) + 1}",
                    "shape": "rect",
                    "x": 0.5 * (x0 + x1) if abs(x1 - x0) > 0.2 else x0,
                    "y": 0.5 * (y0 + y1) if abs(y1 - y0) > 0.2 else y0,
                    "width": w,
                    "height": h,
                    "bz": 1.5,
                    "ex": 0.0,
                    "ey": 0.0,
                }
            )
            self._finalize_creation("field", fz.id)
            return

        if mode == "create_optics":
            self.push_undo_fn()
            ang = math.atan2(y1 - y0, x1 - x0) if math.hypot(x1 - x0, y1 - y0) > 0.12 else 0.0
            rs = self.world.add_ray_source(
                {
                    "name": f"光学光源_{len(self.world.ray_sources) + 1}",
                    "x": x0,
                    "y": y0,
                    "angle": ang,
                    "mode": "parallel",
                    "rayCount": 5,
                    "spread": 1.2,
                    "wavelengthNm": 532,
                }
            )
            self._finalize_creation("optics", rs.id)
            return

        if mode == "assign_velocity":
            b = self.world.get_body_by_id(self._drag_body_id)
            if b is not None and b.type == "dynamic":
                self.push_undo_fn()
                v_scale = max(0.05, float(self.i18n.settings.get("velScale", 0.22)))
                b.vx = (x1 - b.x) / v_scale
                b.vy = (y1 - b.y) / v_scale
                self.world.capture_authored_state()
                self.scene_modified.emit()
            return

        if mode == "assign_force":
            b = self.world.get_body_by_id(self._drag_body_id)
            if b is not None and math.hypot(x1 - x0, y1 - y0) > 0.1:
                self.push_undo_fn()
                f_scale = max(0.01, float(self.i18n.settings.get("forceScale", 0.045)))
                b.add_force(
                    {
                        "name": f"外力 F_{len(b.forces) + 1}",
                        "fx": (x1 - x0) / f_scale,
                        "fy": (y1 - y0) / f_scale,
                        "localAnchor": {"x": self._drag_local_a[0], "y": self._drag_local_a[1]},
                        "space": "world",
                    }
                )
                self.i18n.translate_world_entities(self.world)
                self.world.capture_authored_state()
                self.scene_modified.emit()
            return

        if mode == "create_prismatic":
            b = self.world.get_body_by_id(self._drag_body_id)
            if b is not None:
                self.push_undo_fn()
                dx = x1 - x0
                dy = y1 - y0
                if math.hypot(dx, dy) < 0.15:
                    dx, dy = 1.0, 0.0
                c = PrismaticJoint(
                    {
                        "bodyAId": None,
                        "localA": {"x": b.x, "y": b.y},
                        "localAxisA": {"x": dx, "y": dy},
                        "bodyBId": b.id,
                        "localB": {"x": 0.0, "y": 0.0},
                        "guideLength": max(4.0, math.hypot(dx, dy) * 2.5),
                    }
                )
                self.world.add_constraint(c)
                self._finalize_creation("constraint", c.id)
            return

        if mode in ("create_spring", "create_rod"):
            dist = math.hypot(x1 - x0, y1 - y0)
            if dist < 0.15:
                return
            self.push_undo_fn()
            b2 = self._hit_body(x1, y1)
            lb = b2.world_to_local(x1, y1) if b2 is not None else (x1, y1)
            if mode == "create_spring":
                c = SpringJoint(
                    {
                        "bodyAId": self._drag_body_id,
                        "localA": {"x": self._drag_local_a[0], "y": self._drag_local_a[1]},
                        "bodyBId": b2.id if b2 else None,
                        "localB": {"x": lb[0], "y": lb[1]},
                        "restLength": dist,
                        "stiffness": 40.0,
                        "damping": 0.0,
                    }
                )
            else:
                c = DistanceJoint(
                    {
                        "bodyAId": self._drag_body_id,
                        "localA": {"x": self._drag_local_a[0], "y": self._drag_local_a[1]},
                        "bodyBId": b2.id if b2 else None,
                        "localB": {"x": lb[0], "y": lb[1]},
                        "length": dist,
                    }
                )
            self.world.add_constraint(c)
            self._finalize_creation("constraint", c.id)

    def _finalize_creation(self, kind: str, obj_id: int) -> None:
        self.i18n.translate_world_entities(self.world)
        self.world.capture_authored_state()
        self.set_selection(kind, obj_id)
        self.scene_modified.emit()

    # ==================== LAYERED QPAINTER RENDERING ====================

    def paintEvent(self, event: Any) -> None:
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing, True)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing, True)

        theme = self.i18n.active_theme
        pal = CANVAS_PALETTES.get(theme, CANVAS_PALETTES["obsidian"])

        w = float(self.width())
        h = float(self.height())

        # 1. Radial CAD background
        grad = QRadialGradient(w * 0.5, h * 0.45, max(w, h) * 0.72)
        grad.setColorAt(0.0, QColor(pal["bg_center"]))
        grad.setColorAt(1.0, QColor(pal["bg_edge"]))
        p.fillRect(self.rect(), grad)

        # 2. Archimedes buoyancy fluid layer
        if self.world.buoyancy_enabled:
            self._draw_fluid_layer(p, pal, w, h)

        # 3. Metric grid & coordinate axes
        if self.i18n.settings.get("showGrid", True):
            self._draw_grid(p, pal, w, h)

        # 4. Bounded EM Field Zones
        for fz in self.world.fields:
            self._draw_field_zone(p, fz, pal)

        # 5. NumPy 2D Wave Interference & Doppler Mach Cones
        self._draw_wave_phenomena(p, pal, w, h)

        # 6. Lennard-Jones Crystal Bonds
        if self.world.lj_enabled:
            self._draw_lj_bonds(p)

        # 7. Motion Trails
        if self.i18n.settings.get("showTrails", True):
            self._draw_trails(p)

        # 8. Constraints & Joints
        for c in self.world.constraints:
            if not c.broken:
                self._draw_constraint(p, c, pal)

        # 9. Rigid Bodies & Optical Elements
        for b in self.world.bodies:
            self._draw_body(p, b, pal, theme)

        # 10. Geometrical Optics Traced Rays & Ray Sources
        if self.world.ray_sources:
            self._draw_optics(p, pal, theme)

        # 11. Vectors (Velocity, Forces, Contacts, CoM)
        if self.i18n.settings.get("showVelocity", True):
            self._draw_velocity_vectors(p, pal)
        if self.i18n.settings.get("showForces", True):
            self._draw_force_and_contact_vectors(p, pal)
        if self.i18n.settings.get("showCom", False):
            self._draw_center_of_mass(p, pal)

        # 12. Transform Gizmo on selected entity (when paused)
        if not self.is_running_fn() and self.selected_kind is not None:
            self._draw_gizmo(p, pal)

        # 13. Live drag / creation ghosts
        self._draw_drag_preview(p, pal)

        # 14. Global Field Badges & Scale Bar (top-right inside viewport)
        self._draw_global_badges_and_scalebar(p, pal, w)

        p.end()

    def _draw_fluid_layer(self, p: QPainter, pal: dict[str, str], w: float, h: float) -> None:
        _, sy_top = self.world_to_screen(0.0, self.world.fluid_level_y)
        if sy_top >= h:
            return
        top_clamped = max(0.0, sy_top)
        grad = QLinearGradient(0.0, top_clamped, 0.0, h)
        grad.setColorAt(0.0, QColor(pal["fluid_fill_top"]))
        grad.setColorAt(1.0, QColor(pal["fluid_fill_bot"]))
        p.fillRect(QRectF(0.0, top_clamped, w, h - top_clamped), grad)

        if 0.0 <= sy_top <= h:
            path = QPainterPath()
            phase = self.world.time * 2.5
            steps = max(24, int(w / 18))
            for i in range(steps + 1):
                sx = (w * i) / steps
                wy = sy_top + math.sin(sx * 0.03 + phase) * 2.4
                if i == 0:
                    path.moveTo(sx, wy)
                else:
                    path.lineTo(sx, wy)
            p.setPen(QPen(QColor(pal["fluid_top"]), 2.0))
            p.drawPath(path)

    def _draw_grid(self, p: QPainter, pal: dict[str, str], w: float, h: float) -> None:
        step = self._grid_step()
        sub = step * 0.25
        wl, wt = self.screen_to_world(0.0, 0.0)
        wr, wb = self.screen_to_world(w, h)

        # Minor grid
        if sub * self.zoom >= 10.0:
            p.setPen(QPen(QColor(pal["grid_minor"]), 1.0))
            x = math.floor(wl / sub) * sub
            while x <= wr:
                sx, _ = self.world_to_screen(x, 0.0)
                p.drawLine(QPointF(sx, 0.0), QPointF(sx, h))
                x += sub
            y = math.floor(wb / sub) * sub
            while y <= wt:
                _, sy = self.world_to_screen(0.0, y)
                p.drawLine(QPointF(0.0, sy), QPointF(w, sy))
                y += sub

        # Major grid
        p.setPen(QPen(QColor(pal["grid_major"]), 1.0))
        x = math.floor(wl / step) * step
        while x <= wr:
            sx, _ = self.world_to_screen(x, 0.0)
            p.drawLine(QPointF(sx, 0.0), QPointF(sx, h))
            x += step
        y = math.floor(wb / step) * step
        while y <= wt:
            _, sy = self.world_to_screen(0.0, y)
            p.drawLine(QPointF(0.0, sy), QPointF(w, sy))
            y += step

        # Axes
        ax_x, ax_y = self.world_to_screen(0.0, 0.0)
        p.setPen(QPen(QColor(pal["axis_x"]), 1.5))
        if 0.0 <= ax_y <= h:
            p.drawLine(QPointF(0.0, ax_y), QPointF(w, ax_y))
        p.setPen(QPen(QColor(pal["axis_y"]), 1.5))
        if 0.0 <= ax_x <= w:
            p.drawLine(QPointF(ax_x, 0.0), QPointF(ax_x, h))

        # Tick labels
        p.setPen(QColor(pal["axis_label"]))
        p.setFont(QFont("Consolas", 8))
        label_y = max(46.0, min(h - 46.0, ax_y + 13.0))
        x = math.floor(wl / step) * step
        while x <= wr:
            if abs(x) > 1e-6:
                sx, _ = self.world_to_screen(x, 0.0)
                txt = f"{x:g}m"
                p.drawText(QPointF(sx + 3.0, label_y), txt)
            x += step

        label_x = max(14.0, min(w - 40.0, ax_x + 5.0))
        y = math.floor(wb / step) * step
        while y <= wt:
            if abs(y) > 1e-6:
                _, sy = self.world_to_screen(0.0, y)
                if 44.0 <= sy <= h - 42.0:
                    p.drawText(QPointF(label_x, sy - 3.0), f"{y:g}m")
            y += step

    def _draw_field_zone(self, p: QPainter, fz: FieldZone, pal: dict[str, str]) -> None:
        if not fz.enabled:
            return
        is_sel = self.selected_kind == "field" and self.selected_id == fz.id
        ex, ey, bz = fz.sample_at(fz.x, fz.y, self.world.time)
        has_b = abs(fz.bz) > 1e-5 or abs(fz.grad_bx) > 1e-5 or abs(fz.grad_by) > 1e-5
        has_e = abs(fz.ex) > 1e-5 or abs(fz.ey) > 1e-5

        base_col = QColor("#38d9f5" if has_b and not has_e else ("#f5ae52" if has_e and not has_b else "#a78bfa"))
        fill_col = QColor(base_col)
        fill_col.setAlpha(28 if not is_sel else 46)
        stroke_col = QColor(pal["selection"] if is_sel else base_col.name())
        stroke_col.setAlpha(220 if is_sel else 145)

        p.save()
        if fz.shape == "circle":
            cx, cy = self.world_to_screen(fz.x, fz.y)
            r_px = fz.radius * self.zoom
            rect = QRectF(cx - r_px, cy - r_px, 2 * r_px, 2 * r_px)
            p.setBrush(fill_col)
            p.setPen(QPen(stroke_col, 2.0 if is_sel else 1.4, Qt.PenStyle.DashLine))
            p.drawEllipse(rect)
            clip_path = QPainterPath()
            clip_path.addEllipse(rect)
        else:
            x0, y0 = self.world_to_screen(fz.x - fz.width * 0.5, fz.y + fz.height * 0.5)
            rw = fz.width * self.zoom
            rh = fz.height * self.zoom
            rect = QRectF(x0, y0, rw, rh)
            p.setBrush(fill_col)
            p.setPen(QPen(stroke_col, 2.0 if is_sel else 1.4, Qt.PenStyle.DashLine))
            p.drawRoundedRect(rect, 4.0, 4.0)
            clip_path = QPainterPath()
            clip_path.addRoundedRect(rect, 4.0, 4.0)

        p.setClipPath(clip_path)

        # Draw magnetic ⊙ / ⊗ lattice
        if has_b:
            spacing_w = max(0.55, 42.0 / self.zoom)
            rx = fz.radius if fz.shape == "circle" else fz.width * 0.5
            ry = fz.radius if fz.shape == "circle" else fz.height * 0.5
            b_pen = QPen(QColor("#38d9f5" if bz >= 0 else "#a78bfa"), 1.2)
            p.setPen(b_pen)
            wy = fz.y - ry + spacing_w * 0.5
            while wy <= fz.y + ry:
                wx = fz.x - rx + spacing_w * 0.5
                while wx <= fz.x + rx:
                    _, _, loc_b = fz.sample_at(wx, wy, self.world.time)
                    if abs(loc_b) > 0.05:
                        sx, sy = self.world_to_screen(wx, wy)
                        rad = max(3.5, min(7.5, 3.2 + abs(loc_b) * 1.1))
                        p.setBrush(Qt.BrushStyle.NoBrush)
                        p.drawEllipse(QPointF(sx, sy), rad, rad)
                        if loc_b >= 0:
                            p.setBrush(b_pen.color())
                            p.drawEllipse(QPointF(sx, sy), 1.6, 1.6)
                        else:
                            d = rad * 0.65
                            p.drawLine(QPointF(sx - d, sy - d), QPointF(sx + d, sy + d))
                            p.drawLine(QPointF(sx - d, sy + d), QPointF(sx + d, sy - d))
                    wx += spacing_w
                wy += spacing_w

        # Draw electric field arrows
        if has_e and math.hypot(ex, ey) > 0.05:
            e_mag = math.hypot(ex, ey)
            ux, uy = ex / e_mag, ey / e_mag
            e_col = QColor("#f5ae52")
            e_col.setAlpha(150)
            p.setPen(QPen(e_col, 1.3))
            rx = fz.radius if fz.shape == "circle" else fz.width * 0.5
            ry = fz.radius if fz.shape == "circle" else fz.height * 0.5
            step_e = max(0.75, 58.0 / self.zoom)
            wy = fz.y - ry + step_e * 0.5
            while wy <= fz.y + ry:
                wx = fz.x - rx + step_e * 0.5
                while wx <= fz.x + rx:
                    sx, sy = self.world_to_screen(wx, wy)
                    ax = sx + ux * 16.0
                    ay = sy - uy * 16.0
                    self._draw_arrow(p, sx - ux * 8.0, sy + uy * 8.0, ax, ay, e_col, 1.3, 5.0)
                    wx += step_e
                wy += step_e

        p.restore()

        # Zone name tag
        tx, ty = self.world_to_screen(
            fz.x - (fz.radius if fz.shape == "circle" else fz.width * 0.5),
            fz.y + (fz.radius if fz.shape == "circle" else fz.height * 0.5),
        )
        p.setPen(stroke_col)
        p.setFont(QFont("Segoe UI", 8, QFont.Weight.DemiBold))
        tag = fz.name
        if abs(fz.bz) > 1e-4:
            tag += f"  [Bz={bz:+.2f}T]"
        elif abs(fz.ex) > 1e-4 or abs(fz.ey) > 1e-4:
            tag += f"  [E=({ex:+.1f},{ey:+.1f})]"
        p.drawText(QPointF(tx + 5.0, ty - 5.0), tag)

    def _draw_wave_phenomena(self, p: QPainter, pal: dict[str, str], w: float, h: float) -> None:
        emitters = [b for b in self.world.bodies if b.wave_emitter]
        if not emitters:
            return

        # 1. Coherent 2D Wave Interference (2+ static harmonic emitters) via vectorized NumPy
        static_emitters = [b for b in emitters if b.type == "static"]
        if len(static_emitters) >= 2:
            gw, gh = 168, 108
            wl, wt = self.screen_to_world(0.0, 0.0)
            wr, wb = self.screen_to_world(w, h)
            xs = np.linspace(wl, wr, gw, dtype=np.float32)
            ys = np.linspace(wt, wb, gh, dtype=np.float32)
            XX, YY = np.meshgrid(xs, ys)
            psi = np.zeros((gh, gw), dtype=np.float32)
            t = float(self.world.time)
            for em in static_emitters:
                r = np.hypot(XX - em.x, YY - em.y)
                c_w = max(0.2, em.wave_speed)
                freq = max(0.1, em.wave_freq)
                k = (math.tau * freq) / c_w
                w_ang = math.tau * freq
                phi0 = math.radians(em.wave_phase_deg)
                # Wavefront causality: only illuminate inside r <= c_w * (t + 4.0)
                r_front = c_w * (t + 3.5)
                amp = 1.0 / np.sqrt(0.45 + r)
                mask = (r <= r_front).astype(np.float32)
                psi += mask * amp * np.cos(k * r - w_ang * t + phi0)

            norm = np.clip(psi / max(1.0, len(static_emitters) * 0.72), -1.0, 1.0)
            pos = np.clip(norm, 0.0, 1.0)
            neg = np.clip(-norm, 0.0, 1.0)

            rgba = np.zeros((gh, gw, 4), dtype=np.uint8)
            # BGRA layout for Format_ARGB32 on little-endian x86-64
            rgba[:, :, 0] = np.clip(pos * 245 + neg * 135, 0, 255).astype(np.uint8)  # B
            rgba[:, :, 1] = np.clip(pos * 215 + neg * 70, 0, 255).astype(np.uint8)   # G
            rgba[:, :, 2] = np.clip(pos * 56 + neg * 245, 0, 255).astype(np.uint8)   # R
            rgba[:, :, 3] = np.clip(np.abs(norm) * 145, 0, 165).astype(np.uint8)     # A

            self._wave_buf = rgba
            img = QImage(rgba.data, gw, gh, gw * 4, QImage.Format.Format_ARGB32)
            p.save()
            p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform, True)
            p.drawImage(QRectF(0.0, 0.0, w, h), img)
            p.restore()

        # 2. Expanding Circular Acoustic Wavefronts & Supersonic Mach Cone
        for em in emitters:
            if not em.wave_fronts:
                continue
            col = QColor(em.color)
            for wx_e, wy_e, t0_e in em.wave_fronts:
                age = self.world.time - t0_e
                if age <= 0.0:
                    continue
                rad_w = em.wave_speed * age
                rad_px = rad_w * self.zoom
                alpha = max(0, min(210, int(205 * (1.0 - age / 4.8))))
                if alpha <= 4:
                    continue
                sx, sy = self.world_to_screen(wx_e, wy_e)
                c_ring = QColor(col)
                c_ring.setAlpha(alpha)
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.setPen(QPen(c_ring, 1.6))
                p.drawEllipse(QPointF(sx, sy), rad_px, rad_px)

            # Analytical Mach cone tangent rays for supersonic emitters (v > c_w)
            spd = math.hypot(em.vx, em.vy)
            if spd > em.wave_speed * 1.02:
                mu = math.asin(min(1.0, em.wave_speed / spd))
                heading = math.atan2(em.vy, em.vx)
                sx, sy = self.world_to_screen(em.x, em.y)
                cone_len = min(7.0, max(1.5, em.wave_speed * self.world.time * 1.4)) * self.zoom
                m_col = QColor("#fb7185")
                m_col.setAlpha(185)
                p.setPen(QPen(m_col, 1.8, Qt.PenStyle.DashLine))
                for sgn in (-1.0, 1.0):
                    ang = heading + math.pi + sgn * mu
                    ex = sx + math.cos(ang) * cone_len
                    ey = sy - math.sin(ang) * cone_len
                    p.drawLine(QPointF(sx, sy), QPointF(ex, ey))

    def _draw_lj_bonds(self, p: QPainter) -> None:
        pts = [b for b in self.world.bodies if b.shape == "particle"]
        n = len(pts)
        if n < 2:
            return
        r_eq = (2.0 ** (1.0 / 6.0)) * self.world.lj_sigma
        r_bond = self.world.lj_sigma * 1.55
        r_bond2 = r_bond * r_bond
        for i in range(n):
            a = pts[i]
            ax, ay = self.world_to_screen(a.x, a.y)
            for j in range(i + 1, n):
                b = pts[j]
                dx = b.x - a.x
                dy = b.y - a.y
                d2 = dx * dx + dy * dy
                if d2 < r_bond2 and d2 > 1e-6:
                    d = math.sqrt(d2)
                    strain = (d - r_eq) / max(0.05, r_bond - r_eq)
                    col = QColor("#38d9f5" if strain >= 0 else "#f5ae52")
                    col.setAlpha(max(40, int(190 * (1.0 - max(0.0, strain)))))
                    bx, by = self.world_to_screen(b.x, b.y)
                    p.setPen(QPen(col, 1.8))
                    p.drawLine(QPointF(ax, ay), QPointF(bx, by))

    def _draw_trails(self, p: QPainter) -> None:
        for b in self.world.bodies:
            if len(b.trail) < 2:
                continue
            pts = b.trail
            n = len(pts)
            base = QColor(b.color)
            # Draw in 4 alpha-gradient chunks for smooth fade with high performance
            chunks = 4
            for ch in range(chunks):
                i0 = (n * ch) // chunks
                i1 = min(n - 1, (n * (ch + 1)) // chunks)
                if i1 <= i0:
                    continue
                path = QPainterPath()
                sx0, sy0 = self.world_to_screen(pts[i0][0], pts[i0][1])
                path.moveTo(sx0, sy0)
                for k in range(i0 + 1, i1 + 1):
                    sx, sy = self.world_to_screen(pts[k][0], pts[k][1])
                    path.lineTo(sx, sy)
                col = QColor(base)
                col.setAlpha(int(40 + 160 * ((ch + 1) / chunks)))
                p.setPen(QPen(col, 1.7))
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.drawPath(path)

    def _draw_constraint(self, p: QPainter, c: Any, pal: dict[str, str]) -> None:
        is_sel = self.selected_kind == "constraint" and self.selected_id == c.id
        sel_col = QColor(pal["selection"])
        anc = c.get_world_anchors(self.world)
        pa = anc.get("pA")
        pb = anc.get("pB")

        if c.kind == "spring" and pa and pb:
            ax, ay = self.world_to_screen(pa[0], pa[1])
            bx, by = self.world_to_screen(pb[0], pb[1])
            dx, dy = bx - ax, by - ay
            dist = math.hypot(dx, dy)
            if dist < 2.0:
                return
            ux, uy = dx / dist, dy / dist
            px, py = -uy, ux
            coils = max(6, min(18, int(dist / 12.0)))
            amp = min(9.5, max(4.5, dist * 0.08))
            path = QPainterPath()
            lead = min(10.0, dist * 0.12)
            path.moveTo(ax, ay)
            path.lineTo(ax + ux * lead, ay + uy * lead)
            body_len = max(1.0, dist - 2.0 * lead)
            for i in range(coils):
                t = (i + 0.5) / coils
                side = amp if i % 2 == 0 else -amp
                mx = ax + ux * (lead + body_len * t) + px * side
                my = ay + uy * (lead + body_len * t) + py * side
                path.lineTo(mx, my)
            path.lineTo(bx - ux * lead, by - uy * lead)
            path.lineTo(bx, by)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(sel_col if is_sel else QColor(pal["spring_color"]), 2.3 if is_sel else 1.8))
            p.drawPath(path)
            self._draw_anchor_dot(p, ax, ay, sel_col if is_sel else QColor(pal["spring_color"]))
            self._draw_anchor_dot(p, bx, by, sel_col if is_sel else QColor(pal["spring_color"]))
            return

        if c.kind == "rod" and pa and pb:
            ax, ay = self.world_to_screen(pa[0], pa[1])
            bx, by = self.world_to_screen(pb[0], pb[1])
            col = sel_col if is_sel else QColor(pal["rope_color"] if c.rope_only else pal["rod_color"])
            style = Qt.PenStyle.DashLine if (c.rope_only and c.is_slack) else Qt.PenStyle.SolidLine
            p.setPen(QPen(col, 2.5 if is_sel else (1.8 if c.rope_only else 2.6), style))
            p.drawLine(QPointF(ax, ay), QPointF(bx, by))
            self._draw_anchor_dot(p, ax, ay, col)
            self._draw_anchor_dot(p, bx, by, col)
            return

        if c.kind == "pulley" and pa and pb:
            sa = anc["sA"]
            sb = anc["sB"]
            ax, ay = self.world_to_screen(pa[0], pa[1])
            bx, by = self.world_to_screen(pb[0], pb[1])
            sax, say = self.world_to_screen(sa[0], sa[1])
            sbx, sby = self.world_to_screen(sb[0], sb[1])
            col = sel_col if is_sel else QColor(pal["pulley_color"])
            p.setPen(QPen(QColor(pal["rope_color"]), 2.2))
            p.drawLine(QPointF(ax, ay), QPointF(sax, say))
            p.drawLine(QPointF(sax, say), QPointF(sbx, sby))
            p.drawLine(QPointF(sbx, sby), QPointF(bx, by))
            for sx, sy in ((sax, say), (sbx, sby)):
                p.setBrush(QColor(pal["static_fill"]))
                p.setPen(QPen(col, 2.2))
                p.drawEllipse(QPointF(sx, sy), 9.0, 9.0)
                p.setBrush(col)
                p.drawEllipse(QPointF(sx, sy), 2.5, 2.5)
            self._draw_anchor_dot(p, ax, ay, col)
            self._draw_anchor_dot(p, bx, by, col)
            return

        if c.kind == "prismatic" and pa and pb:
            axis_w = anc.get("axisW", (1.0, 0.0))
            half_l = c.guide_length * 0.5
            x1, y1 = self.world_to_screen(pa[0] - axis_w[0] * half_l, pa[1] - axis_w[1] * half_l)
            x2, y2 = self.world_to_screen(pa[0] + axis_w[0] * half_l, pa[1] + axis_w[1] * half_l)
            col = sel_col if is_sel else QColor(pal["prismatic_color"])
            c_rail = QColor(col)
            c_rail.setAlpha(125 if not is_sel else 235)
            p.setPen(QPen(c_rail, 2.0 if is_sel else 1.4, Qt.PenStyle.DashLine))
            p.drawLine(QPointF(x1, y1), QPointF(x2, y2))
            bx, by = self.world_to_screen(pb[0], pb[1])
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(col, 1.8))
            p.drawRect(QRectF(bx - 5.0, by - 5.0, 10.0, 10.0))
            return

        if c.kind == "pin" and pa:
            sx, sy = self.world_to_screen(pa[0], pa[1])
            col = sel_col if is_sel else QColor("#f5ae52")
            p.setBrush(QColor(pal["bg_edge"]))
            p.setPen(QPen(col, 2.2))
            p.drawEllipse(QPointF(sx, sy), 6.0, 6.0)
            p.setBrush(col)
            p.drawEllipse(QPointF(sx, sy), 2.2, 2.2)
            return

        if c.kind == "weld" and pa:
            sx, sy = self.world_to_screen(pa[0], pa[1])
            col = sel_col if is_sel else QColor("#fb7185")
            p.setPen(QPen(col, 2.2))
            p.drawLine(QPointF(sx - 5.0, sy - 5.0), QPointF(sx + 5.0, sy + 5.0))
            p.drawLine(QPointF(sx - 5.0, sy + 5.0), QPointF(sx + 5.0, sy - 5.0))
            return

        if c.kind == "gear" and pa and pb:
            ax, ay = self.world_to_screen(pa[0], pa[1])
            bx, by = self.world_to_screen(pb[0], pb[1])
            col = sel_col if is_sel else QColor("#38d9f5")
            p.setPen(QPen(col, 1.8, Qt.PenStyle.DotLine))
            p.drawLine(QPointF(ax, ay), QPointF(bx, by))

    def _draw_anchor_dot(self, p: QPainter, sx: float, sy: float, col: QColor) -> None:
        p.setBrush(col)
        p.setPen(Qt.PenStyle.NoPen)
        p.drawEllipse(QPointF(sx, sy), 3.3, 3.3)

    def _draw_body(self, p: QPainter, b: RigidBody, pal: dict[str, str], theme: str) -> None:
        is_sel = self.selected_kind == "body" and self.selected_id == b.id
        is_dark = theme != "blueprint"

        # Determine fill & stroke style
        if b.optical_mode == "glass":
            fill = QColor("#38bdf8" if is_dark else "#0284c7")
            fill.setAlpha(68 if is_dark else 52)
            stroke = QColor("#7dd3fc" if is_dark else "#0369a1")
        elif b.optical_mode == "mirror":
            fill = QColor("#cbd5e1" if is_dark else "#94a3b8")
            stroke = QColor("#f8fafc" if is_dark else "#334155")
        elif b.optical_mode == "absorber":
            fill = QColor("#1e293b" if is_dark else "#334155")
            stroke = QColor("#64748b")
        elif b.type == "static":
            fill = QColor(pal["static_fill"])
            stroke = QColor(pal["static_stroke"])
        else:
            fill = QColor(b.color)
            fill.setAlpha(215 if is_dark else 225)
            stroke = QColor(pal["body_stroke"])

        if is_sel:
            stroke = QColor(pal["selection"])

        stroke_w = 2.6 if is_sel else (2.2 if b.optical_mode in ("glass", "mirror") else 1.5)

        # ---- 1. SPHERICAL LENS (biconvex / biconcave) ----
        if b.optical_mode == "glass" and b.lens_type and b.lens_type != "none":
            self._draw_lens_body(p, b, fill, stroke, stroke_w)
            return

        # ---- 2. PARTICLE ----
        if b.shape == "particle":
            sx, sy = self.world_to_screen(b.x, b.y)
            r_px = max(5.5, b.radius * self.zoom)
            # Soft outer glow
            glow = QRadialGradient(sx, sy, r_px * 2.1)
            gc = QColor(b.color)
            gc.setAlpha(95 if is_dark else 65)
            glow.setColorAt(0.0, gc)
            gc2 = QColor(b.color)
            gc2.setAlpha(0)
            glow.setColorAt(1.0, gc2)
            p.setBrush(glow)
            p.setPen(Qt.PenStyle.NoPen)
            p.drawEllipse(QPointF(sx, sy), r_px * 2.1, r_px * 2.1)

            p.setBrush(QColor(b.color))
            p.setPen(QPen(stroke, stroke_w))
            p.drawEllipse(QPointF(sx, sy), r_px, r_px)

            # Charge indicator
            if abs(b.charge) > 1e-4:
                p.setPen(QColor("#0a101d" if is_dark else "#ffffff"))
                p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
                sym = "+" if b.charge > 0 else "−"
                p.drawText(QRectF(sx - r_px, sy - r_px, 2 * r_px, 2 * r_px), Qt.AlignmentFlag.AlignCenter, sym)
            return

        # ---- 3. CIRCLE / HOLLOW HOOP ----
        if b.shape == "circle":
            sx, sy = self.world_to_screen(b.x, b.y)
            r_px = max(4.0, b.radius * self.zoom)
            if b.hollow:
                ring_w = max(3.5, r_px * 0.22)
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.setPen(QPen(fill, ring_w))
                p.drawEllipse(QPointF(sx, sy), r_px - ring_w * 0.5, r_px - ring_w * 0.5)
                p.setPen(QPen(stroke, stroke_w))
                p.drawEllipse(QPointF(sx, sy), r_px, r_px)
            else:
                p.setBrush(fill)
                p.setPen(QPen(stroke, stroke_w))
                p.drawEllipse(QPointF(sx, sy), r_px, r_px)
            # Orientation spoke
            ex = sx + math.cos(b.angle) * (r_px - 2.0)
            ey = sy - math.sin(b.angle) * (r_px - 2.0)
            p.setPen(QPen(stroke, 1.6))
            p.drawLine(QPointF(sx, sy), QPointF(ex, ey))
            if abs(b.charge) > 1e-4:
                p.setPen(QColor(pal["text_main"]))
                p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
                p.drawText(QPointF(sx + r_px + 4, sy - 4), f"{b.charge:+.1f}C")
            return

        # ---- 4. CURVED ARC TRACK / CONCAVE MIRROR ----
        if b.shape == "arc":
            wcx, wcy = b.get_world_arc_center()
            cx, cy = self.world_to_screen(wcx, wcy)
            r_px = b.radius * self.zoom
            thick_px = max(4.0, b.wall_thickness * self.zoom)
            start_deg = math.degrees(b.arc_start + b.angle)
            sweep_deg = math.degrees(b.arc_sweep)
            rect = QRectF(cx - r_px, cy - r_px, 2 * r_px, 2 * r_px)
            p.setBrush(Qt.BrushStyle.NoBrush)
            arc_col = QColor("#e2e8f0" if b.optical_mode == "mirror" else fill.name())
            if is_sel:
                arc_col = QColor(pal["selection"])
            p.setPen(QPen(arc_col, thick_px, Qt.PenStyle.SolidLine, Qt.PenCapStyle.FlatCap))
            p.drawArc(rect, round(start_deg * 16), round(sweep_deg * 16))
            p.setPen(QPen(stroke, 1.5))
            r_out = r_px + thick_px * 0.5
            r_in = max(2.0, r_px - thick_px * 0.5)
            p.drawArc(QRectF(cx - r_out, cy - r_out, 2 * r_out, 2 * r_out), round(start_deg * 16), round(sweep_deg * 16))
            p.drawArc(QRectF(cx - r_in, cy - r_in, 2 * r_in, 2 * r_in), round(start_deg * 16), round(sweep_deg * 16))
            return

        # ---- 5. CONVEYOR BELT ----
        if b.shape == "conveyor":
            self._draw_conveyor(p, b, pal, is_sel)
            return

        # ---- 6. BOX / WEDGE / POLYGON ----
        if len(b.world_verts) >= 3:
            poly = QPolygonF([QPointF(*self.world_to_screen(vx, vy)) for vx, vy in b.world_verts])
            p.save()
            p.setBrush(fill)
            p.setPen(QPen(stroke, stroke_w))
            p.drawPolygon(poly)

            # Static subtle diagonal hatching (skip for optical absorbers/mirrors/glass)
            if b.type == "static" and b.optical_mode == "none":
                hatch = QBrush(QColor(pal["static_hatch"]), Qt.BrushStyle.BDiagPattern)
                p.setBrush(hatch)
                p.setPen(Qt.PenStyle.NoPen)
                p.drawPolygon(poly)

            # Conducting rod + capacitor visual indicator
            if b.is_conductor:
                sx, sy = self.world_to_screen(b.x, b.y)
                p.setPen(QColor("#fbbf24" if is_dark else "#b45309"))
                p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
                info = f"I={b.induced_current:+.2f}A"
                if b.capacitor_c > 0.0:
                    info += f"  Uc={b.cap_u:.1f}V"
                p.drawText(QPointF(sx - 34.0, sy - b.height * self.zoom * 0.5 - 6.0), info)
            p.restore()

    def _draw_lens_body(
        self, p: QPainter, b: RigidBody, fill: QColor, stroke: QColor, stroke_w: float
    ) -> None:
        spec = get_lens_spec(b)
        half_h = spec["half_h"]
        R = spec["R"]
        steps = 22
        pts_local: list[tuple[float, float]] = []

        if spec["type"] == "biconvex":
            # Right surface (top to bottom) then left surface (bottom to top)
            for i in range(steps + 1):
                y = half_h - (2.0 * half_h * i) / steps
                dx = math.sqrt(max(0.0, R * R - y * y))
                pts_local.append((spec["cx_r"] + dx, y))
            for i in range(steps + 1):
                y = -half_h + (2.0 * half_h * i) / steps
                dx = math.sqrt(max(0.0, R * R - y * y))
                pts_local.append((spec["cx_l"] - dx, y))
        else:
            # Biconcave: right surface curves inward from +cx_r - dx
            for i in range(steps + 1):
                y = half_h - (2.0 * half_h * i) / steps
                dx = math.sqrt(max(0.0, R * R - y * y))
                pts_local.append((spec["cx_r"] - dx, y))
            for i in range(steps + 1):
                y = -half_h + (2.0 * half_h * i) / steps
                dx = math.sqrt(max(0.0, R * R - y * y))
                pts_local.append((spec["cx_l"] + dx, y))

        poly = QPolygonF([QPointF(*self.world_to_screen(*b.local_to_world(lx, ly))) for lx, ly in pts_local])
        p.setBrush(fill)
        p.setPen(QPen(stroke, stroke_w))
        p.drawPolygon(poly)

        # Principal optical axis dashed line
        x1, y1 = self.world_to_screen(*b.local_to_world(-1.2, 0.0))
        x2, y2 = self.world_to_screen(*b.local_to_world(1.2, 0.0))
        c_ax = QColor(stroke)
        c_ax.setAlpha(110)
        p.setPen(QPen(c_ax, 1.0, Qt.PenStyle.DashLine))
        p.drawLine(QPointF(x1, y1), QPointF(x2, y2))

    def _draw_conveyor(self, p: QPainter, b: RigidBody, pal: dict[str, str], is_sel: bool) -> None:
        p.save()
        sx, sy = self.world_to_screen(b.x, b.y)
        p.translate(sx, sy)
        p.rotate(-math.degrees(b.angle))

        w_px = b.width * self.zoom
        h_px = b.height * self.zoom
        r_px = h_px * 0.5
        rect = QRectF(-w_px * 0.5, -h_px * 0.5, w_px, h_px)

        stroke = QColor(pal["selection"] if is_sel else pal["static_stroke"])
        p.setBrush(QColor(pal["static_fill"]))
        p.setPen(QPen(stroke, 2.5 if is_sel else 1.8))
        p.drawRoundedRect(rect, r_px, r_px)

        # End rollers with animated spoke rotation
        flat_half = max(0.0, w_px * 0.5 - r_px)
        theta_roll = (b.belt_phase / max(0.08, b.height * 0.5))
        for rx in (-flat_half, flat_half):
            p.setBrush(QColor(pal["bg_edge"]))
            p.setPen(QPen(QColor("#f5ae52"), 1.6))
            p.drawEllipse(QPointF(rx, 0.0), r_px * 0.65, r_px * 0.65)
            dx = math.cos(-theta_roll) * r_px * 0.58
            dy = math.sin(-theta_roll) * r_px * 0.58
            p.drawLine(QPointF(rx - dx, -dy), QPointF(rx + dx, dy))

        # Moving belt tread ticks along top surface
        if flat_half > 8.0:
            step_px = max(14.0, 0.45 * self.zoom)
            phase_px = (b.belt_phase * self.zoom) % step_px
            p.setPen(QPen(QColor("#38d9f5"), 2.0))
            x_t = -flat_half + phase_px
            while x_t <= flat_half:
                p.drawLine(QPointF(x_t, -h_px * 0.5 + 1.5), QPointF(x_t + (4.0 if b.belt_speed >= 0 else -4.0), -h_px * 0.5 + 5.0))
                x_t += step_px

        # Belt speed label
        p.setPen(QColor(pal["text_main"]))
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        arrow = "→" if b.belt_speed >= 0 else "←"
        p.drawText(rect, Qt.AlignmentFlag.AlignCenter, f"{arrow} v={b.belt_speed:+.2f} m/s")
        p.restore()

    def _draw_optics(self, p: QPainter, pal: dict[str, str], theme: str) -> None:
        segments = trace_world_rays(self.world)
        is_dark = theme != "blueprint"

        p.save()
        if is_dark:
            p.setCompositionMode(QPainter.CompositionMode.CompositionMode_Plus)

        for seg in segments:
            x1, y1 = self.world_to_screen(seg["x1"], seg["y1"])
            x2, y2 = self.world_to_screen(seg["x2"], seg["y2"])
            base = QColor(seg["color"])
            inten = max(0.08, min(1.0, float(seg["intensity"])))

            # Outer luminous halo
            halo = QColor(base)
            halo.setAlpha(int((95 if is_dark else 55) * inten))
            p.setPen(QPen(halo, 6.2 if seg.get("is_white_core") else 5.0, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
            p.drawLine(QPointF(x1, y1), QPointF(x2, y2))

            # Crisp optical beam core
            core = QColor(base)
            core.setAlpha(int(245 * inten))
            p.setPen(QPen(core, 2.6 if seg.get("is_white_core") else 2.0, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
            p.drawLine(QPointF(x1, y1), QPointF(x2, y2))

        p.restore()

        # Draw ray source emitter housings
        for rs in self.world.ray_sources:
            is_sel = self.selected_kind == "optics" and self.selected_id == rs.id
            sx, sy = self.world_to_screen(rs.x, rs.y)
            col = QColor("#fff8eb" if rs.mode == "white" else wavelength_to_hex(rs.wavelength_nm))
            p.save()
            p.translate(sx, sy)
            p.rotate(-math.degrees(rs.angle))
            p.setBrush(QColor(pal["static_fill"]))
            p.setPen(QPen(QColor(pal["selection"] if is_sel else col.name()), 2.4 if is_sel else 1.8))
            p.drawRoundedRect(QRectF(-16.0, -9.0, 26.0, 18.0), 4.0, 4.0)
            p.setBrush(col)
            p.setPen(Qt.PenStyle.NoPen)
            p.drawEllipse(QPointF(8.0, 0.0), 4.2, 4.2)
            p.restore()

    def _draw_velocity_vectors(self, p: QPainter, pal: dict[str, str]) -> None:
        v_scale = float(self.i18n.settings.get("velScale", 0.22))
        col = QColor(pal["vel_color"])
        p_dec = int(self.i18n.settings.get("precision", 3))
        for b in self.world.bodies:
            if b.type != "dynamic":
                continue
            spd = math.hypot(b.vx, b.vy)
            if spd < 0.08:
                continue
            x0, y0 = self.world_to_screen(b.x, b.y)
            x1, y1 = self.world_to_screen(b.x + b.vx * v_scale, b.y + b.vy * v_scale)
            self._draw_arrow(p, x0, y0, x1, y1, col, 2.0, 8.0)
            if self.selected_kind == "body" and self.selected_id == b.id:
                p.setPen(col)
                p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
                p.drawText(QPointF(x1 + 6.0, y1 - 4.0), f"v={spd:.{min(2, p_dec)}f} m/s")

    def _draw_force_and_contact_vectors(self, p: QPainter, pal: dict[str, str]) -> None:
        f_scale = float(self.i18n.settings.get("forceScale", 0.045))
        f_col = QColor(pal["force_color"])
        n_col = QColor(pal["normal_color"])
        fr_col = QColor(pal["friction_color"])

        # External authored forces
        for b in self.world.bodies:
            for f in b.forces:
                if not f.enabled:
                    continue
                if f.duration > 0.0 and self.world.time > f.duration:
                    continue
                ax, ay = b.local_to_world(f.local_anchor_x, f.local_anchor_y)
                fx, fy = f.fx, f.fy
                if f.space == "local":
                    c_a, s_a = math.cos(b.angle), math.sin(b.angle)
                    fx, fy = fx * c_a - fy * s_a, fx * s_a + fy * c_a
                if f.waveform == "sine":
                    amp = math.sin(math.tau * f.freq * self.world.time + math.radians(f.phase_deg))
                    fx *= amp
                    fy *= amp
                mag = math.hypot(fx, fy)
                if mag < 0.1:
                    continue
                x0, y0 = self.world_to_screen(ax, ay)
                x1, y1 = self.world_to_screen(ax + fx * f_scale, ay + fy * f_scale)
                self._draw_arrow(p, x0, y0, x1, y1, f_col, 2.1, 8.0)

        # Live contact normal & friction forces
        for ct in self.world.live_contacts:
            x0, y0 = self.world_to_screen(ct["x"], ct["y"])
            fn = ct["normalForce"]
            if fn > 0.2:
                len_w = min(2.4, fn * f_scale)
                x1, y1 = self.world_to_screen(ct["x"] + ct["nx"] * len_w, ct["y"] + ct["ny"] * len_w)
                self._draw_arrow(p, x0, y0, x1, y1, n_col, 1.7, 7.0)
            ft = ct["frictionForce"]
            if abs(ft) > 0.2:
                len_w = max(-2.0, min(2.0, ft * f_scale))
                x1, y1 = self.world_to_screen(ct["x"] + ct["tx"] * len_w, ct["y"] + ct["ty"] * len_w)
                self._draw_arrow(p, x0, y0, x1, y1, fr_col, 1.7, 7.0)

    def _draw_center_of_mass(self, p: QPainter, pal: dict[str, str]) -> None:
        cm = self.world.compute_center_of_mass()
        if cm["mass"] <= 0.0:
            return
        sx, sy = self.world_to_screen(cm["x"], cm["y"])
        col = QColor("#f5ae52")
        p.setPen(QPen(col, 1.8))
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.drawEllipse(QPointF(sx, sy), 8.0, 8.0)
        p.drawLine(QPointF(sx - 12.0, sy), QPointF(sx + 12.0, sy))
        p.drawLine(QPointF(sx, sy - 12.0), QPointF(sx, sy + 12.0))
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        p.drawText(QPointF(sx + 11.0, sy - 7.0), "CoM")

    def _draw_gizmo(self, p: QPainter, pal: dict[str, str]) -> None:
        if self.selected_kind == "body":
            obj = self.world.get_body_by_id(self.selected_id)
            if obj is None:
                return
            cx, cy = self.world_to_screen(obj.x, obj.y)
            show_rot = True
        elif self.selected_kind == "field":
            obj = self.world.get_field_by_id(self.selected_id)
            if obj is None:
                return
            cx, cy = self.world_to_screen(obj.x, obj.y)
            show_rot = False
        elif self.selected_kind == "optics":
            obj = self.world.get_ray_source_by_id(self.selected_id)
            if obj is None:
                return
            cx, cy = self.world_to_screen(obj.x, obj.y)
            show_rot = True
        else:
            return

        if show_rot:
            ring_col = QColor("#38d9f5")
            ring_col.setAlpha(135)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.setPen(QPen(ring_col, 1.6, Qt.PenStyle.DashLine))
            p.drawEllipse(QPointF(cx, cy), 44.0, 44.0)
            if self.selected_kind == "optics":
                ax = cx + math.cos(obj.angle) * 56.0
                ay = cy - math.sin(obj.angle) * 56.0
                p.setBrush(QColor("#f5ae52"))
                p.setPen(Qt.PenStyle.NoPen)
                p.drawEllipse(QPointF(ax, ay), 5.0, 5.0)

        self._draw_arrow(p, cx, cy, cx + 52.0, cy, QColor("#fb7185"), 2.2, 8.0)
        self._draw_arrow(p, cx, cy, cx, cy - 52.0, QColor("#34d399"), 2.2, 8.0)
        p.setBrush(QColor("#ffffff"))
        p.setPen(QPen(QColor(pal["selection"]), 1.6))
        p.drawEllipse(QPointF(cx, cy), 4.2, 4.2)

    def _draw_drag_preview(self, p: QPainter, pal: dict[str, str]) -> None:
        if self._pulley_stage > 0 and self._pulley_a is not None:
            pa = self._pulley_a[2]
            ax, ay = self.world_to_screen(pa[0], pa[1])
            cx, cy = self.world_to_screen(*self._cursor_w)
            p.setPen(QPen(QColor(pal["pulley_color"]), 1.8, Qt.PenStyle.DashLine))
            if self._pulley_stage == 1:
                p.drawLine(QPointF(ax, ay), QPointF(cx, cy))
            elif self._pulley_pivot is not None:
                px, py = self.world_to_screen(*self._pulley_pivot)
                p.drawLine(QPointF(ax, ay), QPointF(px, py))
                p.drawLine(QPointF(px, py), QPointF(cx, cy))

        if self._drag_mode is None:
            return
        if not (self._drag_mode.startswith("create_") or self._drag_mode.startswith("assign_")):
            return

        x0, y0 = self.world_to_screen(*self._drag_start_w)
        x1, y1 = self.world_to_screen(*self._drag_curr_w)
        col = QColor(pal["selection"])
        fill = QColor(col)
        fill.setAlpha(45)
        p.setPen(QPen(col, 1.8, Qt.PenStyle.DashLine))
        p.setBrush(fill)

        if self._drag_mode in ("create_box", "create_field"):
            p.drawRect(QRectF(min(x0, x1), min(y0, y1), abs(x1 - x0), abs(y1 - y0)))
        elif self._drag_mode in ("create_circle", "create_arc"):
            r = max(8.0, math.hypot(x1 - x0, y1 - y0))
            p.drawEllipse(QPointF(x0, y0), r, r)
        elif self._drag_mode == "create_wedge":
            poly = QPolygonF([QPointF(x0, max(y0, y1)), QPointF(x1, max(y0, y1)), QPointF(x0, min(y0, y1))])
            p.drawPolygon(poly)
        else:
            self._draw_arrow(p, x0, y0, x1, y1, col, 2.0, 9.0)

    def _draw_global_badges_and_scalebar(self, p: QPainter, pal: dict[str, str], w: float) -> None:
        # Scale bar at top-right
        step = self._grid_step()
        bar_px = step * self.zoom
        bx1 = w - 18.0
        bx0 = bx1 - bar_px
        by = 24.0
        p.setPen(QPen(QColor(pal["text_muted"]), 1.6))
        p.drawLine(QPointF(bx0, by), QPointF(bx1, by))
        p.drawLine(QPointF(bx0, by - 4.0), QPointF(bx0, by + 4.0))
        p.drawLine(QPointF(bx1, by - 4.0), QPointF(bx1, by + 4.0))
        p.setFont(QFont("Consolas", 8))
        p.drawText(QRectF(bx0, by - 16.0, bar_px, 14.0), Qt.AlignmentFlag.AlignCenter, f"{step:g} m")

        # Active global physics badges below scale bar
        badges: list[tuple[str, str]] = []
        if abs(self.world.gravity_y) > 1e-4 or abs(self.world.gravity_x) > 1e-4:
            badges.append((f"g={math.hypot(self.world.gravity_x, self.world.gravity_y):.2f} m/s²", "#38d9f5"))
        if self.world.n_body_gravity:
            badges.append((f"N-Body G={self.world.G:g}", "#f5ae52"))
        if self.world.coulomb_enabled:
            badges.append((f"Coulomb ke={self.world.k_coulomb:g}", "#fb7185"))
        if abs(self.world.frame_omega) > 1e-4:
            badges.append((f"Ω={self.world.frame_omega:+.2f} rad/s", "#a78bfa"))
        if self.world.buoyancy_enabled:
            badges.append((f"Buoyancy ρ={self.world.fluid_density:g}", "#38bdf8"))
        if self.world.lj_enabled:
            badges.append((f"LJ ε={self.world.lj_epsilon:g} σ={self.world.lj_sigma:g}", "#34d399"))
        if abs(self.world.magnetic_bz) > 1e-4:
            badges.append((f"Global Bz={self.world.magnetic_bz:+.2f}T", "#38d9f5"))

        y_cur = 38.0
        p.setFont(QFont("Consolas", 8, QFont.Weight.Bold))
        for txt, c_hex in badges:
            tw = p.fontMetrics().horizontalAdvance(txt) + 14.0
            rect = QRectF(w - 18.0 - tw, y_cur, tw, 19.0)
            bg = QColor(pal["hud_bg"])
            p.setBrush(bg)
            p.setPen(QPen(QColor(c_hex), 1.0))
            p.drawRoundedRect(rect, 4.0, 4.0)
            p.setPen(QColor(c_hex))
            p.drawText(rect, Qt.AlignmentFlag.AlignCenter, txt)
            y_cur += 23.0

    def _draw_arrow(
        self,
        p: QPainter,
        x0: float,
        y0: float,
        x1: float,
        y1: float,
        col: QColor,
        width: float = 2.0,
        head: float = 8.0,
    ) -> None:
        dx = x1 - x0
        dy = y1 - y0
        length = math.hypot(dx, dy)
        if length < 2.0:
            return
        p.setPen(QPen(col, width, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap))
        p.drawLine(QPointF(x0, y0), QPointF(x1, y1))
        ang = math.atan2(dy, dx)
        a1 = ang + math.pi * 0.82
        a2 = ang - math.pi * 0.82
        poly = QPolygonF(
            [
                QPointF(x1, y1),
                QPointF(x1 + math.cos(a1) * head, y1 + math.sin(a1) * head),
                QPointF(x1 + math.cos(a2) * head, y1 + math.sin(a2) * head),
            ]
        )
        p.setBrush(col)
        p.setPen(Qt.PenStyle.NoPen)
        p.drawPolygon(poly)
