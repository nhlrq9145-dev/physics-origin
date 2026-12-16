"""Right-Hand 2-Tab Native Qt 6 Inspector for the Relativistic Physics Realm (Bodies, Photons & Full Metric Sandbox)."""

from __future__ import annotations

import math
from typing import Any, Callable

from PySide6.QtCore import QEvent, QObject, QSignalBlocker, Qt, Signal
from PySide6.QtWidgets import (
    QAbstractSpinBox,
    QCheckBox,
    QComboBox,
    QDoubleSpinBox,
    QFormLayout,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QLayout,
    QListWidget,
    QListWidgetItem,
    QPushButton,
    QScrollArea,
    QSizePolicy,
    QSpinBox,
    QTabWidget,
    QVBoxLayout,
    QWidget,
)

from ..relativity.world import RelativisticBody, RelativisticPhoton, RelativisticWorld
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
    sb.setDecimals(decimals)
    # A particle can have travelled outside the original authoring bounds by the time we pause.
    sb.setRange(min(lo, val), max(hi, val))
    sb.setSingleStep(step)
    sb.setValue(float(val))
    sb.setButtonSymbols(QAbstractSpinBox.ButtonSymbols.NoButtons)
    sb.setKeyboardTracking(False)
    if on_change is not None:
        sb.valueChanged.connect(on_change)
    return sb


_PHYSICS_MODES: list[tuple[str, str, str]] = [
    ("auto", "自动识别", "Automatic"),
    ("gr_schwarzschild", "史瓦西黑洞", "Schwarzschild"),
    ("gr_kerr", "克尔旋转黑洞", "Kerr"),
    ("gr_binary_gw", "双黑洞引力波", "Binary GW"),
    ("sr_kinematics", "狭义相对论", "Special relativity"),
    ("cosmology_flrw", "FLRW 宇宙学", "FLRW cosmology"),
]

_UNIT_SCALES: list[tuple[str, str]] = [
    ("r_s", "r_s/c"),
    ("M", "M/c"),
    ("ly", "yr"),
    ("km", "km/c"),
    ("pm", "pm/c"),
    ("Gpc", "Gyr"),
]

_BODY_ROLES: list[tuple[str, str, str]] = [
    ("black_hole", "黑洞", "Black hole"),
    ("star", "恒星 / 探测器", "Star / probe"),
    ("starship", "星舰", "Starship"),
    ("particle", "粒子 / μ子 / 振子", "Particle / oscillator"),
    ("electron", "靶电子", "Target electron"),
    ("clock", "原子钟", "Atomic clock"),
    ("galaxy", "共动星系", "Comoving galaxy"),
    ("newton_ref", "牛顿对照体", "Newtonian reference"),
]

_COLLISION_MODES: list[tuple[str, str, str]] = [
    ("none", "无碰撞", "Pass through"),
    ("elastic", "弹性碰撞", "Elastic"),
    ("inelastic", "非弹性融合", "Fusion"),
]


class RelativityInspector(QFrame):
    """Two-tab docked inspector for Relativistic Bodies/Photons + Spacetime Metric, EM & Cosmology."""

    editing_committed = Signal()

    def __init__(
        self,
        world: RelativisticWorld,
        i18n: SettingsAndI18n,
        on_select: Callable[[str | None, int | None], None],
        on_modified: Callable[[], None],
        on_duplicate: Callable[[], None] | None = None,
        on_delete: Callable[[], None] | None = None,
        parent: QWidget | None = None,
        before_edit: Callable[[], None] | None = None,
        on_tool: Callable[[str], None] | None = None,
    ) -> None:
        super().__init__(parent)
        self.setObjectName("inspectorPane")
        self.world = world
        self.i18n = i18n
        self.on_select = on_select
        self.on_modified = on_modified
        self.on_duplicate = on_duplicate
        self.on_delete = on_delete
        self.before_edit = before_edit or (lambda: None)
        self.on_tool = on_tool
        self._running = False
        self._sel_kind: str | None = None
        self._sel_id: int | None = None
        self._suppress_global = False
        self._live_tel_lbl: QLabel | None = None
        self._live_inputs: dict[str, QDoubleSpinBox] = {}

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        self.tabs = QTabWidget()
        root.addWidget(self.tabs)

        # Tab 1: Relativistic Object / Photon Inspector
        self.prop_scroll = QScrollArea()
        self.prop_scroll.setWidgetResizable(True)
        self.prop_scroll.viewport().setObjectName("scrollContent")
        self.prop_container = QWidget()
        self.prop_container.setObjectName("scrollContent")
        self.prop_layout = QVBoxLayout(self.prop_container)
        self.prop_layout.setContentsMargins(10, 10, 10, 16)
        self.prop_layout.setSpacing(8)
        self.prop_layout.setSizeConstraint(QLayout.SizeConstraint.SetMinAndMaxSize)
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
        self.global_layout.setSizeConstraint(QLayout.SizeConstraint.SetMinAndMaxSize)
        self.global_scroll.setWidget(self.global_container)
        self.tabs.addTab(self.global_scroll, "")

        self._build_global_tab()
        self._guard_wheel(self.global_container)
        self.retranslate()

    def _guard_wheel(self, container: QWidget) -> None:
        # Scrolling the inspector should not accidentally edit whichever input lies below the cursor.
        for editor in container.findChildren(QAbstractSpinBox) + container.findChildren(QComboBox):
            editor.setMinimumHeight(25)
            editor.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
            editor.installEventFilter(self)

    def eventFilter(self, obj: QObject, event: QEvent) -> bool:
        if (event.type() == QEvent.Type.KeyPress and isinstance(obj, QAbstractSpinBox)
                and event.key() in (Qt.Key.Key_Return, Qt.Key.Key_Enter)):
            obj.interpretText()
            self.editing_committed.emit()
            return True
        if event.type() == QEvent.Type.Wheel and isinstance(obj, (QAbstractSpinBox, QComboBox)) and not obj.hasFocus():
            event.ignore()
            return True
        return super().eventFilter(obj, event)

    def set_running(self, running: bool) -> None:
        if self._running == running:
            return
        self._running = running
        self.prop_container.setEnabled(not running)
        for control in (self.cmb_regime, self.cmb_units, self.sp_sub, self.sp_ex, self.sp_ey,
                        self.sp_bz, self.sp_gw, self.cosmo_card):
            control.setEnabled(not running)
        if not running:
            self.rebuild_selection(self._sel_kind, self._sel_id)

    def _commit(self, *, rebuild: bool = False) -> None:
        self.world.capture_authored_state()
        if rebuild:
            self.rebuild_selection(self._sel_kind, self._sel_id)
        self.on_modified()

    def _rename(self, obj: RelativisticBody | RelativisticPhoton, edit: QLineEdit) -> None:
        name = edit.text().strip()
        if not name or name == obj.name or self._running:
            edit.setText(obj.name)
            return
        self.before_edit()
        obj.name = obj._zh_name = obj._en_name = name
        edit.setText(name)
        self._commit()

    def _build_global_tab(self) -> None:
        lay = self.global_layout
        self.lbl_out = QLabel()
        self.lbl_out.setObjectName("sectionTitle")
        lay.addWidget(self.lbl_out)

        self.outliner = QListWidget()
        self.outliner.setMinimumHeight(140)
        self.outliner.setMaximumHeight(200)
        self.outliner.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.outliner.itemClicked.connect(self._on_outliner_click)
        lay.addWidget(self.outliner)

        # Card 1: Spacetime Regime & Integrator
        card = QFrame()
        card.setObjectName("cardBox")
        cl = QVBoxLayout(card)
        cl.setContentsMargins(10, 8, 10, 8)
        cl.setSpacing(6)
        self.lbl_sec_metric = QLabel()
        self.lbl_sec_metric.setObjectName("sectionTitle")
        cl.addWidget(self.lbl_sec_metric)

        fm = QFormLayout()
        self.metric_form = fm
        fm.setSpacing(6)

        self.lbl_regime = QLabel()
        self.cmb_regime = QComboBox()
        self.cmb_regime.currentIndexChanged.connect(self._on_regime_changed)
        fm.addRow(self.lbl_regime, self.cmb_regime)

        self.lbl_units = QLabel()
        self.cmb_units = QComboBox()
        for lu, tu in _UNIT_SCALES:
            self.cmb_units.addItem(f"{lu} / {tu}", (lu, tu))
        self.cmb_units.currentIndexChanged.connect(self._on_unit_changed)
        fm.addRow(self.lbl_units, self.cmb_units)

        self.lbl_ts = QLabel()
        self.sp_ts = _dspin(1.0, 0.05, 200.0, 1.0, 2, lambda v: self._set_w("time_scale", v))
        fm.addRow(self.lbl_ts, self.sp_ts)

        self.lbl_sub = QLabel()
        self.sp_sub = QSpinBox()
        self.sp_sub.setRange(8, 120)
        self.sp_sub.setValue(36)
        self.sp_sub.setKeyboardTracking(False)
        self.sp_sub.setButtonSymbols(QAbstractSpinBox.ButtonSymbols.NoButtons)
        self.sp_sub.valueChanged.connect(lambda v: self._set_w("substeps", int(v)))
        fm.addRow(self.lbl_sub, self.sp_sub)

        self.lbl_ex = QLabel("SR Ex")
        self.sp_ex = _dspin(0.0, -20.0, 20.0, 0.05, 3, lambda v: self._set_w("electric_x", v))
        fm.addRow(self.lbl_ex, self.sp_ex)

        self.lbl_ey = QLabel("SR Ey")
        self.sp_ey = _dspin(0.0, -20.0, 20.0, 0.05, 3, lambda v: self._set_w("electric_y", v))
        fm.addRow(self.lbl_ey, self.sp_ey)

        self.lbl_bz = QLabel("SR Bz")
        self.sp_bz = _dspin(0.0, -20.0, 20.0, 0.05, 3, lambda v: self._set_w("magnetic_bz", v))
        fm.addRow(self.lbl_bz, self.sp_bz)

        self.lbl_gw = QLabel()
        self.sp_gw = _dspin(1.0, 0.0, 5.0, 0.1, 2, lambda v: self._set_w("gw_strength", v))
        fm.addRow(self.lbl_gw, self.sp_gw)

        cl.addLayout(fm)
        lay.addWidget(card)

        # Card 2: FLRW Cosmology Parameters + Quick Presets
        card_c = QFrame()
        self.cosmo_card = card_c
        card_c.setObjectName("cardBox")
        ccl = QVBoxLayout(card_c)
        ccl.setContentsMargins(10, 8, 10, 8)
        ccl.setSpacing(6)
        self.lbl_sec_cosmo = QLabel()
        self.lbl_sec_cosmo.setObjectName("sectionTitle")
        ccl.addWidget(self.lbl_sec_cosmo)

        fmc = QFormLayout()
        fmc.setSpacing(6)
        self.lbl_a0 = QLabel("Scale a₀")
        self.sp_a0 = _dspin(0.30, 0.08, 10000, 0.05, 4, lambda v: self._set_w("scale_factor_a", v))
        fmc.addRow(self.lbl_a0, self.sp_a0)

        self.lbl_om = QLabel("Ω_m (Matter)")
        self.sp_om = _dspin(0.30, 0.0, 5.0, 0.05, 2, lambda v: self._set_w("omega_m", v))
        fmc.addRow(self.lbl_om, self.sp_om)

        self.lbl_ol = QLabel("Ω_Λ (Dark Energy)")
        self.sp_ol = _dspin(0.70, 0.0, 3.0, 0.05, 2, lambda v: self._set_w("omega_lambda", v))
        fmc.addRow(self.lbl_ol, self.sp_ol)

        self.lbl_h0 = QLabel("H₀ (1/Gyr)")
        self.sp_h0 = _dspin(0.070, 0.01, 0.40, 0.01, 3, lambda v: self._set_w("hubble_h0", v))
        fmc.addRow(self.lbl_h0, self.sp_h0)
        ccl.addLayout(fmc)

        self.lbl_ok_info = QLabel("Ω_k = 0.00 (Flat)")
        self.lbl_ok_info.setObjectName("mutedLabel")
        self.lbl_ok_info.setWordWrap(True)
        ccl.addWidget(self.lbl_ok_info)

        row_q = QHBoxLayout()
        row_q.setSpacing(4)
        self.btn_lcdm = QPushButton("ΛCDM")
        self.btn_crunch = QPushButton("Big Crunch")
        self.btn_desitter = QPushButton("de Sitter")
        self.btn_lcdm.clicked.connect(lambda: self._apply_cosmo_preset(0.30, 0.70, 0.070, 0.30))
        self.btn_crunch.clicked.connect(lambda: self._apply_cosmo_preset(2.40, 0.00, 0.140, 0.45))
        self.btn_desitter.clicked.connect(lambda: self._apply_cosmo_preset(0.00, 1.00, 0.160, 0.18))
        for bq in (self.btn_lcdm, self.btn_crunch, self.btn_desitter):
            bq.setStyleSheet("padding: 2px 4px; font-size: 10px;")
            row_q.addWidget(bq)
        ccl.addLayout(row_q)

        lay.addWidget(card_c)
        lay.addStretch(1)

    def _apply_cosmo_preset(self, om: float, ol: float, h0: float, a0: float) -> None:
        self.before_edit()
        self.world.omega_m = om
        self.world.omega_lambda = ol
        self.world.hubble_h0 = h0
        self.world.scale_factor_a = a0
        self.world.sync_cosmology(contracting=False)
        self._commit(rebuild=True)

    def _on_regime_changed(self, idx: int) -> None:
        if self._suppress_global or idx < 0:
            return
        mode = self.cmb_regime.itemData(idx)
        if isinstance(mode, str) and mode != self.world.physics_mode:
            self.before_edit()
            self.world.physics_mode = mode
            if self.world.effective_physics_mode() == "cosmology_flrw":
                self.world.length_unit, self.world.time_unit = "Gpc", "Gyr"
                self.world.sync_cosmology()
            else:
                self.world.sync_gr_state_from_cartesian()
            self._commit(rebuild=True)

    def _on_unit_changed(self, idx: int) -> None:
        if self._suppress_global or idx < 0:
            return
        pair = self.cmb_units.itemData(idx)
        if isinstance(pair, tuple) and len(pair) == 2:
            self.world.length_unit, self.world.time_unit = pair
            if self.world.authored_snapshot is not None:
                self.world.authored_snapshot.update(length_unit=pair[0], time_unit=pair[1])
            self.on_modified()
            self.rebuild_selection(self._sel_kind, self._sel_id)

    def _set_w(self, attr: str, val: Any) -> None:
        if self._suppress_global:
            return
        if attr in ("time_scale", "substeps"):
            setattr(self.world, attr, val)
            if self.world.authored_snapshot is not None:
                self.world.authored_snapshot[attr] = val
            self.on_modified()
            return
        cosmo_edit = attr in ("omega_m", "omega_lambda", "hubble_h0", "scale_factor_a")
        if cosmo_edit:
            values = {key: getattr(self.world, key) for key in ("scale_factor_a", "omega_m", "omega_lambda")}
            values[attr] = val
            rate2 = self.world.cosmology_rate2(values["scale_factor_a"], values["omega_m"], values["omega_lambda"])
            if not math.isfinite(rate2) or rate2 < -1e-12:
                self.sync_global_fields()
                self.lbl_ok_info.setText(self.i18n.L(
                    "此参数组合使 H² < 0，已恢复原值。", "H² would be negative. Previous value restored."
                ))
                return
        self.before_edit()
        setattr(self.world, attr, val)
        if cosmo_edit:
            self.world.sync_cosmology()
        self._commit(rebuild=cosmo_edit)

    def _update_ok_label(self) -> None:
        ok = 1.0 - self.world.omega_m - self.world.omega_lambda
        L = self.i18n.L
        if ok < -1e-8:
            desc = L("闭合正曲率 k=+1", "Closed k=+1")
        elif ok > 1e-8:
            desc = L("开放负曲率 k=-1", "Open k=-1")
        else:
            desc = L("空间平直 k=0", "Spatially Flat k=0")
        self.lbl_ok_info.setText(f"Ω_k = {ok:+.2f} · {desc}")

    def sync_global_fields(self) -> None:
        self._suppress_global = True
        mode = self.world.effective_physics_mode()
        for control in (self.sp_ex, self.sp_ey, self.sp_bz):
            self.metric_form.setRowVisible(control, mode == "sr_kinematics")
        self.metric_form.setRowVisible(self.sp_gw, mode == "gr_binary_gw")
        self.cosmo_card.setVisible(mode == "cosmology_flrw")
        self.cmb_units.setEnabled(not self._running and mode != "cosmology_flrw")
        self.lbl_h0.setText(f"H₀ (1/{self.world.time_unit})")
        for i in range(self.cmb_regime.count()):
            if self.cmb_regime.itemData(i) == self.world.physics_mode:
                self.cmb_regime.setCurrentIndex(i)
                break
        for i in range(self.cmb_units.count()):
            pair = self.cmb_units.itemData(i)
            if isinstance(pair, tuple) and pair[0] == self.world.length_unit:
                self.cmb_units.setCurrentIndex(i)
                break
        self.sp_ts.setValue(self.world.time_scale)
        self.sp_sub.setValue(self.world.substeps)
        self.sp_ex.setValue(self.world.electric_x)
        self.sp_ey.setValue(self.world.electric_y)
        self.sp_bz.setValue(self.world.magnetic_bz)
        self.sp_gw.setValue(self.world.gw_strength)
        self.sp_a0.setMaximum(max(10000, self.world.scale_factor_a))
        self.sp_a0.setValue(self.world.scale_factor_a)
        self.sp_om.setValue(self.world.omega_m)
        self.sp_ol.setValue(self.world.omega_lambda)
        self.sp_h0.setValue(self.world.hubble_h0)
        self._update_ok_label()
        self._suppress_global = False

    def retranslate(self) -> None:
        L = self.i18n.L
        self.tabs.setTabText(0, L("对象属性", "Properties"))
        self.tabs.setTabText(1, L("场景与参数", "Scene && physics"))
        self.lbl_out.setText(L("场景对象", "SCENE OBJECTS"))
        self.lbl_sec_metric.setText(L("仿真参数", "SIMULATION"))
        self.lbl_sec_cosmo.setText(L("FLRW 宇宙学", "FLRW COSMOLOGY"))
        self.lbl_regime.setText(L("物理模型", "Model"))
        self.lbl_units.setText(L("单位标注", "Unit labels"))
        self.cmb_units.setToolTip(L("更改单位标注，保留数值。", "Change unit labels while keeping numeric values."))
        self.lbl_ts.setText(L("时间倍率", "Time scale"))
        self.lbl_sub.setText(L("积分子步", "Substeps"))
        self.lbl_gw.setText(L("引力波倍率", "GW strength"))
        self.lbl_a0.setText(L("尺度因子 a", "Scale factor a"))
        self.lbl_om.setText(L("物质 Ωₘ", "Matter Ωₘ"))
        self.lbl_ol.setText(L("暗能量 ΩΛ", "Dark energy ΩΛ"))
        self.btn_crunch.setText(L("大坍缩", "Big Crunch"))

        self._suppress_global = True
        self.cmb_regime.clear()
        for key, zh, en in _PHYSICS_MODES:
            self.cmb_regime.addItem(L(zh, en), key)
        self._suppress_global = False
        self.rebuild_selection(self._sel_kind, self._sel_id)

    def refresh_outliner(self) -> None:
        scroll = self.outliner.verticalScrollBar().value()
        self.outliner.blockSignals(True)
        self.outliner.clear()
        for b in self.world.bodies:
            if not b.alive:
                continue
            sym = (
                "◉" if b.role == "black_hole"
                else ("⏱" if b.role == "clock"
                else ("➤" if b.role == "starship"
                else ("e⁻" if b.role == "electron"
                else ("◎" if b.role == "galaxy" else "★"))))
            )
            it = QListWidgetItem(f"{sym} {b.name}")
            it.setToolTip(b.name)
            it.setData(Qt.ItemDataRole.UserRole, ("body", b.id))
            self.outliner.addItem(it)
            if self._sel_kind == "body" and b.id == self._sel_id:
                it.setSelected(True)
        for ph in self.world.photons:
            it = QListWidgetItem(f"✦ {ph.name}")
            it.setToolTip(ph.name)
            it.setData(Qt.ItemDataRole.UserRole, ("photon", ph.id))
            self.outliner.addItem(it)
            if self._sel_kind == "photon" and ph.id == self._sel_id:
                it.setSelected(True)
        self.outliner.verticalScrollBar().setValue(scroll)
        self.outliner.blockSignals(False)

    def _on_outliner_click(self, item: QListWidgetItem) -> None:
        val = item.data(Qt.ItemDataRole.UserRole)
        if isinstance(val, tuple) and len(val) == 2:
            self.on_select(str(val[0]), int(val[1]))

    def _clear_prop(self) -> None:
        self._live_tel_lbl = None
        self._live_inputs.clear()
        while self.prop_layout.count():
            it = self.prop_layout.takeAt(0)
            if it.widget() is not None:
                it.widget().hide()
                it.widget().deleteLater()

    def _live_input(self, key: str, field: QDoubleSpinBox) -> QDoubleSpinBox:
        self._live_inputs[key] = field
        return field

    def _reflect_motion(self, obj: RelativisticBody | RelativisticPhoton) -> None:
        # Live values share the editors with initial conditions. Never create an edit from a frame.
        for key, field in self._live_inputs.items():
            if key == "angle" and isinstance(obj, RelativisticPhoton):
                value = math.degrees(math.atan2(obj.ky, obj.kx))
            else:
                value = getattr(obj, key)
                if key in ("vx", "vy"):
                    value /= self.world.c
            with QSignalBlocker(field):
                if self._running and value > field.maximum():
                    field.setMaximum(value * 2)
                if self._running and value < field.minimum():
                    field.setMinimum(min(value * 2, value))
                field.setValue(value)

    def rebuild_selection(self, kind: str | None = None, obj_id: int | None = None) -> None:
        same = (self._sel_kind, self._sel_id) == (kind, obj_id)
        scroll = self.prop_scroll.verticalScrollBar().value() if same else 0
        self._sel_kind = kind
        self._sel_id = obj_id
        self._clear_prop()
        self.sync_global_fields()
        self.refresh_outliner()

        L = self.i18n.L
        ph = self.world.get_photon_by_id(obj_id) if kind == "photon" else None
        b = self.world.get_body_by_id(obj_id) if kind == "body" else None
        if ph is not None:
            self._build_photon_inspector(ph)
        elif b is not None and b.alive:
            self._build_body_inspector(b)
        else:
            lbl = QLabel(
                L(
                    "点击画布或「场景与参数」中的对象查看实时数据，暂停后可编辑。\n\n搭建圆轨道时，先放置一个静止黑洞，再放置恒星。在恒星属性中选择圆轨道方向。",
                    "Select an object on the canvas or in Scene & physics. Pause to edit.\n\nFor a circular orbit, place one fixed black hole and a star. Choose an orbit direction in the star’s properties.",
                )
            )
            lbl.setObjectName("mutedLabel")
            lbl.setWordWrap(True)
            self.prop_layout.addWidget(lbl)
            self.prop_layout.addStretch(1)
        self._guard_wheel(self.prop_container)
        for i in range(self.prop_layout.count()):
            card = self.prop_layout.itemAt(i).widget()
            if isinstance(card, QFrame) and card.layout():
                card.setMinimumHeight(card.layout().sizeHint().height())
        self.prop_scroll.verticalScrollBar().setValue(scroll)

    def _build_body_inspector(self, b: RelativisticBody) -> None:
        L = self.i18n.L
        u = self.world.length_unit
        mode = self.world.effective_physics_mode()
        gr = mode in ("gr_schwarzschild", "gr_kerr")
        sr = mode == "sr_kinematics"

        # Card 1: Identity & Role
        c1 = QFrame()
        c1.setObjectName("cardBox")
        l1 = QVBoxLayout(c1)
        l1.setContentsMargins(10, 8, 10, 8)
        l1.setSpacing(6)
        t1 = QLabel(L("天体 / 观测者身份", "RELATIVISTIC ENTITY"))
        t1.setObjectName("sectionTitle")
        l1.addWidget(t1)
        ed = QLineEdit(b.name)
        ed.editingFinished.connect(lambda: self._rename(b, ed))
        l1.addWidget(ed)

        fm_id = QFormLayout()
        fm_id.setSpacing(5)
        cmb_role = QComboBox()
        cur_r = 0
        for idx, (rk, rzh, ren) in enumerate(_BODY_ROLES):
            cmb_role.addItem(L(rzh, ren), rk)
            if rk == b.role:
                cur_r = idx
        cmb_role.setCurrentIndex(cur_r)

        def _change_role(idx: int) -> None:
            rk = cmb_role.itemData(idx)
            if not isinstance(rk, str) or rk == b.role:
                return
            self.before_edit()
            was_special = b.role in ("black_hole", "clock", "galaxy")
            b.role = rk
            b.newtonian_only = rk == "newton_ref"
            b.fixed = rk in ("black_hole", "clock")
            b.captured = b.decayed = b.penrose_done = b.turnaround_done = False
            b.gamma, b.redshift_z = 1.0, 0.0
            if b.fixed or rk == "galaxy" or was_special:
                b.vx = b.vy = b.ux = b.uy = 0.0
            if rk == "black_hole":
                b.r_s = b.radius = 1.0
                b.rest_mass = 0.5
            elif b.r_s:
                b.r_s = b.spin_a = 0.0
                b.radius = 0.3
            if b.fixed or rk in ("galaxy", "electron"):
                b.force_x = b.force_y = 0.0
                b.spring_k = b.charge = b.proper_accel = b.decay_tau0 = 0.0
                b.turnaround_dist = b.penrose_split_r = 0.0
                b.collision_mode = "none"
            if rk == "galaxy":
                if self.world.effective_physics_mode() == "cosmology_flrw":
                    self.world.length_unit, self.world.time_unit = "Gpc", "Gyr"
                b.comoving_x, b.comoving_y = b.x / self.world.scale_factor_a, b.y / self.world.scale_factor_a
                self.world.sync_cosmology()
            self.world.sync_gr_state_from_cartesian()
            self._commit(rebuild=True)

        cmb_role.currentIndexChanged.connect(_change_role)
        fm_id.addRow(L("实体类型", "Role"), cmb_role)
        l1.addLayout(fm_id)

        row_chk = QHBoxLayout()
        def _toggle_fix(checked: bool) -> None:
            self.before_edit()
            b.fixed = bool(checked)
            if b.fixed:
                b.vx = b.vy = b.ux = b.uy = 0.0
            self.world.sync_gr_state_from_cartesian(b)
            self._commit(rebuild=True)

        if b.role != "galaxy":
            chk_fix = QCheckBox(L("固定", "Fixed"))
            chk_fix.setChecked(b.fixed)
            chk_fix.toggled.connect(_toggle_fix)
            row_chk.addWidget(chk_fix)

        def _toggle_reference(checked: bool) -> None:
            self.before_edit()
            b.newtonian_only = checked
            if not checked and b.role == "newton_ref":
                b.role = "particle"
            if checked:
                b.gamma, b.redshift_z = 1.0, 0.0
            self.world.sync_gr_state_from_cartesian(b)
            self._commit(rebuild=True)

        if (sr or mode == "gr_schwarzschild" or b.newtonian_only) and b.role not in ("galaxy", "black_hole", "electron") and not b.fixed:
            chk_nw = QCheckBox(L("牛顿对照 (γ = 1)", "Newtonian (γ = 1)"))
            chk_nw.setChecked(b.newtonian_only)
            chk_nw.toggled.connect(_toggle_reference)
            row_chk.addWidget(chk_nw)
        l1.addLayout(row_chk)

        # Quick Duplicate / Delete row
        row_act = QHBoxLayout()
        if self.on_duplicate is not None:
            btn_dup = QPushButton(L("复制 (Ctrl+D)", "Duplicate"))
            btn_dup.clicked.connect(self.on_duplicate)
            row_act.addWidget(btn_dup)
        if self.on_delete is not None:
            btn_del = QPushButton(L("删除 (Del)", "Delete"))
            btn_del.setObjectName("dangerBtn")
            btn_del.clicked.connect(self.on_delete)
            row_act.addWidget(btn_del)
        l1.addLayout(row_act)
        self.prop_layout.addWidget(c1)

        if b.role == "black_hole" and self.world.binary_pair():
            circular = QPushButton(L("设置双黑洞绕转初速", "Set binary orbit"))
            circular.setEnabled(self.world.circular_binary_speed() is not None)
            circular.setToolTip(L(
                "按当前间距设置双星切向速度，质心静止。该近似忽略自旋。距离过近时请先拉开。",
                "Start a nonspinning binary about its stationary center of mass. Increase the separation if disabled.",
            ))

            def _start_binary() -> None:
                if self.world.circular_binary_speed() is not None:
                    self.before_edit()
                    self.world.set_circular_binary()
                    self._commit(rebuild=True)

            circular.clicked.connect(_start_binary)
            l1.addWidget(circular)

        # Card 2: Live 4-Vector Telemetry
        c2 = QFrame()
        c2.setObjectName("cardBox")
        l2 = QVBoxLayout(c2)
        l2.setContentsMargins(10, 8, 10, 8)
        t2 = QLabel(L("实时观测", "LIVE DATA"))
        t2.setObjectName("sectionTitle")
        l2.addWidget(t2)
        self._live_tel_lbl = QLabel()
        self._live_tel_lbl.setObjectName("telemetryReadout")
        self._live_tel_lbl.setWordWrap(True)
        self._live_tel_lbl.setMinimumHeight(70)
        self._live_tel_lbl.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        l2.addWidget(self._live_tel_lbl)
        self.prop_layout.addWidget(c2)

        # Card 3: Core Spacetime Coordinates & Kinematics
        c3 = QFrame()
        c3.setObjectName("cardBox")
        l3 = QVBoxLayout(c3)
        l3.setContentsMargins(10, 8, 10, 8)
        t3 = QLabel(L("位置与运动参数", "POSITION & MOTION"))
        t3.setObjectName("sectionTitle")
        l3.addWidget(t3)

        orbit_buttons: dict[bool, QPushButton] = {}

        def _sync_controls() -> None:
            self._reflect_motion(b)
            if b.role == "black_hole" and self.world.binary_pair():
                circular.setEnabled(self.world.circular_binary_speed() is not None)
            for cw, btn in orbit_buttons.items():
                available = self.world.circular_orbit_velocity(b.x, b.y, cw) is not None
                btn.setEnabled(available)
                btn.setToolTip(
                    L("设为当前半径的圆轨道速度，近场轨道可能不稳定。", "Set circular velocity here. The orbit may be unstable.")
                    if available else L("请增大与黑洞的距离。", "Move farther from the black hole.")
                )

        def _set_orbit(cw: bool) -> None:
            velocity = self.world.circular_orbit_velocity(b.x, b.y, cw)
            if velocity is None:
                return
            self.before_edit()
            b.vx, b.vy = velocity
            self.world.sync_gr_state_from_cartesian(b)
            self._commit()
            _sync_controls()

        def _upd(attr: str, val: Any) -> None:
            self.before_edit()
            prev = getattr(b, attr)
            if attr in ("vx", "vy"):
                val *= self.world.c
            elif attr in ("force_x", "force_y"):
                limited_force = max(-1000.0, min(1000.0, val))
                helper.setText(L("外力每个分量的范围为 −1000 至 1000，已调整。",
                                 "Force components are limited to ±1000.") if limited_force != val else units)
                val = limited_force
            setattr(b, attr, val)
            if attr == "r_s":
                b.radius = max(0.2, val)
                b.rest_mass = 0.5 * val
            elif attr == "spin_a" and val and self.world.physics_mode == "gr_schwarzschild":
                self.world.physics_mode = "gr_kerr"
                self.sync_global_fields()
            elif attr in ("x", "y") and b.role == "galaxy":
                a0 = self.world.scale_factor_a
                b.comoving_x, b.comoving_y = b.x / a0, b.y / a0
                self.world.sync_cosmology()
            if attr in ("x", "y", "turnaround_dist") or (b.turnaround_dist and attr in ("vx", "vy")):
                b.turnaround_origin = (b.x, b.y)
                b.turnaround_done = False
            if attr in ("x", "y", "vx", "vy", "rest_mass", "r_s", "spin_a"):
                requested = (b.vx, b.vy)
                speed_limit = (5.0 if b.newtonian_only else 1.0) * self.world.c
                if attr in ("vx", "vy") and b.speed() >= speed_limit:
                    scale = (speed_limit if b.newtonian_only else 0.99999 * self.world.c) / b.speed()
                    b.vx *= scale
                    b.vy *= scale
                self.world.sync_gr_state_from_cartesian(b)
                if moving and attr in ("vx", "vy"):
                    limited = math.dist(requested, (b.vx, b.vy)) > 1e-10
                    helper.setText(L("已按模型速度上限调整，请查看上方实际分量。",
                                     "Velocity adjusted to the model's speed limit.") if limited else units)
            rebuild = attr in ("spring_k", "proper_accel") and bool(prev) != bool(val)
            self._commit(rebuild=rebuild)
            if not rebuild:
                _sync_controls()

        fm = QFormLayout()
        fm.setSpacing(6)
        for axis in ("x", "y"):
            field = _dspin(getattr(b, axis), -500, 500, 0.2, 3, lambda v, key=axis: _upd(key, v))
            fm.addRow(f"{axis.upper()} ({u})", self._live_input(axis, field))
        if b.role == "black_hole":
            radius = _dspin(b.r_s, 0.2, 10.0, 0.1, 3, lambda v: _upd("r_s", v))
            fm.addRow(L("史瓦西半径 r_s", "Radius r_s"), self._live_input("r_s", radius))
            if b.fixed:
                spin = _dspin(b.spin_a, -0.998, 0.998, 0.05, 3, lambda v: _upd("spin_a", v))
                spin.setToolTip(L("设置非零自旋将启用克尔模型。", "A nonzero spin enables the Kerr model."))
                fm.addRow(L("克尔自旋 a*", "Kerr spin a*"), spin)
        elif b.role != "galaxy":
            mass = _dspin(b.rest_mass, 0.01, 500.0, 0.1, 4, lambda v: _upd("rest_mass", v))
            fm.addRow(L("静质量 m₀", "Rest mass m₀"), self._live_input("rest_mass", mass))
        moving = not b.fixed and b.role != "galaxy" and not b.captured and not b.decayed
        if moving:
            def clear_vector(velocity: bool) -> None:
                if not (b.speed() if velocity else b.force_x or b.force_y):
                    return
                self.before_edit()
                if velocity:
                    b.vx = b.vy = 0.0
                    b.turnaround_origin = (b.x, b.y)
                    b.turnaround_done = False
                    self.world.sync_gr_state_from_cartesian(b)
                else:
                    b.force_x = b.force_y = 0.0
                self._commit()
                _sync_controls()

            # Place vectors directly below the object name, above the live readouts.
            vectors = QFrame()
            vectors.setObjectName("cardBox")
            grid = QGridLayout(vectors)
            grid.setContentsMargins(8, 6, 8, 8)
            grid.setSpacing(4)
            cols = (L("拖动设置", "Drag"), "X", "Y", "")
            for i, label in enumerate(cols):
                heading = QLabel(label)
                heading.setAlignment(Qt.AlignmentFlag.AlignCenter)
                heading.setObjectName("mutedLabel")
                grid.addWidget(heading, 0, i)
            for column in (1, 2):
                grid.setColumnStretch(column, 1)

            def vector_row(row: int, velocity: bool) -> None:
                tool = "rel_velocity" if velocity else "rel_force"
                label = L("速度 I", "Speed I") if velocity else L("外力 F", "Force F")
                button = QPushButton(label)
                button.setObjectName(tool)
                button.setStyleSheet("padding: 4px 3px;")
                button.setToolTip(L("点击后在画布空白处拖动，Shift 锁轴，Ctrl 微调。",
                                    "Click here, then drag on the canvas. Shift locks an axis. Ctrl for precision."))
                button.setEnabled(self.on_tool is not None)
                if self.on_tool:
                    button.clicked.connect(lambda: self.on_tool(tool))
                grid.addWidget(button, row, 0)
                keys = ("vx", "vy") if velocity else ("force_x", "force_y")
                # Apply physical limits on commit. Applying them to the spinbox
                # itself silently drops digits while typing (e.g. 1.2 becomes .2).
                limit = 1e12
                for column, key in enumerate(keys, start=1):
                    value = getattr(b, key) / (self.world.c if velocity else 1.0)
                    field = _dspin(value, -limit, limit, 0.01 if velocity else 0.001, 6,
                                   lambda v, k=key: _upd(k, v))
                    field.setObjectName(key)
                    field.setSizePolicy(QSizePolicy.Policy.Ignored, QSizePolicy.Policy.Fixed)
                    field.setMinimumWidth(60)
                    field.setStyleSheet("padding: 3px 2px;")
                    field.setAlignment(Qt.AlignmentFlag.AlignCenter)
                    field.setAccessibleName(label + " " + cols[column])
                    field.setToolTip(f"{key}/c" if velocity else f"F{cols[column].lower()}  ·  dp/dt")
                    grid.addWidget(self._live_input(key, field), row, column)
                reset = QPushButton(L("归零", "Zero"))
                reset.setObjectName("clear_" + tool)
                reset.setStyleSheet("padding: 4px 3px;")
                reset.setToolTip(L("清零速度", "Zero velocity") if velocity else L("移除外力，保留独立推力", "Remove applied force, keep separate thrust"))
                reset.clicked.connect(lambda: clear_vector(velocity))
                grid.addWidget(reset, row, 3)

            vector_row(1, True)
            if b.can_apply_force() and (sr or gr):
                vector_row(2, False)
            units = L("速度以 c 为单位", "Speed in c")
            if "force_x" in self._live_inputs:
                local = gr and not b.newtonian_only
                units += L(" · 外力按局部无旋参考系计算", " · Local force (ZAMO)") if local else L(" · 外力按实验室系计算", " · Lab force")
            helper = QLabel(units)
            helper.setWordWrap(True)
            helper.setObjectName("mutedLabel")
            grid.addWidget(helper, 3, 0, 1, 4)
            self.prop_layout.insertWidget(1, vectors)
        probe = moving and b.role != "black_hole"
        if probe and (sr or gr or b.proper_accel):
            fm.addRow(L("推力 / 质量 α", "Thrust / mass α"), _dspin(b.proper_accel, -10.0, 10.0, 0.1, 3, lambda v: _upd("proper_accel", v)))
        if probe and (sr or gr) and b.proper_accel:
            angle = math.degrees(math.atan2(b.proper_accel_dir[1], b.proper_accel_dir[0]))

            def _set_axis(degrees: float) -> None:
                theta = math.radians(degrees)
                _upd("proper_accel_dir", (math.cos(theta), math.sin(theta)))

            fm.addRow(L("推力方向 (°)", "Thrust axis (°)"), _dspin(angle, -180.0, 180.0, 5.0, 1, _set_axis))
        if probe and sr:
            fm.addRow(L("电荷 q", "Charge q"), _dspin(b.charge, -20.0, 20.0, 0.5, 2, lambda v: _upd("charge", v)))
        if probe and mode == "gr_kerr" and not b.newtonian_only:
            fm.addRow(L("彭罗斯裂变半径", "Penrose split r"), _dspin(b.penrose_split_r, 0.0, 10.0, 0.05, 3, lambda v: _upd("penrose_split_r", v)))
        l3.addLayout(fm)
        if gr and probe and not b.newtonian_only:
            row_orbit = QHBoxLayout()
            for clockwise, caption in ((False, L("逆时针圆轨道", "CCW orbit")), (True, L("顺时针圆轨道", "CW orbit"))):
                button = QPushButton(caption)
                button.clicked.connect(lambda checked=False, cw=clockwise: _set_orbit(cw))
                orbit_buttons[clockwise] = button
                row_orbit.addWidget(button)
            l3.addLayout(row_orbit)
            _sync_controls()
        self.prop_layout.addWidget(c3)

        # Keep incompatible SR settings accessible so they can be cleared after switching modes.
        has_sr_events = b.spring_k or b.decay_tau0 or b.turnaround_dist or b.collision_mode != "none"
        if probe and (sr or has_sr_events):
            c4 = QFrame()
            c4.setObjectName("cardBox")
            l4 = QVBoxLayout(c4)
            l4.setContentsMargins(10, 8, 10, 8)
            t4 = QLabel(L("狭义相对论事件", "SR EVENTS"))
            t4.setObjectName("sectionTitle")
            l4.addWidget(t4)
            fm4 = QFormLayout()
            fm4.setSpacing(6)

            cmb_col = QComboBox()
            cur_c = 0
            for idx, (ck, czh, cen) in enumerate(_COLLISION_MODES):
                cmb_col.addItem(L(czh, cen), ck)
                if ck == b.collision_mode:
                    cur_c = idx
            cmb_col.setCurrentIndex(cur_c)
            cmb_col.currentIndexChanged.connect(
                lambda i: _upd("collision_mode", str(cmb_col.itemData(i)))
            )
            fm4.addRow(L("碰撞模式", "Collision"), cmb_col)
            fm4.addRow(L("μ子衰变寿命 τ₀", "Decay Lifetime τ₀"), _dspin(b.decay_tau0, 0.0, 50.0, 0.1, 3, lambda v: _upd("decay_tau0", v)))
            trip = _dspin(b.turnaround_dist, 0.0, 200.0, 0.5, 2, lambda v: _upd("turnaround_dist", v))
            trip.setToolTip(L("仅适用于无外力的惯性飞行，设为 0 关闭。", "For inertial motion only. Set to 0 to disable."))
            fm4.addRow(L("惯性折返距 D", "Turnaround D"), trip)
            fm4.addRow(L("弹簧刚度 k", "Spring k"), _dspin(b.spring_k, 0.0, 50.0, 0.2, 2, lambda v: _upd("spring_k", v)))
            if b.spring_k > 0.0:
                fm4.addRow(L("弹簧锚点 X", "Spring Anchor X"), _dspin(b.spring_ax, -500, 500, 0.2, 2, lambda v: _upd("spring_ax", v)))
                fm4.addRow(L("弹簧锚点 Y", "Spring Anchor Y"), _dspin(b.spring_ay, -500, 500, 0.2, 2, lambda v: _upd("spring_ay", v)))
            l4.addLayout(fm4)
            self.prop_layout.addWidget(c4)

        self.prop_layout.addStretch(1)
        self.update_live_telemetry()

    def _build_photon_inspector(self, ph: RelativisticPhoton) -> None:
        L = self.i18n.L
        u = self.world.length_unit

        c1 = QFrame()
        c1.setObjectName("cardBox")
        l1 = QVBoxLayout(c1)
        l1.setContentsMargins(10, 8, 10, 8)
        l1.setSpacing(6)
        t1 = QLabel(L("光子", "PHOTON"))
        t1.setObjectName("sectionTitle")
        l1.addWidget(t1)
        ed = QLineEdit(ph.name)
        ed.editingFinished.connect(lambda: self._rename(ph, ed))
        l1.addWidget(ed)

        row_act = QHBoxLayout()
        if self.on_duplicate is not None:
            btn_dup = QPushButton(L("复制 (Ctrl+D)", "Duplicate"))
            btn_dup.clicked.connect(self.on_duplicate)
            row_act.addWidget(btn_dup)
        if self.on_delete is not None:
            btn_del = QPushButton(L("删除光子 (Del)", "Delete Photon"))
            btn_del.setObjectName("dangerBtn")
            btn_del.clicked.connect(self.on_delete)
            row_act.addWidget(btn_del)
        l1.addLayout(row_act)
        self.prop_layout.addWidget(c1)

        c2 = QFrame()
        c2.setObjectName("cardBox")
        l2 = QVBoxLayout(c2)
        l2.setContentsMargins(10, 8, 10, 8)
        t2 = QLabel(L("实时光子遥测", "LIVE PHOTON TELEMETRY"))
        t2.setObjectName("sectionTitle")
        l2.addWidget(t2)
        self._live_tel_lbl = QLabel()
        self._live_tel_lbl.setObjectName("telemetryReadout")
        self._live_tel_lbl.setWordWrap(True)
        self._live_tel_lbl.setMinimumHeight(76)
        l2.addWidget(self._live_tel_lbl)
        self.prop_layout.addWidget(c2)

        c3 = QFrame()
        c3.setObjectName("cardBox")
        l3 = QVBoxLayout(c3)
        l3.setContentsMargins(10, 8, 10, 8)
        t3 = QLabel(L("光子发射与散射参数", "EMISSION & SCATTERING"))
        t3.setObjectName("sectionTitle")
        l3.addWidget(t3)

        def _upd_p(attr: str, val: Any) -> None:
            self.before_edit()
            setattr(ph, attr, val)
            if attr == "wavelength_nm":
                ph.obs_wavelength_nm = val
            if attr in ("x", "y", "flat_reference", "wavelength_nm"):
                self.world.sync_gr_state_from_cartesian(ph)
            if attr == "compton_scatter_deg":
                ph.compton_done = False
            self._commit()

        def _upd_ang(deg: float) -> None:
            self.before_edit()
            rad = math.radians(deg)
            ph.kx, ph.ky = math.cos(rad), math.sin(rad)
            self.world.sync_gr_state_from_cartesian(ph)
            self._commit()

        fm = QFormLayout()
        fm.setSpacing(6)
        for axis in ("x", "y"):
            field = _dspin(getattr(ph, axis), -500, 500, 0.2, 3, lambda v, key=axis: _upd_p(key, v))
            fm.addRow(f"{axis.upper()} ({u})", self._live_input(axis, field))
        ang_deg = math.degrees(math.atan2(ph.ky, ph.kx))
        angle = _dspin(ang_deg, -180, 180, 5.0, 1, _upd_ang)
        fm.addRow(L("传播方向 θ (°)", "Beam angle θ (°)"), self._live_input("angle", angle))
        energy = _dspin(ph.energy, 0.0001, 50.0, 0.1, 4, lambda v: _upd_p("energy", v))
        fm.addRow(L("光子能量 E_γ", "Energy E_γ (mc²)"), self._live_input("energy", energy))
        fm.addRow(L("初始波长 λ₀ (nm)", "Rest λ₀ (nm)"), _dspin(ph.wavelength_nm, 1.0, 10000.0, 10.0, 1, lambda v: _upd_p("wavelength_nm", v)))
        if self.world.effective_physics_mode() == "sr_kinematics":
            fm.addRow(L("散射角 ° (0 自动)", "Scatter ° (0 auto)"), _dspin(ph.compton_scatter_deg, -180.0, 180.0, 15.0, 1, lambda v: _upd_p("compton_scatter_deg", v)))
        else:
            chk_flat = QCheckBox(L("平直时空基准光 (忽略弯曲)", "Flat-spacetime control ray"))
            chk_flat.setChecked(ph.flat_reference)
            chk_flat.toggled.connect(lambda v: _upd_p("flat_reference", bool(v)))
            fm.addRow(chk_flat)
        l3.addLayout(fm)
        self.prop_layout.addWidget(c3)

        self.prop_layout.addStretch(1)
        self.update_live_telemetry()

    def update_live_telemetry(self) -> None:
        if self._running and self.world.effective_physics_mode() == "cosmology_flrw":
            with QSignalBlocker(self.sp_a0):
                if self.world.scale_factor_a > self.sp_a0.maximum():
                    self.sp_a0.setMaximum(self.world.scale_factor_a * 2)
                self.sp_a0.setValue(self.world.scale_factor_a)
        if self._live_tel_lbl is None or self._sel_id is None:
            return
        fmt = self.i18n.fmt
        L = self.i18n.L
        u = self.world.length_unit
        tu = self.world.time_unit

        if self._sel_kind == "photon":
            ph = self.world.get_photon_by_id(self._sel_id)
            if ph is None:
                return
            if self._running:
                self._reflect_motion(ph)
            ang = math.degrees(math.atan2(ph.ky, ph.kx))
            lines = [
                f"{L('坐标', 'Pos')}: ({fmt(ph.x)}, {fmt(ph.y)}) {u}   θ = {ang:+.1f}°",
                f"E_γ = {fmt(ph.energy)} mc²   λ_obs = {ph.obs_wavelength_nm:.1f} nm",
                f"t = {fmt(self.world.time)} {tu}",
            ]
            if ph.captured:
                lines.append(L("已被捕获", "Captured"))
            elif ph.compton_done:
                lines.append(L("已发生康普顿散射", "Compton scattered"))
            self._live_tel_lbl.setText("\n".join(lines))
            return

        b = self.world.get_body_by_id(self._sel_id)
        if b is None:
            return
        if self._running:
            self._reflect_motion(b)
        lines = [f"{L('坐标', 'Pos')}: ({fmt(b.x)}, {fmt(b.y)}) {u}"]
        mode = self.world.effective_physics_mode()
        if b.role == "galaxy":
            lines.extend([
                f"a = {fmt(self.world.scale_factor_a)}   H = {fmt(self.world.hubble_h)} / {tu}",
                f"Hd/c = {fmt(b.redshift_z)}",
                f"t = {fmt(self.world.time)} {tu}",
            ])
        elif b.role == "black_hole":
            lines.append(f"M = {fmt(b.rest_mass)}   r_s = {fmt(b.r_s)} {u}")
            if mode == "gr_kerr":
                r_plus = 0.5 * b.r_s * (1.0 + math.sqrt(1.0 - b.spin_a ** 2))
                lines.append(f"a* = {fmt(b.spin_a)}   r₊ = {fmt(r_plus)} {u}")
            elif mode == "gr_binary_gw":
                lines.append(f"|v|/c = {fmt(b.speed() / self.world.c)}   h₊ = {fmt(self.world.gw_strain_plus)}")
            lines.append(f"t = {fmt(self.world.time)} {tu}")
        else:
            gr = mode in ("gr_schwarzschild", "gr_kerr") and not b.newtonian_only
            factor = "dt/dτ" if gr else "γ"
            lines.append(f"|v|/c = {fmt(b.speed() / self.world.c)}   {factor} = {fmt(b.gamma)}")
            lines.append(f"τ = {fmt(b.proper_time)} {tu}   t = {fmt(self.world.time)} {tu}")
            if gr:
                if not b.fixed:
                    lines.append(f"E_GR = {fmt(b.gr_energy)}   L_z = {fmt(b.gr_ang_mom)}")
                if abs(b.redshift_z) > 1e-4:
                    lines.append(f"{L('引力红移', 'Gravitational shift')} z = {b.redshift_z:+.3f}")
            else:
                lines.append(f"m₀ = {fmt(b.rest_mass)}   E = {fmt(b.relativistic_energy(self.world.c))}")
        if not b.alive:
            lines.append(L("已并合", "Merged"))
        elif b.decayed:
            lines.append(L("已衰变", "Decayed"))
        elif b.captured:
            lines.append(L("已被捕获", "Captured"))
        self._live_tel_lbl.setText("\n".join(lines))
