"""Right-Hand 2-Tab Native Qt 6 Inspector (Selected Entity Properties + Outliner & Global Force Fields)."""

from __future__ import annotations

import math
from typing import Any, Callable

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QAbstractSpinBox,
    QCheckBox,
    QComboBox,
    QDoubleSpinBox,
    QFormLayout,
    QFrame,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QListWidget,
    QListWidgetItem,
    QPushButton,
    QScrollArea,
    QSpinBox,
    QTabWidget,
    QVBoxLayout,
    QWidget,
)

from ..core.body import MATERIALS, RigidBody
from ..core.fields import FieldZone
from ..core.optics import RaySource
from ..core.world import PhysicsWorld
from .i18n import SettingsAndI18n


def _dspin(
    val: float,
    lo: float = -1e4,
    hi: float = 1e4,
    step: float = 0.1,
    decimals: int = 3,
    on_change: Callable[[float], None] | None = None,
) -> QDoubleSpinBox:
    sb = QDoubleSpinBox()
    sb.setRange(lo, hi)
    sb.setSingleStep(step)
    sb.setDecimals(decimals)
    sb.setValue(float(val))
    sb.setButtonSymbols(QAbstractSpinBox.ButtonSymbols.NoButtons)
    sb.setKeyboardTracking(False)
    if on_change is not None:
        sb.valueChanged.connect(on_change)
    return sb


def _ispin(
    val: int,
    lo: int = 0,
    hi: int = 1000,
    step: int = 1,
    on_change: Callable[[int], None] | None = None,
) -> QSpinBox:
    sb = QSpinBox()
    sb.setRange(lo, hi)
    sb.setSingleStep(step)
    sb.setValue(int(val))
    sb.setButtonSymbols(QAbstractSpinBox.ButtonSymbols.NoButtons)
    sb.setKeyboardTracking(False)
    if on_change is not None:
        sb.valueChanged.connect(on_change)
    return sb


class StudioInspector(QFrame):
    """Two-tab docked inspector panel: Entity Properties + Outliner & Global Force Fields."""

    def __init__(
        self,
        world: PhysicsWorld,
        i18n: SettingsAndI18n,
        on_select: Callable[[str | None, int | None], None],
        on_modified: Callable[[], None],
        on_duplicate: Callable[[], None],
        on_delete: Callable[[], None],
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.setObjectName("inspectorPane")
        self.world = world
        self.i18n = i18n
        self.on_select = on_select
        self.on_modified = on_modified
        self.on_duplicate = on_duplicate
        self.on_delete = on_delete

        self._sel_kind: str | None = None
        self._sel_id: int | None = None
        self._suppress_global = False
        self._live_telemetry_label: QLabel | None = None

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(0)

        self.tabs = QTabWidget()
        root.addWidget(self.tabs)

        # ---- Tab 1: Selected Entity Properties ----
        self.prop_scroll = QScrollArea()
        self.prop_scroll.setWidgetResizable(True)
        self.prop_scroll.viewport().setObjectName("scrollContent")
        self.prop_container = QWidget()
        self.prop_container.setObjectName("scrollContent")
        self.prop_layout = QVBoxLayout(self.prop_container)
        self.prop_layout.setContentsMargins(10, 10, 10, 16)
        self.prop_layout.setSpacing(8)
        self.prop_scroll.setWidget(self.prop_container)
        self.tabs.addTab(self.prop_scroll, "")

        # ---- Tab 2: Outliner & Global Force Fields ----
        self.global_scroll = QScrollArea()
        self.global_scroll.setWidgetResizable(True)
        self.global_scroll.viewport().setObjectName("scrollContent")
        self.global_container = QWidget()
        self.global_container.setObjectName("scrollContent")
        self.global_layout = QVBoxLayout(self.global_container)
        self.global_layout.setContentsMargins(10, 10, 10, 16)
        self.global_layout.setSpacing(8)
        self.global_scroll.setWidget(self.global_container)
        self.tabs.addTab(self.global_scroll, "")

        self._build_global_tab()
        self.retranslate()

    def retranslate(self) -> None:
        L = self.i18n.L
        self.tabs.setTabText(0, L("物体与约束属性", "Inspector"))
        self.tabs.setTabText(1, L("大纲与全局力场", "Outliner && Fields"))
        self._retranslate_global_tab()
        self.refresh_outliner()
        self.rebuild_selection(self._sel_kind, self._sel_id)

    # ==================== TAB 2: OUTLINER & GLOBAL FORCE FIELDS ====================

    def _build_global_tab(self) -> None:
        lay = self.global_layout

        self.lbl_outliner = QLabel()
        self.lbl_outliner.setObjectName("sectionTitle")
        lay.addWidget(self.lbl_outliner)

        self.outliner = QListWidget()
        self.outliner.setMinimumHeight(145)
        self.outliner.setMaximumHeight(210)
        self.outliner.itemClicked.connect(self._on_outliner_clicked)
        lay.addWidget(self.outliner)

        # Gravity & Solver Card
        card_g = QFrame()
        card_g.setObjectName("cardBox")
        cg_l = QVBoxLayout(card_g)
        cg_l.setContentsMargins(10, 8, 10, 8)
        cg_l.setSpacing(6)
        self.lbl_sec_grav = QLabel()
        self.lbl_sec_grav.setObjectName("sectionTitle")
        cg_l.addWidget(self.lbl_sec_grav)

        fg = QFormLayout()
        fg.setSpacing(6)
        self.lbl_gx = QLabel()
        self.sp_gx = _dspin(0.0, -50.0, 50.0, 0.5, 2, lambda v: self._set_world("gravity_x", v))
        fg.addRow(self.lbl_gx, self.sp_gx)

        self.lbl_gy = QLabel()
        self.sp_gy = _dspin(-9.81, -50.0, 50.0, 0.5, 2, lambda v: self._set_world("gravity_y", v))
        fg.addRow(self.lbl_gy, self.sp_gy)

        self.lbl_drag = QLabel()
        self.sp_drag = _dspin(0.0, 0.0, 10.0, 0.05, 3, lambda v: self._set_world("linear_drag", v))
        fg.addRow(self.lbl_drag, self.sp_drag)

        self.lbl_rate = QLabel()
        self.cmb_rate = QComboBox()
        for sub, hz in ((36, "2160 Hz (36 sub)"), (60, "3600 Hz (60 sub)"), (90, "5400 Hz (90 sub)"), (120, "7200 Hz (120 sub)")):
            self.cmb_rate.addItem(hz, sub)
        self.cmb_rate.currentIndexChanged.connect(
            lambda: self._set_world("substeps", int(self.cmb_rate.currentData()))
        )
        fg.addRow(self.lbl_rate, self.cmb_rate)

        self.lbl_omega = QLabel()
        self.sp_omega = _dspin(0.0, -20.0, 20.0, 0.1, 2, lambda v: self._set_world("frame_omega", v))
        fg.addRow(self.lbl_omega, self.sp_omega)

        cg_l.addLayout(fg)
        lay.addWidget(card_g)

        # N-Body Gravity & Coulomb & Global EM
        card_f = QFrame()
        card_f.setObjectName("cardBox")
        cf_l = QVBoxLayout(card_f)
        cf_l.setContentsMargins(10, 8, 10, 8)
        cf_l.setSpacing(6)
        self.lbl_sec_em = QLabel()
        self.lbl_sec_em.setObjectName("sectionTitle")
        cf_l.addWidget(self.lbl_sec_em)

        self.chk_nbody = QCheckBox()
        self.chk_nbody.toggled.connect(lambda v: self._set_world("n_body_gravity", bool(v)))
        cf_l.addWidget(self.chk_nbody)

        fem = QFormLayout()
        fem.setSpacing(6)
        self.lbl_G = QLabel("G (N·m²/kg²)")
        self.sp_G = _dspin(8.0, 0.0, 200.0, 0.5, 2, lambda v: self._set_world("G", v))
        fem.addRow(self.lbl_G, self.sp_G)

        self.chk_coulomb = QCheckBox()
        self.chk_coulomb.toggled.connect(lambda v: self._set_world("coulomb_enabled", bool(v)))
        fem.addRow(self.chk_coulomb)

        self.lbl_ke = QLabel("ke (N·m²/C²)")
        self.sp_ke = _dspin(20.0, 0.0, 500.0, 1.0, 2, lambda v: self._set_world("k_coulomb", v))
        fem.addRow(self.lbl_ke, self.sp_ke)

        self.lbl_ex = QLabel("Global Ex (N/C)")
        self.sp_ex = _dspin(0.0, -100.0, 100.0, 0.5, 2, lambda v: self._set_world("electric_x", v))
        fem.addRow(self.lbl_ex, self.sp_ex)

        self.lbl_ey = QLabel("Global Ey (N/C)")
        self.sp_ey = _dspin(0.0, -100.0, 100.0, 0.5, 2, lambda v: self._set_world("electric_y", v))
        fem.addRow(self.lbl_ey, self.sp_ey)

        self.lbl_bz = QLabel("Global Bz (T)")
        self.sp_bz = _dspin(0.0, -50.0, 50.0, 0.25, 2, lambda v: self._set_world("magnetic_bz", v))
        fem.addRow(self.lbl_bz, self.sp_bz)

        cf_l.addLayout(fem)
        lay.addWidget(card_f)

        # Buoyancy & Lennard-Jones Card
        card_b = QFrame()
        card_b.setObjectName("cardBox")
        cb_l = QVBoxLayout(card_b)
        cb_l.setContentsMargins(10, 8, 10, 8)
        cb_l.setSpacing(6)
        self.lbl_sec_fl = QLabel()
        self.lbl_sec_fl.setObjectName("sectionTitle")
        cb_l.addWidget(self.lbl_sec_fl)

        self.chk_buoy = QCheckBox()
        self.chk_buoy.toggled.connect(lambda v: self._set_world("buoyancy_enabled", bool(v)))
        cb_l.addWidget(self.chk_buoy)

        ffl = QFormLayout()
        ffl.setSpacing(6)
        self.lbl_fl_y = QLabel()
        self.sp_fl_y = _dspin(1.5, -10.0, 10.0, 0.2, 2, lambda v: self._set_world("fluid_level_y", v))
        ffl.addRow(self.lbl_fl_y, self.sp_fl_y)

        self.lbl_fl_rho = QLabel()
        self.sp_fl_rho = _dspin(12.0, 0.1, 100.0, 1.0, 2, lambda v: self._set_world("fluid_density", v))
        ffl.addRow(self.lbl_fl_rho, self.sp_fl_rho)

        self.lbl_fl_drag = QLabel()
        self.sp_fl_drag = _dspin(0.0, 0.0, 10.0, 0.05, 3, lambda v: self._set_world("fluid_drag", v))
        ffl.addRow(self.lbl_fl_drag, self.sp_fl_drag)

        self.chk_lj = QCheckBox()
        self.chk_lj.toggled.connect(lambda v: self._set_world("lj_enabled", bool(v)))
        ffl.addRow(self.chk_lj)

        self.lbl_lj_e = QLabel("LJ ε (J)")
        self.sp_lj_e = _dspin(1.6, 0.05, 20.0, 0.1, 2, lambda v: self._set_world("lj_epsilon", v))
        ffl.addRow(self.lbl_lj_e, self.sp_lj_e)

        self.lbl_lj_s = QLabel("LJ σ (m)")
        self.sp_lj_s = _dspin(0.44, 0.1, 2.0, 0.02, 3, lambda v: self._set_world("lj_sigma", v))
        ffl.addRow(self.lbl_lj_s, self.sp_lj_s)

        cb_l.addLayout(ffl)
        lay.addWidget(card_b)
        lay.addStretch(1)

    def _retranslate_global_tab(self) -> None:
        L = self.i18n.L
        self.lbl_outliner.setText(L("场景对象大纲", "SCENE OUTLINER"))
        self.lbl_sec_grav.setText(L("重力场、空气阻力与求解器", "GRAVITY, DRAG & SOLVER"))
        self.lbl_gx.setText(L("水平重力 gx (m/s²)", "Gravity gx (m/s²)"))
        self.lbl_gy.setText(L("竖直重力 gy (m/s²)", "Gravity gy (m/s²)"))
        self.lbl_drag.setText(L("空气阻尼 (默认 0)", "Air Drag (0=ideal)"))
        self.lbl_rate.setText(L("RATTLE 求解频率", "RATTLE Solver Rate"))
        self.lbl_omega.setText(L("旋转参考系 Ω (rad/s)", "Rotating Frame Ω"))
        self.lbl_sec_em.setText(L("万有引力、库仑与全局电磁场", "N-BODY, COULOMB & GLOBAL EM"))
        self.chk_nbody.setText(L("启用 N 体万有引力 (1/r²)", "Enable N-Body Gravity (1/r²)"))
        self.chk_coulomb.setText(L("启用库仑静电力 (1/r²)", "Enable Coulomb Force (1/r²)"))
        self.lbl_sec_fl.setText(L("阿基米德浮力与分子动力学", "BUOYANCY & LENNARD-JONES"))
        self.chk_buoy.setText(L("启用阿基米德静浮力", "Enable Archimedes Buoyancy"))
        self.lbl_fl_y.setText(L("液面高度 y (m)", "Fluid Level y (m)"))
        self.lbl_fl_rho.setText(L("流体密度 ρ (kg/m²)", "Fluid Density ρ"))
        self.lbl_fl_drag.setText(L("流体阻力 (默认 0)", "Fluid Drag (0=ideal)"))
        self.chk_lj.setText(L("启用 Lennard-Jones 12-6 势", "Enable Lennard-Jones 12-6"))

    def sync_global_fields(self) -> None:
        self._suppress_global = True
        w = self.world
        self.sp_gx.setValue(w.gravity_x)
        self.sp_gy.setValue(w.gravity_y)
        self.sp_drag.setValue(w.linear_drag)
        idx = self.cmb_rate.findData(w.substeps)
        if idx >= 0:
            self.cmb_rate.setCurrentIndex(idx)
        self.sp_omega.setValue(w.frame_omega)
        self.chk_nbody.setChecked(w.n_body_gravity)
        self.sp_G.setValue(w.G)
        self.chk_coulomb.setChecked(w.coulomb_enabled)
        self.sp_ke.setValue(w.k_coulomb)
        self.sp_ex.setValue(w.electric_x)
        self.sp_ey.setValue(w.electric_y)
        self.sp_bz.setValue(w.magnetic_bz)
        self.chk_buoy.setChecked(w.buoyancy_enabled)
        self.sp_fl_y.setValue(w.fluid_level_y)
        self.sp_fl_rho.setValue(w.fluid_density)
        self.sp_fl_drag.setValue(w.fluid_drag)
        self.chk_lj.setChecked(w.lj_enabled)
        self.sp_lj_e.setValue(w.lj_epsilon)
        self.sp_lj_s.setValue(w.lj_sigma)
        self._suppress_global = False

    def _set_world(self, attr: str, value: Any) -> None:
        if self._suppress_global:
            return
        setattr(self.world, attr, value)
        self.world.capture_authored_state()
        self.on_modified()

    def refresh_outliner(self) -> None:
        self.outliner.blockSignals(True)
        self.outliner.clear()
        L = self.i18n.L

        for b in self.world.bodies:
            tag = "●" if b.type == "dynamic" else "■"
            item = QListWidgetItem(f"{tag} {b.name}")
            item.setData(Qt.ItemDataRole.UserRole, ("body", b.id))
            self.outliner.addItem(item)
            if self._sel_kind == "body" and self._sel_id == b.id:
                item.setSelected(True)
        for fz in self.world.fields:
            item = QListWidgetItem(f"◈ [{L('场区', 'Field')}] {fz.name}")
            item.setData(Qt.ItemDataRole.UserRole, ("field", fz.id))
            self.outliner.addItem(item)
            if self._sel_kind == "field" and self._sel_id == fz.id:
                item.setSelected(True)
        for rs in self.world.ray_sources:
            item = QListWidgetItem(f"✦ [{L('光源', 'Optics')}] {rs.name}")
            item.setData(Qt.ItemDataRole.UserRole, ("optics", rs.id))
            self.outliner.addItem(item)
            if self._sel_kind == "optics" and self._sel_id == rs.id:
                item.setSelected(True)
        for c in self.world.constraints:
            item = QListWidgetItem(f"⛓ [{c.kind}] {c.name}")
            item.setData(Qt.ItemDataRole.UserRole, ("constraint", c.id))
            self.outliner.addItem(item)
            if self._sel_kind == "constraint" and self._sel_id == c.id:
                item.setSelected(True)
        self.outliner.blockSignals(False)

    def _on_outliner_clicked(self, item: QListWidgetItem) -> None:
        data = item.data(Qt.ItemDataRole.UserRole)
        if data:
            self.on_select(data[0], data[1])

    # ==================== TAB 1: DYNAMIC ENTITY INSPECTOR ====================

    def _clear_prop_layout(self) -> None:
        self._live_telemetry_label = None
        while self.prop_layout.count():
            item = self.prop_layout.takeAt(0)
            w = item.widget()
            if w is not None:
                w.deleteLater()
            elif item.layout() is not None:
                self._delete_layout(item.layout())

    def _delete_layout(self, layout: Any) -> None:
        while layout.count():
            it = layout.takeAt(0)
            if it.widget() is not None:
                it.widget().deleteLater()
            elif it.layout() is not None:
                self._delete_layout(it.layout())

    def rebuild_selection(self, kind: str | None, obj_id: int | None) -> None:
        self._sel_kind = kind
        self._sel_id = obj_id
        self._clear_prop_layout()
        self.prop_scroll.verticalScrollBar().setValue(0)
        self.refresh_outliner()

        L = self.i18n.L
        if kind == "body" and obj_id is not None:
            b = self.world.get_body_by_id(obj_id)
            if b is not None:
                self._build_body_editor(b)
                self.update_live_telemetry()
                return
        elif kind == "field" and obj_id is not None:
            fz = self.world.get_field_by_id(obj_id)
            if fz is not None:
                self._build_field_editor(fz)
                return
        elif kind == "optics" and obj_id is not None:
            rs = self.world.get_ray_source_by_id(obj_id)
            if rs is not None:
                self._build_optics_editor(rs)
                return
        elif kind == "constraint" and obj_id is not None:
            c = self.world.get_constraint_by_id(obj_id)
            if c is not None:
                self._build_constraint_editor(c)
                self.update_live_telemetry()
                return

        # Empty selection state
        hint = QLabel(
            L(
                "请在画布或场景大纲中点击任意刚体、电磁场区、光学光源或约束铰链，即可在此实时检视和编辑物理参数。",
                "Click any body, EM field zone, optical ray source, or kinematic joint on the canvas or outliner to inspect and edit its SI parameters.",
            )
        )
        hint.setObjectName("mutedLabel")
        hint.setWordWrap(True)
        self.prop_layout.addWidget(hint)
        self.prop_layout.addStretch(1)

    def _make_card(self, title: str) -> tuple[QFrame, QVBoxLayout]:
        card = QFrame()
        card.setObjectName("cardBox")
        lay = QVBoxLayout(card)
        lay.setContentsMargins(10, 8, 10, 8)
        lay.setSpacing(6)
        lbl = QLabel(title)
        lbl.setObjectName("sectionTitle")
        lay.addWidget(lbl)
        self.prop_layout.addWidget(card)
        return card, lay

    def _build_body_editor(self, b: RigidBody) -> None:
        L = self.i18n.L
        prec = int(self.i18n.settings.get("precision", 3))

        # 1. Identity & Action Buttons
        _, lay_id = self._make_card(L("对象身份与运动学类型", "IDENTITY & KINEMATICS"))
        ed_name = QLineEdit(b.name)
        def _rename(txt: str) -> None:
            b.name = txt
            self.refresh_outliner()
            self.on_modified()
        ed_name.textEdited.connect(_rename)
        lay_id.addWidget(ed_name)

        cmb_type = QComboBox()
        cmb_type.addItem(L("动态物体 (Dynamic)", "Dynamic Body"), "dynamic")
        cmb_type.addItem(L("静态固定 (Static)", "Static Fixed"), "static")
        cmb_type.setCurrentIndex(0 if b.type == "dynamic" else 1)
        def _set_type() -> None:
            b.type = str(cmb_type.currentData())
            if b.type == "static":
                b.vx = b.vy = b.omega = 0.0
            b.update_mass_properties()
            self.world.capture_authored_state()
            self.on_modified()
        cmb_type.currentIndexChanged.connect(_set_type)
        lay_id.addWidget(cmb_type)

        btn_row = QHBoxLayout()
        btn_dup = QPushButton(L("复制 (Ctrl+D)", "Duplicate"))
        btn_dup.clicked.connect(self.on_duplicate)
        btn_del = QPushButton(L("删除 (Del)", "Delete"))
        btn_del.setObjectName("dangerBtn")
        btn_del.clicked.connect(self.on_delete)
        btn_row.addWidget(btn_dup)
        btn_row.addWidget(btn_del)
        lay_id.addLayout(btn_row)

        # 2. Live SI Telemetry Card
        _, lay_tel = self._make_card(L("实时物理遥测 (SI)", "LIVE SI TELEMETRY"))
        self._live_telemetry_label = QLabel()
        self._live_telemetry_label.setObjectName("telemetryReadout")
        self._live_telemetry_label.setWordWrap(True)
        lay_tel.addWidget(self._live_telemetry_label)

        # 3. Pose & Geometry
        _, lay_geo = self._make_card(L("空间位姿与几何尺寸", "POSE & GEOMETRY"))
        f_geo = QFormLayout()
        f_geo.setSpacing(5)

        def _upd_body(attr: str, val: Any, rebuild: bool = False) -> None:
            setattr(b, attr, val)
            if rebuild:
                b.rebuild_geometry()
            else:
                b.update_world_transform()
            self.world.capture_authored_state()
            self.on_modified()

        f_geo.addRow("X (m)", _dspin(b.x, -200, 200, 0.1, prec, lambda v: _upd_body("x", v)))
        f_geo.addRow("Y (m)", _dspin(b.y, -200, 200, 0.1, prec, lambda v: _upd_body("y", v)))
        f_geo.addRow(
            L("倾角 θ (°)", "Angle θ (°)"),
            _dspin(math.degrees(b.angle), -360, 360, 1.0, 1, lambda v: _upd_body("angle", math.radians(v))),
        )
        if b.shape in ("box", "wedge", "conveyor"):
            f_geo.addRow(L("宽度 W (m)", "Width W"), _dspin(b.width, 0.1, 60.0, 0.1, 2, lambda v: _upd_body("width", v, True)))
            f_geo.addRow(L("高度 H (m)", "Height H"), _dspin(b.height, 0.1, 60.0, 0.1, 2, lambda v: _upd_body("height", v, True)))
        if b.shape in ("circle", "particle", "polygon", "arc"):
            f_geo.addRow(L("半径 R (m)", "Radius R"), _dspin(b.radius, 0.05, 30.0, 0.05, 2, lambda v: _upd_body("radius", v, True)))
        if b.shape == "circle":
            chk_hollow = QCheckBox(L("空心薄环 (I = mR²)", "Hollow Hoop (I = mR²)"))
            chk_hollow.setChecked(b.hollow)
            chk_hollow.toggled.connect(lambda v: _upd_body("hollow", bool(v), True))
            f_geo.addRow(chk_hollow)
        if b.shape == "arc":
            f_geo.addRow(
                L("起始角 (°)", "Arc Start (°)"),
                _dspin(math.degrees(b.arc_start), -360, 360, 5.0, 1, lambda v: _upd_body("arc_start", math.radians(v), True)),
            )
            f_geo.addRow(
                L("张角 (°)", "Arc Sweep (°)"),
                _dspin(math.degrees(b.arc_sweep), 10, 360, 5.0, 1, lambda v: _upd_body("arc_sweep", math.radians(v), True)),
            )
        if b.shape == "conveyor":
            f_geo.addRow(L("带速 v_b (m/s)", "Belt Speed v_b"), _dspin(b.belt_speed, -30, 30, 0.25, 2, lambda v: _upd_body("belt_speed", v)))
            f_geo.addRow(L("带加速度 a_b", "Belt Accel a_b"), _dspin(b.belt_accel, -20, 20, 0.2, 2, lambda v: _upd_body("belt_accel", v)))
        lay_geo.addLayout(f_geo)

        # 4. Velocity & Angular Velocity
        if b.type == "dynamic":
            _, lay_v = self._make_card(L("初速度与角速度", "VELOCITY & SPIN"))
            fv = QFormLayout()
            fv.setSpacing(5)
            fv.addRow("vx (m/s)", _dspin(b.vx, -200, 200, 0.5, prec, lambda v: _upd_body("vx", v)))
            fv.addRow("vy (m/s)", _dspin(b.vy, -200, 200, 0.5, prec, lambda v: _upd_body("vy", v)))
            fv.addRow("ω (rad/s)", _dspin(b.omega, -100, 100, 0.5, 2, lambda v: _upd_body("omega", v)))
            btn_zero = QPushButton(L("速度清零", "Zero Velocity"))
            def _zero_v() -> None:
                b.vx = b.vy = b.omega = 0.0
                self.world.capture_authored_state()
                self.rebuild_selection("body", b.id)
                self.on_modified()
            btn_zero.clicked.connect(_zero_v)
            lay_v.addLayout(fv)
            lay_v.addWidget(btn_zero)

        # 5. Material, Mass, Friction & Restitution
        _, lay_m = self._make_card(L("材质、质量与摩擦碰撞", "MATERIAL, MASS & COLLISION"))
        fm = QFormLayout()
        fm.setSpacing(5)
        cmb_mat = QComboBox()
        for mid, mdata in MATERIALS.items():
            cmb_mat.addItem(self.i18n.material_name(mid, mdata["name"]), mid)
        midx = cmb_mat.findData(b.material)
        if midx >= 0:
            cmb_mat.setCurrentIndex(midx)
        def _set_mat() -> None:
            b.apply_material(str(cmb_mat.currentData()))
            self.world.capture_authored_state()
            self.rebuild_selection("body", b.id)
            self.on_modified()
        cmb_mat.currentIndexChanged.connect(_set_mat)
        fm.addRow(L("材质预设", "Material"), cmb_mat)

        def _set_mass(v: float) -> None:
            b.custom_mass = True
            b.mass = max(0.01, v)
            b.update_mass_properties()
            self.world.capture_authored_state()
            self.on_modified()

        fm.addRow(L("质量 m (kg)", "Mass m (kg)"), _dspin(b.mass, 0.01, 5000.0, 0.5, 2, _set_mass))
        fm.addRow("μs", _dspin(b.mu_static, 0.0, 2.0, 0.05, 2, lambda v: _upd_body("mu_static", v)))
        fm.addRow("μk", _dspin(b.mu_dynamic, 0.0, 2.0, 0.05, 2, lambda v: _upd_body("mu_dynamic", v)))
        fm.addRow(L("恢复系数 e", "Restitution e"), _dspin(b.restitution, 0.0, 1.0, 0.05, 2, lambda v: _upd_body("restitution", v)))

        chk_lock = QCheckBox(L("锁定自转 (纯平动)", "Lock Rotation"))
        chk_lock.setChecked(b.lock_rotation)
        chk_lock.toggled.connect(lambda v: (_upd_body("lock_rotation", bool(v)), b.update_mass_properties()))
        fm.addRow(chk_lock)

        chk_stick = QCheckBox(L("碰撞自动固接 (完全非弹性)", "Stick on Impact (Inelastic)"))
        chk_stick.setChecked(b.stick_on_hit)
        chk_stick.toggled.connect(lambda v: _upd_body("stick_on_hit", bool(v)))
        fm.addRow(chk_stick)
        lay_m.addLayout(fm)

        # 6. Electromagnetism, Optics & Waves
        _, lay_phy = self._make_card(L("电磁、光学与波动属性", "EM, OPTICS & WAVES"))
        fp = QFormLayout()
        fp.setSpacing(5)
        fp.addRow(L("带电量 q (C)", "Charge q (C)"), _dspin(b.charge, -100, 100, 0.5, 2, lambda v: _upd_body("charge", v)))

        chk_cond = QCheckBox(L("切割磁感线导体棒 (BLv)", "Conducting Rod (BLv)"))
        chk_cond.setChecked(b.is_conductor)
        def _tog_cond(v: bool) -> None:
            b.is_conductor = bool(v)
            self.world.capture_authored_state()
            self.rebuild_selection("body", b.id)
            self.on_modified()
        chk_cond.toggled.connect(_tog_cond)
        fp.addRow(chk_cond)
        if b.is_conductor:
            fp.addRow(L("有效棒长 L (m)", "Rod Length L"), _dspin(b.conductor_length, 0.1, 20.0, 0.2, 2, lambda v: _upd_body("conductor_length", v)))
            fp.addRow(L("电阻 R (Ω)", "Resistance R"), _dspin(b.resistance, 0.05, 100.0, 0.1, 2, lambda v: _upd_body("resistance", v)))
            fp.addRow(L("回路编号", "Circuit Group"), _ispin(b.circuit_group, 0, 10, 1, lambda v: _upd_body("circuit_group", v)))
            fp.addRow(L("电容 C (F)", "Capacitor C"), _dspin(b.capacitor_c, 0.0, 10.0, 0.1, 2, lambda v: _upd_body("capacitor_c", v)))
            fp.addRow(L("初压 U₀ (V)", "Init Voltage U₀"), _dspin(b.capacitor_voltage, -100, 100, 1.0, 1, lambda v: (_upd_body("capacitor_voltage", v), setattr(b, "cap_u", v))))

        cmb_opt = QComboBox()
        for om, zh, en in (
            ("none", "无光学属性", "None"),
            ("glass", "折射介质 (玻璃/棱镜)", "Refractive Glass"),
            ("mirror", "全反射镜面", "Reflective Mirror"),
            ("absorber", "吸光屏 (黑体)", "Absorber Screen"),
        ):
            cmb_opt.addItem(L(zh, en), om)
        oidx = cmb_opt.findData(b.optical_mode)
        if oidx >= 0:
            cmb_opt.setCurrentIndex(oidx)
        def _set_opt() -> None:
            b.optical_mode = str(cmb_opt.currentData())
            self.world.capture_authored_state()
            self.rebuild_selection("body", b.id)
            self.on_modified()
        cmb_opt.currentIndexChanged.connect(_set_opt)
        fp.addRow(L("光学材质", "Optical Mode"), cmb_opt)
        if b.optical_mode == "glass":
            fp.addRow(L("折射率 n₀", "Index n₀"), _dspin(b.refractive_index, 1.0, 3.0, 0.02, 3, lambda v: _upd_body("refractive_index", v)))
            fp.addRow(L("柯西色散 Δn", "Dispersion Δn"), _dspin(b.dispersion, 0.0, 0.3, 0.005, 3, lambda v: _upd_body("dispersion", v)))
            if b.shape == "box":
                cmb_lens = QComboBox()
                for lt, zh, en in (("none", "平直玻璃砖", "Flat Slab"), ("biconvex", "双凸会聚透镜", "Biconvex Lens"), ("biconcave", "双凹发散透镜", "Biconcave Lens")):
                    cmb_lens.addItem(L(zh, en), lt)
                lidx = cmb_lens.findData(b.lens_type)
                if lidx >= 0:
                    cmb_lens.setCurrentIndex(lidx)
                cmb_lens.currentIndexChanged.connect(lambda: _upd_body("lens_type", str(cmb_lens.currentData())))
                fp.addRow(L("球面透镜", "Lens Shape"), cmb_lens)
                if b.lens_type != "none":
                    fp.addRow(L("曲率半径 R", "Lens Radius R"), _dspin(b.lens_radius, 0.8, 20.0, 0.2, 2, lambda v: _upd_body("lens_radius", v)))

        fp.addRow(L("马格努斯系数", "Magnus Coeff"), _dspin(b.magnus_coeff, 0.0, 2.0, 0.02, 3, lambda v: _upd_body("magnus_coeff", v)))
        lay_phy.addLayout(fp)

        # 7. External Forces List
        _, lay_f = self._make_card(L(f"外力列表 ({len(b.forces)})", f"EXTERNAL FORCES ({len(b.forces)})"))
        for f in list(b.forces):
            row_f = QHBoxLayout()
            row_f.addWidget(QLabel(f"{f.name}: ({f.fx:.1f}, {f.fy:.1f}) N"))
            btn_rm = QPushButton("×")
            btn_rm.setFixedWidth(26)
            def _rm_f(fid: int = f.id) -> None:
                b.remove_force(fid)
                self.world.capture_authored_state()
                self.rebuild_selection("body", b.id)
                self.on_modified()
            btn_rm.clicked.connect(_rm_f)
            row_f.addWidget(btn_rm)
            lay_f.addLayout(row_f)
        btn_add_f = QPushButton(L("+ 添加恒定外力 (10 N)", "+ Add External Force (10 N)"))
        def _add_f() -> None:
            b.add_force({"name": f"外力 F_{len(b.forces)+1}", "fx": 10.0, "fy": 0.0})
            self.i18n.translate_world_entities(self.world)
            self.world.capture_authored_state()
            self.rebuild_selection("body", b.id)
            self.on_modified()
        btn_add_f.clicked.connect(_add_f)
        lay_f.addWidget(btn_add_f)

        self.prop_layout.addStretch(1)

    def _build_field_editor(self, fz: FieldZone) -> None:
        L = self.i18n.L
        _, lay = self._make_card(L("有界电磁场区参数", "BOUNDED EM FIELD ZONE"))

        def _upd(attr: str, val: Any) -> None:
            setattr(fz, attr, val)
            self.world.capture_authored_state()
            self.on_modified()

        ed = QLineEdit(fz.name)
        ed.textEdited.connect(lambda t: (setattr(fz, "name", t), self.refresh_outliner(), self.on_modified()))
        lay.addWidget(ed)

        fm = QFormLayout()
        fm.setSpacing(6)
        fm.addRow("X (m)", _dspin(fz.x, -100, 100, 0.2, 2, lambda v: _upd("x", v)))
        fm.addRow("Y (m)", _dspin(fz.y, -100, 100, 0.2, 2, lambda v: _upd("y", v)))
        if fz.shape == "circle":
            fm.addRow(L("半径 R", "Radius R"), _dspin(fz.radius, 0.3, 40, 0.2, 2, lambda v: _upd("radius", v)))
        else:
            fm.addRow(L("宽度 W", "Width W"), _dspin(fz.width, 0.2, 60, 0.2, 2, lambda v: _upd("width", v)))
            fm.addRow(L("高度 H", "Height H"), _dspin(fz.height, 0.2, 60, 0.2, 2, lambda v: _upd("height", v)))
        fm.addRow("Ex (N/C)", _dspin(fz.ex, -200, 200, 0.5, 2, lambda v: _upd("ex", v)))
        fm.addRow("Ey (N/C)", _dspin(fz.ey, -200, 200, 0.5, 2, lambda v: _upd("ey", v)))
        fm.addRow("Bz (T)", _dspin(fz.bz, -50, 50, 0.25, 2, lambda v: _upd("bz", v)))
        fm.addRow("∂Bz/∂x", _dspin(fz.grad_bx, -20, 20, 0.1, 2, lambda v: _upd("grad_bx", v)))
        fm.addRow("∂Bz/∂y", _dspin(fz.grad_by, -20, 20, 0.1, 2, lambda v: _upd("grad_by", v)))

        cmb_w = QComboBox()
        cmb_w.addItem(L("稳恒直流 (DC)", "Constant (DC)"), "constant")
        cmb_w.addItem(L("正弦交变 (RF AC)", "Sine (RF AC)"), "sine")
        cmb_w.setCurrentIndex(1 if fz.waveform == "sine" else 0)
        cmb_w.currentIndexChanged.connect(lambda: _upd("waveform", str(cmb_w.currentData())))
        fm.addRow(L("波形", "Waveform"), cmb_w)
        fm.addRow(L("频率 f (Hz)", "Freq f (Hz)"), _dspin(fz.freq, 0.0, 50.0, 0.05, 4, lambda v: _upd("freq", v)))
        fm.addRow(L("初相 φ (°)", "Phase φ (°)"), _dspin(fz.phase_deg, -360, 360, 5.0, 1, lambda v: _upd("phase_deg", v)))
        lay.addLayout(fm)

        btn_del = QPushButton(L("删除场区 (Del)", "Delete Field"))
        btn_del.setObjectName("dangerBtn")
        btn_del.clicked.connect(self.on_delete)
        lay.addWidget(btn_del)
        self.prop_layout.addStretch(1)

    def _build_optics_editor(self, rs: RaySource) -> None:
        L = self.i18n.L
        _, lay = self._make_card(L("光学光源参数", "OPTICAL RAY SOURCE"))

        def _upd(attr: str, val: Any) -> None:
            setattr(rs, attr, val)
            self.world.capture_authored_state()
            self.on_modified()

        ed = QLineEdit(rs.name)
        ed.textEdited.connect(lambda t: (setattr(rs, "name", t), self.refresh_outliner(), self.on_modified()))
        lay.addWidget(ed)

        fm = QFormLayout()
        fm.setSpacing(6)
        fm.addRow("X (m)", _dspin(rs.x, -100, 100, 0.1, 2, lambda v: _upd("x", v)))
        fm.addRow("Y (m)", _dspin(rs.y, -100, 100, 0.1, 2, lambda v: _upd("y", v)))
        fm.addRow(
            L("发射角 (°)", "Angle (°)"),
            _dspin(math.degrees(rs.angle), -360, 360, 1.0, 1, lambda v: _upd("angle", math.radians(v))),
        )
        cmb_m = QComboBox()
        for mkey, zh, en in (
            ("single", "单束激光", "Single Laser"),
            ("parallel", "平行准直光束", "Parallel Bundle"),
            ("fan", "点光源扇形光", "Point Fan"),
            ("white", "太阳白光 (7λ色散)", "White Light (7λ)"),
        ):
            cmb_m.addItem(L(zh, en), mkey)
        idx = cmb_m.findData(rs.mode)
        if idx >= 0:
            cmb_m.setCurrentIndex(idx)
        cmb_m.currentIndexChanged.connect(lambda: _upd("mode", str(cmb_m.currentData())))
        fm.addRow(L("光束模式", "Beam Mode"), cmb_m)
        fm.addRow(L("光线数量", "Ray Count"), _ispin(rs.ray_count, 1, 25, 1, lambda v: _upd("ray_count", v)))
        fm.addRow(L("孔径/张角", "Spread"), _dspin(rs.spread, 0.05, 10.0, 0.1, 2, lambda v: _upd("spread", v)))
        fm.addRow(L("波长 λ (nm)", "Wavelength (nm)"), _dspin(rs.wavelength_nm, 380, 720, 10, 0, lambda v: _upd("wavelength_nm", v)))
        fm.addRow(L("最大反射次", "Max Bounces"), _ispin(rs.max_bounces, 1, 32, 1, lambda v: _upd("max_bounces", v)))
        lay.addLayout(fm)

        btn_del = QPushButton(L("删除光源 (Del)", "Delete Ray Source"))
        btn_del.setObjectName("dangerBtn")
        btn_del.clicked.connect(self.on_delete)
        lay.addWidget(btn_del)
        self.prop_layout.addStretch(1)

    def _build_constraint_editor(self, c: Any) -> None:
        L = self.i18n.L
        _, lay = self._make_card(L(f"约束属性 [{c.kind}]", f"CONSTRAINT [{c.kind.upper()}]"))

        def _upd(attr: str, val: Any) -> None:
            setattr(c, attr, val)
            self.world.capture_authored_state()
            self.on_modified()

        ed = QLineEdit(c.name)
        ed.textEdited.connect(lambda t: (setattr(c, "name", t), self.refresh_outliner(), self.on_modified()))
        lay.addWidget(ed)

        self._live_telemetry_label = QLabel()
        self._live_telemetry_label.setObjectName("telemetryReadout")
        lay.addWidget(self._live_telemetry_label)

        fm = QFormLayout()
        fm.setSpacing(6)
        if c.kind == "spring":
            fm.addRow(L("劲度 k (N/m)", "Stiffness k"), _dspin(c.stiffness, 0.1, 2000, 2.0, 2, lambda v: _upd("stiffness", v)))
            fm.addRow(L("原长 L₀ (m)", "Rest Length L₀"), _dspin(c.rest_length, 0.01, 50, 0.1, 3, lambda v: _upd("rest_length", v)))
            fm.addRow(L("阻尼 c (0=无损)", "Damping c"), _dspin(c.damping, 0.0, 50, 0.1, 2, lambda v: _upd("damping", v)))
        elif c.kind == "rod":
            fm.addRow(L("杆/绳长 L (m)", "Length L (m)"), _dspin(c.length, 0.05, 50, 0.1, 3, lambda v: _upd("length", v)))
            chk = QCheckBox(L("单向松弛轻绳 (不承压)", "Unilateral Rope (Slack)"))
            chk.setChecked(c.rope_only)
            chk.toggled.connect(lambda v: _upd("rope_only", bool(v)))
            fm.addRow(chk)
        elif c.kind == "pin":
            fm.addRow(L("扭簧 kθ", "Torsion kθ"), _dspin(c.torsion_stiffness, 0, 500, 2.0, 2, lambda v: _upd("torsion_stiffness", v)))
            fm.addRow(L("扭转阻尼", "Torsion Damp"), _dspin(c.torsion_damping, 0, 50, 0.1, 2, lambda v: _upd("torsion_damping", v)))
            chk_m = QCheckBox(L("启用驱动马达", "Enable Motor"))
            chk_m.setChecked(c.motor_enabled)
            chk_m.toggled.connect(lambda v: _upd("motor_enabled", bool(v)))
            fm.addRow(chk_m)
            fm.addRow(L("目标角速 ω", "Motor ω"), _dspin(c.motor_speed, -30, 30, 0.5, 2, lambda v: _upd("motor_speed", v)))
        elif c.kind == "pulley":
            fm.addRow(L("绳总长 L (m)", "Rope Length L"), _dspin(c.total_length, 0.2, 60, 0.1, 3, lambda v: _upd("total_length", v)))
            fm.addRow(L("滑轮倍率", "Pulley Ratio"), _dspin(c.ratio, 0.25, 4.0, 0.25, 2, lambda v: _upd("ratio", v)))
        elif c.kind == "prismatic":
            chk_lr = QCheckBox(L("锁定转动", "Lock Rotation"))
            chk_lr.setChecked(c.lock_rotation)
            chk_lr.toggled.connect(lambda v: _upd("lock_rotation", bool(v)))
            fm.addRow(chk_lr)
            fm.addRow(L("导轨长度 (m)", "Guide Length"), _dspin(c.guide_length, 0.5, 40, 0.5, 2, lambda v: _upd("guide_length", v)))
        elif c.kind == "gear":
            fm.addRow(L("传动比", "Gear Ratio"), _dspin(c.ratio, -10, 10, 0.1, 3, lambda v: _upd("ratio", v)))
        elif c.kind == "weld":
            fm.addRow(L("断裂力阈值 (0=不破)", "Break Force"), _dspin(c.break_force, 0, 5000, 10, 1, lambda v: _upd("break_force", v)))
        lay.addLayout(fm)

        btn_del = QPushButton(L("删除约束 (Del)", "Delete Constraint"))
        btn_del.setObjectName("dangerBtn")
        btn_del.clicked.connect(self.on_delete)
        lay.addWidget(btn_del)
        self.prop_layout.addStretch(1)

    def update_live_telemetry(self) -> None:
        if self._live_telemetry_label is None:
            return
        fmt = self.i18n.fmt
        L = self.i18n.L
        if self._sel_kind == "body" and self._sel_id is not None:
            b = self.world.get_body_by_id(self._sel_id)
            if b is None:
                return
            spd = math.hypot(b.vx, b.vy)
            acc = math.hypot(b.ax, b.ay)
            ek = b.kinetic_energy()
            lines = [
                f"{L('位置', 'Pos')}: ({fmt(b.x)}, {fmt(b.y)}) m   θ={math.degrees(b.angle):.1f}°",
                f"|v| = {fmt(spd)} m/s   |a| = {fmt(acc)} m/s²",
                f"Ek = {fmt(ek)} J   N = {fmt(b.contact_normal_mag)} N   f = {fmt(b.contact_friction_mag)} N",
            ]
            if b.relative_slip_dist > 1e-4:
                lines.append(f"{L('相对划痕 Δs', 'Slip Scratch Δs')} = {fmt(b.relative_slip_dist)} m")
            if b.is_conductor:
                extra = f"I = {fmt(b.induced_current)} A   F_A = {fmt(b.ampere_force_mag)} N"
                if b.capacitor_c > 0.0:
                    extra += f"   Uc = {fmt(b.cap_u)} V"
                lines.append(extra)
            self._live_telemetry_label.setText("\n".join(lines))
        elif self._sel_kind == "constraint" and self._sel_id is not None:
            c = self.world.get_constraint_by_id(self._sel_id)
            if c is None:
                return
            if c.kind == "pulley":
                self._live_telemetry_label.setText(f"{L('绳张力 T', 'Tension T')} = {fmt(c.tension)} N")
            elif c.kind == "rod":
                self._live_telemetry_label.setText(f"{L('轴力 T', 'Axial Force')} = {fmt(c.tension_force)} N")
            elif c.kind == "spring":
                self._live_telemetry_label.setText(f"{L('弹力 F', 'Spring Force')} = {fmt(c.current_force)} N")
            elif c.kind == "prismatic":
                self._live_telemetry_label.setText(f"{L('导轨法向力 N', 'Guide Normal N')} = {fmt(c.normal_force)} N")
            elif c.kind in ("pin", "weld"):
                self._live_telemetry_label.setText(f"{L('支反力 R', 'Reaction R')} = {fmt(c.reaction_force)} N")
            elif c.kind == "gear":
                self._live_telemetry_label.setText(f"{L('传递力矩 τ', 'Torque τ')} = {fmt(c.transmitted_torque)} N·m")
