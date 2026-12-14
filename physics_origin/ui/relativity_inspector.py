"""Right-Hand 2-Tab Native Qt 6 Inspector for the Relativistic Physics Realm."""

from __future__ import annotations

import math
from typing import Any, Callable

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QAbstractSpinBox,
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

from ..relativity.world import RelativisticBody, RelativisticWorld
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


class RelativityInspector(QFrame):
    """Two-tab docked inspector for Relativistic Objects + Spacetime Metric & Cosmology."""

    def __init__(
        self,
        world: RelativisticWorld,
        i18n: SettingsAndI18n,
        on_select: Callable[[int | None], None],
        on_modified: Callable[[], None],
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.setObjectName("inspectorPane")
        self.world = world
        self.i18n = i18n
        self.on_select = on_select
        self.on_modified = on_modified
        self._sel_id: int | None = None
        self._suppress_global = False
        self._live_tel_lbl: QLabel | None = None

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        self.tabs = QTabWidget()
        root.addWidget(self.tabs)

        # Tab 1: Relativistic Object Inspector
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

        # Tab 2: Outliner & Spacetime Metric Parameters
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

    def _build_global_tab(self) -> None:
        lay = self.global_layout
        self.lbl_out = QLabel()
        self.lbl_out.setObjectName("sectionTitle")
        lay.addWidget(self.lbl_out)

        self.outliner = QListWidget()
        self.outliner.setMinimumHeight(140)
        self.outliner.setMaximumHeight(210)
        self.outliner.itemClicked.connect(self._on_outliner_click)
        lay.addWidget(self.outliner)

        card = QFrame()
        card.setObjectName("cardBox")
        cl = QVBoxLayout(card)
        cl.setContentsMargins(10, 8, 10, 8)
        cl.setSpacing(6)
        self.lbl_sec_metric = QLabel()
        self.lbl_sec_metric.setObjectName("sectionTitle")
        cl.addWidget(self.lbl_sec_metric)

        fm = QFormLayout()
        fm.setSpacing(6)
        self.lbl_ts = QLabel()
        self.sp_ts = _dspin(1.0, 0.05, 150.0, 1.0, 2, lambda v: self._set_w("time_scale", v))
        fm.addRow(self.lbl_ts, self.sp_ts)

        self.lbl_sub = QLabel()
        self.sp_sub = QSpinBox()
        self.sp_sub.setRange(8, 120)
        self.sp_sub.setValue(32)
        self.sp_sub.setButtonSymbols(QAbstractSpinBox.ButtonSymbols.NoButtons)
        self.sp_sub.valueChanged.connect(lambda v: self._set_w("substeps", int(v)))
        fm.addRow(self.lbl_sub, self.sp_sub)

        self.lbl_bz = QLabel("SR Bz")
        self.sp_bz = _dspin(0.0, -20.0, 20.0, 0.05, 3, lambda v: self._set_w("magnetic_bz", v))
        fm.addRow(self.lbl_bz, self.sp_bz)

        self.lbl_gw = QLabel()
        self.sp_gw = _dspin(1.0, 0.0, 5.0, 0.1, 2, lambda v: self._set_w("gw_strength", v))
        fm.addRow(self.lbl_gw, self.sp_gw)

        self.lbl_om = QLabel("Ω_m (Matter)")
        self.sp_om = _dspin(0.30, 0.0, 5.0, 0.05, 2, lambda v: self._set_w("omega_m", v))
        fm.addRow(self.lbl_om, self.sp_om)

        self.lbl_ol = QLabel("Ω_Λ (Dark Energy)")
        self.sp_ol = _dspin(0.70, 0.0, 3.0, 0.05, 2, lambda v: self._set_w("omega_lambda", v))
        fm.addRow(self.lbl_ol, self.sp_ol)

        self.lbl_h0 = QLabel("H₀ (1/Gyr)")
        self.sp_h0 = _dspin(0.070, 0.01, 0.30, 0.01, 3, lambda v: self._set_w("hubble_h0", v))
        fm.addRow(self.lbl_h0, self.sp_h0)

        cl.addLayout(fm)
        lay.addWidget(card)
        lay.addStretch(1)

    def _set_w(self, attr: str, val: Any) -> None:
        if self._suppress_global:
            return
        setattr(self.world, attr, val)
        if attr in ("omega_m", "omega_lambda", "hubble_h0") and self.world.physics_mode == "cosmology_flrw":
            a0 = max(0.08, self.world.scale_factor_a)
            self.world.omega_k = 1.0 - self.world.omega_m - self.world.omega_lambda
            e2 = max(1e-6, self.world.omega_m / (a0**3) + self.world.omega_lambda + self.world.omega_k / (a0**2))
            self.world.hubble_h = self.world.hubble_h0 * math.sqrt(e2)
            self.world.a_dot = self.world.hubble_h * a0
        self.world.capture_authored_state()
        self.on_modified()

    def sync_global_fields(self) -> None:
        self._suppress_global = True
        self.sp_ts.setValue(self.world.time_scale)
        self.sp_sub.setValue(self.world.substeps)
        self.sp_bz.setValue(self.world.magnetic_bz)
        self.sp_gw.setValue(self.world.gw_strength)
        self.sp_om.setValue(self.world.omega_m)
        self.sp_ol.setValue(self.world.omega_lambda)
        self.sp_h0.setValue(self.world.hubble_h0)
        self._suppress_global = False

    def retranslate(self) -> None:
        L = self.i18n.L
        self.tabs.setTabText(0, L("相对论天体属性", "Relativity Inspector"))
        self.tabs.setTabText(1, L("时空大纲与度规", "Spacetime && Metric"))
        self.lbl_out.setText(L("大尺度天体与观测大纲", "COSMIC OUTLINER"))
        self.lbl_sec_metric.setText(L("时空度规、引力波与宇宙学参数", "METRIC, GW & COSMOLOGY"))
        self.lbl_ts.setText(L("坐标时间倍率", "Coordinate Time Rate"))
        self.lbl_sub.setText(L("RK4 子步精度", "RK4 Substeps / Frame"))
        self.lbl_gw.setText(L("2.5PN 引力波倍率", "2.5PN GW Coupling"))
        self.refresh_outliner()
        self.rebuild_selection(self._sel_id)

    def refresh_outliner(self) -> None:
        self.outliner.blockSignals(True)
        self.outliner.clear()
        for b in self.world.bodies:
            if not b.alive:
                continue
            sym = "◉" if b.role == "black_hole" else ("⏱" if b.role == "clock" else ("➤" if b.role == "starship" else "★"))
            it = QListWidgetItem(f"{sym} {b.name}")
            it.setData(Qt.ItemDataRole.UserRole, b.id)
            self.outliner.addItem(it)
            if b.id == self._sel_id:
                it.setSelected(True)
        self.outliner.blockSignals(False)

    def _on_outliner_click(self, item: QListWidgetItem) -> None:
        bid = item.data(Qt.ItemDataRole.UserRole)
        if bid is not None:
            self.on_select(int(bid))

    def _clear_prop(self) -> None:
        self._live_tel_lbl = None
        while self.prop_layout.count():
            it = self.prop_layout.takeAt(0)
            if it.widget() is not None:
                it.widget().deleteLater()

    def rebuild_selection(self, bid: int | None) -> None:
        self._sel_id = bid
        self._clear_prop()
        self.prop_scroll.verticalScrollBar().setValue(0)
        self.refresh_outliner()

        L = self.i18n.L
        b = self.world.get_body_by_id(bid)
        if b is None:
            lbl = QLabel(
                L(
                    "点击画布中的黑洞、恒星、光子飞船或原子钟，即可查看实时四维物理量（β=v/c、洛伦兹因子 γ、固有时 τ、引力/宇宙学红移 z）并调整参数。",
                    "Click any black hole, star, starship, or atomic clock to inspect live 4-vectors (β=v/c, Lorentz γ, proper time τ, redshift z) and edit parameters.",
                )
            )
            lbl.setObjectName("mutedLabel")
            lbl.setWordWrap(True)
            self.prop_layout.addWidget(lbl)
            self.prop_layout.addStretch(1)
            return

        # Card 1: Identity
        c1 = QFrame()
        c1.setObjectName("cardBox")
        l1 = QVBoxLayout(c1)
        l1.setContentsMargins(10, 8, 10, 8)
        t1 = QLabel(L("天体 / 观测者身份", "RELATIVISTIC ENTITY"))
        t1.setObjectName("sectionTitle")
        l1.addWidget(t1)
        ed = QLineEdit(b.name)
        ed.textEdited.connect(lambda txt: (setattr(b, "name", txt), self.refresh_outliner(), self.on_modified()))
        l1.addWidget(ed)
        self.prop_layout.addWidget(c1)

        # Card 2: Live 4-Vector Telemetry
        c2 = QFrame()
        c2.setObjectName("cardBox")
        l2 = QVBoxLayout(c2)
        l2.setContentsMargins(10, 8, 10, 8)
        t2 = QLabel(L("实时相对论遥测 (c = 1)", "LIVE RELATIVISTIC TELEMETRY"))
        t2.setObjectName("sectionTitle")
        l2.addWidget(t2)
        self._live_tel_lbl = QLabel()
        self._live_tel_lbl.setObjectName("telemetryReadout")
        self._live_tel_lbl.setWordWrap(True)
        self._live_tel_lbl.setMinimumHeight(88)
        self._live_tel_lbl.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        l2.addWidget(self._live_tel_lbl)
        self.prop_layout.addWidget(c2)

        # Card 3: Editable Parameters
        c3 = QFrame()
        c3.setObjectName("cardBox")
        l3 = QVBoxLayout(c3)
        l3.setContentsMargins(10, 8, 10, 8)
        t3 = QLabel(L("初始时空坐标与物理参数", "SPACETIME PARAMETERS"))
        t3.setObjectName("sectionTitle")
        l3.addWidget(t3)

        def _upd(attr: str, val: Any) -> None:
            setattr(b, attr, val)
            if attr == "vx":
                b.ux = val
            elif attr == "vy":
                b.uy = val
            elif attr == "r_s":
                b.radius = max(0.2, val)
                b.rest_mass = 0.5 * val
            self.world.capture_authored_state()
            self.on_modified()

        fm = QFormLayout()
        fm.setSpacing(6)
        u = self.world.length_unit
        fm.addRow(f"X ({u})", _dspin(b.x, -500, 500, 0.2, 3, lambda v: _upd("x", v)))
        fm.addRow(f"Y ({u})", _dspin(b.y, -500, 500, 0.2, 3, lambda v: _upd("y", v)))
        if b.role == "black_hole":
            fm.addRow(L("史瓦西半径 r_s", "Schwarzschild r_s"), _dspin(b.r_s, 0.2, 10.0, 0.1, 2, lambda v: _upd("r_s", v)))
            if self.world.physics_mode == "gr_kerr" or abs(b.spin_a) > 1e-4:
                fm.addRow(L("克尔自旋 a*", "Kerr Spin a*"), _dspin(b.spin_a, -0.995, 0.995, 0.02, 3, lambda v: _upd("spin_a", v)))
        else:
            fm.addRow(L("静质量 m₀", "Rest Mass m₀"), _dspin(b.rest_mass, 0.01, 500.0, 0.1, 3, lambda v: _upd("rest_mass", v)))
            if not b.fixed:
                fm.addRow("βx (vx/c)", _dspin(b.vx, -0.995, 0.995, 0.05, 4, lambda v: _upd("vx", v)))
                fm.addRow("βy (vy/c)", _dspin(b.vy, -0.995, 0.995, 0.05, 4, lambda v: _upd("vy", v)))
                fm.addRow(L("固有加速度 α", "Proper Accel α"), _dspin(b.proper_accel, -10.0, 10.0, 0.1, 2, lambda v: _upd("proper_accel", v)))
                fm.addRow(L("电荷 q", "Charge q"), _dspin(b.charge, -20.0, 20.0, 0.5, 2, lambda v: _upd("charge", v)))
        l3.addLayout(fm)
        self.prop_layout.addWidget(c3)

        # Delete button for non-primary bodies
        if len(self.world.bodies) > 1:
            btn_del = QPushButton(L("删除选中对象", "Delete Entity"))
            btn_del.setObjectName("dangerBtn")
            def _rm() -> None:
                self.world.bodies = [x for x in self.world.bodies if x.id != b.id]
                self.world._body_map.pop(b.id, None)
                self.world.capture_authored_state()
                self.on_select(None)
                self.on_modified()
            btn_del.clicked.connect(_rm)
            self.prop_layout.addWidget(btn_del)

        self.prop_layout.addStretch(1)
        self.update_live_telemetry()

    def update_live_telemetry(self) -> None:
        if self._live_tel_lbl is None or self._sel_id is None:
            return
        b = self.world.get_body_by_id(self._sel_id)
        if b is None:
            return
        fmt = self.i18n.fmt
        L = self.i18n.L
        u = self.world.length_unit
        tu = self.world.time_unit
        beta = b.speed() / self.world.c
        lines = [
            f"{L('坐标', 'Pos')}: ({fmt(b.x)}, {fmt(b.y)}) {u}",
            f"β = |v|/c = {fmt(beta)} c   γ = {fmt(b.gamma)}",
            f"{L('固有时 τ', 'Proper τ')} = {fmt(b.proper_time)} {tu}   t = {fmt(self.world.time)} {tu}",
        ]
        if self.world.physics_mode == "gr_kerr" and not b.fixed:
            lines.append(f"E_GR = {fmt(b.gr_energy)}   L_z = {fmt(b.gr_ang_mom)}")
        else:
            lines.append(f"{L('静质量 m₀', 'Rest m₀')} = {fmt(b.rest_mass)}   E = {fmt(b.relativistic_energy())} mc²")
        if abs(b.redshift_z) > 1e-4:
            z_lbl = L("蓝移 z", "Blueshift z") if b.redshift_z < 0 else L("红移 z", "Redshift z")
            lines.append(f"{z_lbl} = {b.redshift_z:+.3f}  (1+z = {fmt(1.0 + b.redshift_z)})")
        if b.decayed:
            lines.append(L("状态: 固有时达到 τ₀ 已衰变", "Status: Decayed at τ = τ₀"))
        elif b.captured:
            lines.append(L("状态: 已坠入事件视界 r ≤ r_s", "Status: Captured inside Event Horizon"))
        self._live_tel_lbl.setText("\n".join(lines))
