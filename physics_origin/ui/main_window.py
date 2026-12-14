"""Main Native Qt 6 Window for Physics Origin (Dual-Realm: Classical Physics ⇄ Large-Scale Relativity)."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from PySide6.QtCore import Qt, QTimer
from PySide6.QtGui import QAction, QColor, QFont, QIcon, QKeySequence, QPixmap, QStandardItem, QStandardItemModel
from PySide6.QtWidgets import (
    QApplication,
    QComboBox,
    QFileDialog,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QMainWindow,
    QMenu,
    QMessageBox,
    QPushButton,
    QSlider,
    QStackedWidget,
    QToolButton,
    QVBoxLayout,
    QWidget,
)

from ..core.world import PhysicsWorld
from ..presets.templates import TEMPLATE_CATEGORIES, build_template
from ..relativity.presets import REL_TEMPLATE_CATEGORIES, build_relativistic_template
from ..relativity.world import RelativisticWorld
from .i18n import SettingsAndI18n
from .inspector import StudioInspector
from .relativity_inspector import RelativityInspector
from .relativity_viewport import RelativityViewport
from .settings_dialog import SettingsDialog
from .theme import (
    apply_win32_dark_titlebar,
    build_stylesheet,
    inspector_width_for_scale,
    make_tool_icon,
    resource_path,
)
from .viewport import PhysicsViewport

SHELF_TOOLS: list[tuple[str, str, str, str]] = [
    ("select", "选择", "Select", "V"),
    ("particle", "质点", "Point", "M"),
    ("box", "矩形", "Box", "B"),
    ("circle", "圆柱", "Circle", "C"),
    ("wedge", "斜面", "Wedge", "W"),
    ("arc", "圆弧", "Arc", "A"),
    ("conveyor", "传送带", "Belt", "T"),
    ("field", "电磁场", "Field", "E"),
    ("optics", "光源", "Optics", "O"),
    ("velocity", "初速", "Vel", "U"),
    ("force", "外力", "Force", "F"),
    ("pin", "铰链", "Pin", "J"),
    ("prismatic", "导轨", "Rail", "G"),
    ("weld", "固接", "Weld", "K"),
    ("spring", "弹簧", "Spring", "S"),
    ("rod", "轻杆", "Rod", "L"),
    ("pulley", "滑轮", "Pulley", "P"),
]

REL_SHELF_TOOLS: list[tuple[str, str, str, str]] = [
    ("select", "观测", "Select", "V"),
    ("rel_star", "星体", "Probe", "M"),
    ("rel_photon", "光子", "Photon", "O"),
    ("rel_bh", "黑洞", "BHole", "B"),
    ("rel_clock", "原子钟", "Clock", "K"),
]


class PhysicsOriginWindow(QMainWindow):
    """Pure Native Qt 6 Desktop Studio Window supporting Classical & Relativistic Physics Realms."""

    def __init__(
        self,
        i18n: SettingsAndI18n,
        initial_template: str | None = None,
        initial_realm: str | None = None,
    ) -> None:
        super().__init__()
        self.i18n = i18n
        if initial_realm in ("classical", "relativity"):
            self.i18n.settings["realm"] = initial_realm

        self.world = PhysicsWorld()
        self.rel_world = RelativisticWorld()

        self.is_running: bool = False
        self.sim_speed: float = 1.0
        self.current_classical_key: str = (
            initial_template if (initial_template and self.i18n.active_realm == "classical") else "prism_dispersion"
        )
        self.current_rel_key: str = (
            initial_template
            if (initial_template and self.i18n.active_realm == "relativity")
            else "schwarzschild_precession"
        )
        self.current_file_path: str | None = None
        self._undo_stack: list[dict[str, Any]] = []
        self._suppress_template_sig: bool = False
        self._suppress_scrubber: bool = False
        self._frame_tick: int = 0
        self._settings_dlg: SettingsDialog | None = None

        self.setWindowTitle("Physics Origin — Classical & Relativistic Physics Studio")
        self.resize(1420, 860)
        self.setMinimumSize(1080, 680)

        icon_p = resource_path("assets/icon.png")
        if not icon_p.exists():
            icon_p = resource_path("assets/icon.ico")
        if icon_p.exists():
            self.setWindowIcon(QIcon(str(icon_p)))

        central = QWidget()
        self.setCentralWidget(central)
        outer = QVBoxLayout(central)
        outer.setContentsMargins(0, 0, 0, 0)
        outer.setSpacing(0)

        # 1. Topbar (with Classical ⇄ Relativity switcher + 3-theme selector)
        self._build_topbar()
        outer.addWidget(self.topbar)

        # 2. Middle Workspace (Stacked Left Shelf + Stacked Viewport + Stacked Inspector)
        mid = QHBoxLayout()
        mid.setContentsMargins(0, 0, 0, 0)
        mid.setSpacing(0)

        self.shelf_stack = QStackedWidget()
        self.shelf_stack.setFixedWidth(104)
        self._build_tool_shelves()
        mid.addWidget(self.shelf_stack)

        self.viewport_stack = QStackedWidget()
        self.viewport = PhysicsViewport(
            world=self.world,
            i18n=self.i18n,
            is_running_fn=lambda: self.is_running,
            push_undo_fn=self.push_undo,
            parent=self,
        )
        self.viewport.selection_changed.connect(self._on_viewport_selection_changed)
        self.viewport.scene_modified.connect(self._on_scene_modified)

        self.rel_viewport = RelativityViewport(
            world=self.rel_world,
            i18n=self.i18n,
            is_running_fn=lambda: self.is_running,
            parent=self,
        )
        self.rel_viewport.selection_changed.connect(self._on_rel_selection_changed)
        self.rel_viewport.scene_modified.connect(self._on_rel_scene_modified)

        self.viewport_stack.addWidget(self.viewport)
        self.viewport_stack.addWidget(self.rel_viewport)
        mid.addWidget(self.viewport_stack, 1)

        self.inspector_stack = QStackedWidget()
        self.inspector = StudioInspector(
            world=self.world,
            i18n=self.i18n,
            on_select=self._on_inspector_select,
            on_modified=self._on_scene_modified,
            on_duplicate=self.duplicate_selected,
            on_delete=self.delete_selected,
            parent=self,
        )
        self.rel_inspector = RelativityInspector(
            world=self.rel_world,
            i18n=self.i18n,
            on_select=self._on_rel_inspector_select,
            on_modified=self._on_rel_scene_modified,
            parent=self,
        )
        self.inspector_stack.addWidget(self.inspector)
        self.inspector_stack.addWidget(self.rel_inspector)
        mid.addWidget(self.inspector_stack)
        outer.addLayout(mid, 1)

        # 3. Bottom Timeline Transport Bar
        self._build_timeline_bar()
        outer.addWidget(self.timeline_bar)

        # 4. Keyboard Shortcuts
        self._setup_shortcuts()

        # 5. Initialize both worlds & apply active realm/theme
        self.load_classical_template(self.current_classical_key)
        self.load_relativity_template(self.current_rel_key)
        self.set_realm(self.i18n.active_realm, persist=False)

        # 6. 60 Hz Native Qt Simulation Timer
        self.timer = QTimer(self)
        self.timer.setInterval(16)
        self.timer.timeout.connect(self._on_sim_tick)
        self.timer.start()

    @property
    def is_relativity(self) -> bool:
        return self.i18n.active_realm == "relativity"

    def showEvent(self, event: Any) -> None:
        super().showEvent(event)
        apply_win32_dark_titlebar(int(self.winId()), self.i18n.active_theme != "blueprint")

    # ==================== TOPBAR ====================

    def _build_topbar(self) -> None:
        self.topbar = QFrame()
        self.topbar.setObjectName("topbar")
        self.topbar.setFixedHeight(48)
        lay = QHBoxLayout(self.topbar)
        lay.setContentsMargins(10, 4, 10, 4)
        lay.setSpacing(6)

        # Brand icon + title
        self.lbl_logo = QLabel()
        ico64 = resource_path("assets/icon-64.png")
        if not ico64.exists():
            ico64 = resource_path("assets/icon.png")
        if ico64.exists():
            pm = QPixmap(str(ico64)).scaled(
                28, 28, Qt.AspectRatioMode.KeepAspectRatio, Qt.TransformationMode.SmoothTransformation
            )
            self.lbl_logo.setPixmap(pm)
        lay.addWidget(self.lbl_logo)

        self.lbl_brand = QLabel("Physics Origin")
        self.lbl_brand.setObjectName("brandTitle")
        lay.addWidget(self.lbl_brand)

        # Dual-Realm Switcher Pill (Classical ⇄ Relativity)
        realm_box = QFrame()
        realm_box.setObjectName("realmSwitchBox")
        rl = QHBoxLayout(realm_box)
        rl.setContentsMargins(2, 2, 2, 2)
        rl.setSpacing(2)
        self.btn_realm_classical = QPushButton()
        self.btn_realm_classical.setObjectName("realmClassicalBtn")
        self.btn_realm_classical.setCheckable(True)
        self.btn_realm_classical.clicked.connect(lambda: self.set_realm("classical"))
        self.btn_realm_relativity = QPushButton()
        self.btn_realm_relativity.setObjectName("realmRelativityBtn")
        self.btn_realm_relativity.setCheckable(True)
        self.btn_realm_relativity.clicked.connect(lambda: self.set_realm("relativity"))
        rl.addWidget(self.btn_realm_classical)
        rl.addWidget(self.btn_realm_relativity)
        lay.addWidget(realm_box)

        # Model Selector ComboBox (switches dynamically between 48 Classical & 10 Relativistic models!)
        self.cmb_template = QComboBox()
        self.cmb_template.setMinimumWidth(220)
        self.cmb_template.setMaximumWidth(350)
        self.cmb_template.setMaxVisibleItems(24)
        self.cmb_template.currentIndexChanged.connect(self._on_template_combo_changed)
        lay.addWidget(self.cmb_template, 1)

        # File & Edit quick actions
        self.btn_new = QPushButton()
        self.btn_new.clicked.connect(self._on_new_clicked)
        self.btn_open = QPushButton()
        self.btn_open.clicked.connect(self.open_scene_dialog)
        self.btn_save = QPushButton()
        self.btn_save.clicked.connect(self.save_scene_dialog)
        self.btn_shot = QPushButton()
        self.btn_shot.clicked.connect(self.save_snapshot_dialog)
        self.btn_undo = QPushButton()
        self.btn_undo.clicked.connect(self.undo)
        for b in (self.btn_new, self.btn_open, self.btn_save, self.btn_shot, self.btn_undo):
            lay.addWidget(b)

        self.lbl_mode = QLabel()
        self.lbl_mode.setObjectName("modeBadgePaused")
        lay.addWidget(self.lbl_mode)

        lay.addStretch(1)

        # Viewport Overlay Pills
        self._overlay_btns: dict[str, QPushButton] = {}
        for key in ("showGrid", "snapToGrid", "showVelocity", "showForces", "showCom", "showTrails", "showOscilloscope"):
            btn = QPushButton()
            btn.setObjectName("overlayPill")
            btn.setCheckable(True)
            btn.clicked.connect(lambda checked, k=key: self._toggle_overlay(k, checked))
            self._overlay_btns[key] = btn
            lay.addWidget(btn)

        # 3-Theme Selector Dropdown Button (Cosmos / Obsidian / Blueprint — free switch in any realm!)
        self.btn_theme = QPushButton()
        self.btn_theme.setMinimumWidth(78)
        self.theme_menu = QMenu(self)
        self._theme_actions: dict[str, QAction] = {}
        for tkey in ("obsidian", "cosmos", "blueprint"):
            act = QAction(self)
            act.setCheckable(True)
            act.triggered.connect(lambda _=False, tk=tkey: self.choose_theme(tk))
            self.theme_menu.addAction(act)
            self._theme_actions[tkey] = act
        self.btn_theme.setMenu(self.theme_menu)
        lay.addWidget(self.btn_theme)

        self.btn_settings = QPushButton("⚙")
        self.btn_settings.setFixedWidth(34)
        self.btn_settings.clicked.connect(self.open_settings_dialog)
        lay.addWidget(self.btn_settings)

    # ==================== LEFT TOOL SHELVES ====================

    def _build_tool_shelves(self) -> None:
        # Page 0: Classical 17-Tool CAD Shelf
        classical_shelf = QFrame()
        classical_shelf.setObjectName("toolShelf")
        clay = QVBoxLayout(classical_shelf)
        clay.setContentsMargins(5, 8, 5, 8)
        cgrid = QGridLayout()
        cgrid.setContentsMargins(0, 0, 0, 0)
        cgrid.setHorizontalSpacing(4)
        cgrid.setVerticalSpacing(4)
        self._tool_buttons: dict[str, QToolButton] = {}
        for idx, (tid, _zh, _en, _key) in enumerate(SHELF_TOOLS):
            btn = QToolButton()
            btn.setObjectName("shelfToolBtn")
            btn.setCheckable(True)
            btn.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextUnderIcon)
            btn.setFixedSize(44, 42)
            btn.setChecked(tid == "select")
            btn.clicked.connect(lambda _=False, t=tid: self.select_tool(t))
            self._tool_buttons[tid] = btn
            cgrid.addWidget(btn, idx // 2, idx % 2)
        clay.addLayout(cgrid)
        clay.addStretch(1)
        self.shelf_stack.addWidget(classical_shelf)

        # Page 1: Relativistic 5-Tool Spacetime Shelf
        rel_shelf = QFrame()
        rel_shelf.setObjectName("toolShelf")
        rlay = QVBoxLayout(rel_shelf)
        rlay.setContentsMargins(5, 10, 5, 8)
        rgrid = QGridLayout()
        rgrid.setContentsMargins(0, 0, 0, 0)
        rgrid.setHorizontalSpacing(4)
        rgrid.setVerticalSpacing(6)
        self._rel_tool_buttons: dict[str, QToolButton] = {}
        for idx, (tid, _zh, _en, _key) in enumerate(REL_SHELF_TOOLS):
            btn = QToolButton()
            btn.setObjectName("shelfToolBtn")
            btn.setCheckable(True)
            btn.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextUnderIcon)
            btn.setFixedSize(44, 46)
            btn.setChecked(tid == "select")
            btn.clicked.connect(lambda _=False, t=tid: self.select_rel_tool(t))
            self._rel_tool_buttons[tid] = btn
            rgrid.addWidget(btn, idx // 2, idx % 2)
        rlay.addLayout(rgrid)
        rlay.addStretch(1)
        self.shelf_stack.addWidget(rel_shelf)

    # ==================== BOTTOM TIMELINE TRANSPORT BAR ====================

    def _build_timeline_bar(self) -> None:
        self.timeline_bar = QFrame()
        self.timeline_bar.setObjectName("timelineBar")
        self.timeline_bar.setFixedHeight(44)
        lay = QHBoxLayout(self.timeline_bar)
        lay.setContentsMargins(10, 4, 12, 4)
        lay.setSpacing(7)

        self.btn_rewind = QPushButton()
        self.btn_rewind.clicked.connect(self.rewind_to_start)
        lay.addWidget(self.btn_rewind)

        self.btn_play = QPushButton()
        self.btn_play.setObjectName("primaryBtn")
        self.btn_play.setMinimumWidth(96)
        self.btn_play.clicked.connect(self.toggle_play)
        lay.addWidget(self.btn_play)

        self.btn_step = QPushButton()
        self.btn_step.clicked.connect(self.step_once)
        lay.addWidget(self.btn_step)

        self.cmb_speed = QComboBox()
        for spd, lbl in ((0.1, "0.1×"), (0.25, "0.25×"), (0.5, "0.5×"), (1.0, "1.0×"), (2.0, "2.0×")):
            self.cmb_speed.addItem(lbl, spd)
        self.cmb_speed.setCurrentIndex(3)
        self.cmb_speed.setFixedWidth(68)
        self.cmb_speed.currentIndexChanged.connect(
            lambda: setattr(self, "sim_speed", float(self.cmb_speed.currentData()))
        )
        lay.addWidget(self.cmb_speed)

        self.lbl_time = QLabel("t = 0.000 s")
        self.lbl_time.setObjectName("telemetryReadout")
        self.lbl_time.setMinimumWidth(104)
        lay.addWidget(self.lbl_time)

        self.scrubber = QSlider(Qt.Orientation.Horizontal)
        self.scrubber.setRange(0, 0)
        self.scrubber.valueChanged.connect(self._on_scrub_changed)
        lay.addWidget(self.scrubber, 1)

        self.lbl_stats = QLabel()
        self.lbl_stats.setObjectName("telemetryReadout")
        lay.addWidget(self.lbl_stats)

    # ==================== SHORTCUTS ====================

    def _setup_shortcuts(self) -> None:
        def bind(seq: str, fn: Any) -> None:
            act = QAction(self)
            act.setShortcut(QKeySequence(seq))
            act.setShortcutContext(Qt.ShortcutContext.WindowShortcut)
            act.triggered.connect(fn)
            self.addAction(act)

        bind("Space", self.toggle_play)
        bind(".", self.step_once)
        bind("Shift+R", self.rewind_to_start)
        bind("Ctrl+,", self.open_settings_dialog)
        bind("Ctrl+N", self._on_new_clicked)
        bind("Ctrl+O", self.open_scene_dialog)
        bind("Ctrl+S", self.save_scene_dialog)
        bind("Ctrl+Shift+S", self.save_scene_as_dialog)
        bind("F12", self.save_snapshot_dialog)
        bind("Ctrl+Z", self.undo)
        bind("Ctrl+D", self.duplicate_selected)
        bind("Delete", self.delete_selected)
        bind("Home", self._reset_active_view)
        bind("Ctrl+Tab", lambda: self.set_realm("classical" if self.is_relativity else "relativity"))

        for tid, _zh, _en, key in SHELF_TOOLS:
            bind(key, lambda _=False, t=tid: self._hotkey_tool(t))

    def _hotkey_tool(self, tid: str) -> None:
        if not self.is_relativity:
            self.select_tool(tid)
        else:
            mapping = {"select": "select", "particle": "rel_star", "optics": "rel_photon", "box": "rel_bh", "weld": "rel_clock"}
            if tid in mapping:
                self.select_rel_tool(mapping[tid])

    def _reset_active_view(self) -> None:
        if self.is_relativity:
            self.rel_viewport.reset_view()
        else:
            self.viewport.reset_view()

    # ==================== REALM SWITCHING (CLASSICAL ⇄ RELATIVITY) ====================

    def set_realm(self, realm: str, persist: bool = True) -> None:
        self.set_running(False)
        self.i18n.settings["realm"] = realm
        # Automatically sync active realm's dedicated default (or user-overridden) theme!
        self.i18n.settings["theme"] = self.i18n.active_theme
        if persist:
            self.i18n.save()

        is_rel = realm == "relativity"
        self.btn_realm_classical.setChecked(not is_rel)
        self.btn_realm_relativity.setChecked(is_rel)

        idx = 1 if is_rel else 0
        self.shelf_stack.setCurrentIndex(idx)
        self.viewport_stack.setCurrentIndex(idx)
        self.inspector_stack.setCurrentIndex(idx)

        # Hide classical-only overlay pills (Snap, Force, CoM) in Relativity mode for a clean topbar
        for k in ("snapToGrid", "showForces", "showCom"):
            self._overlay_btns[k].setVisible(not is_rel)
        self.btn_undo.setVisible(not is_rel)

        self.apply_settings_and_theme()
        if is_rel:
            self.rel_viewport.fit_scene()
            self.rel_viewport.update()
        else:
            self.viewport.fit_scene()
            self.viewport.update()
        self._update_timeline_ui()

    def choose_theme(self, theme_name: str) -> None:
        self.i18n.set_active_theme(theme_name)
        self.i18n.save()
        self.apply_settings_and_theme()

    # ==================== TEMPLATE POPULATION & LOADING ====================

    def _populate_template_combo(self) -> None:
        self._suppress_template_sig = True
        model = QStandardItemModel()
        theme = self.i18n.active_theme
        if theme == "cosmos":
            hdr_bg, hdr_fg = QColor("#201840"), QColor("#f5a623")
        elif theme == "blueprint":
            hdr_bg, hdr_fg = QColor("#dbe7f6"), QColor("#0369a1")
        else:
            hdr_bg, hdr_fg = QColor("#18253d"), QColor("#38d9f5")
        hdr_font = QFont("Segoe UI", 9, QFont.Weight.Bold)

        cats = REL_TEMPLATE_CATEGORIES if self.is_relativity else TEMPLATE_CATEGORIES
        active_key = self.current_rel_key if self.is_relativity else self.current_classical_key
        selected_row = -1
        row_idx = 0

        for cat_idx, keys in cats:
            label = (
                self.i18n.rel_category_label(cat_idx)
                if self.is_relativity
                else self.i18n.category_label(cat_idx)
            )
            hdr = QStandardItem(label)
            hdr.setFlags(Qt.ItemFlag.NoItemFlags)
            hdr.setBackground(hdr_bg)
            hdr.setForeground(hdr_fg)
            hdr.setFont(hdr_font)
            model.appendRow(hdr)
            row_idx += 1

            for k in keys:
                item = QStandardItem("  " + self.i18n.template_title(k))
                item.setData(k, Qt.ItemDataRole.UserRole)
                model.appendRow(item)
                if k == active_key:
                    selected_row = row_idx
                row_idx += 1

        self.cmb_template.setModel(model)
        if selected_row >= 0:
            self.cmb_template.setCurrentIndex(selected_row)
        self._suppress_template_sig = False

    def _on_template_combo_changed(self, idx: int) -> None:
        if self._suppress_template_sig or idx < 0:
            return
        key = self.cmb_template.itemData(idx, Qt.ItemDataRole.UserRole)
        if not isinstance(key, str) or not key:
            return
        if self.is_relativity:
            self.load_relativity_template(key)
        else:
            self.load_classical_template(key)

    def load_classical_template(self, key: str) -> None:
        self.set_running(False)
        self.current_classical_key = key
        self.current_file_path = None
        self._undo_stack.clear()

        sel_body_id = build_template(key, self.world)
        self.world.max_history_frames = int(self.i18n.settings.get("maxHistoryFrames", 1800))
        self.world.max_trail_length = int(self.i18n.settings.get("maxTrailLength", 320))
        self.i18n.translate_world_entities(self.world)
        self.world.capture_authored_state()

        if not self.is_relativity:
            self._sync_template_combo_selection(key)
        self.viewport.scope.clear()
        self.viewport.scope.push_sample(self.world, self.world.get_body_by_id(sel_body_id))
        self.viewport.fit_scene()
        self.inspector.sync_global_fields()
        if sel_body_id is not None:
            self.viewport.set_selection("body", sel_body_id)
        else:
            self.viewport.set_selection(None, None)
        self._update_timeline_ui()

    def load_relativity_template(self, key: str) -> None:
        self.set_running(False)
        self.current_rel_key = key
        self.current_file_path = None

        sel_id = build_relativistic_template(key, self.rel_world)
        self.rel_world.max_history_frames = int(self.i18n.settings.get("maxHistoryFrames", 1800))
        self.rel_world.max_trail_length = max(500, int(self.i18n.settings.get("maxTrailLength", 320)) * 2)
        self.i18n.translate_world_entities(self.rel_world)
        self.rel_world.capture_authored_state()

        if self.is_relativity:
            self._sync_template_combo_selection(key)
        self.rel_viewport.scope.clear()
        self.rel_viewport.scope.push_sample(self.rel_world, self.rel_world.get_body_by_id(sel_id))
        self.rel_viewport.fit_scene()
        self.rel_inspector.sync_global_fields()
        self.rel_viewport.set_selection(sel_id)
        self._update_timeline_ui()

    def _sync_template_combo_selection(self, key: str) -> None:
        self._suppress_template_sig = True
        for i in range(self.cmb_template.count()):
            if self.cmb_template.itemData(i, Qt.ItemDataRole.UserRole) == key:
                self.cmb_template.setCurrentIndex(i)
                break
        self._suppress_template_sig = False

    def _on_new_clicked(self) -> None:
        if self.is_relativity:
            self.load_relativity_template("schwarzschild_precession")
        else:
            self.load_classical_template("empty")

    # ==================== SETTINGS, THEME & RETRANSLATION ====================

    def apply_settings_and_theme(self) -> None:
        s = self.i18n.settings
        theme = self.i18n.active_theme
        ui_scale = str(s.get("uiScale", "standard"))

        app = QApplication.instance()
        if app is not None:
            app.setStyleSheet(build_stylesheet(theme, ui_scale))

        w_insp = inspector_width_for_scale(ui_scale)
        self.inspector_stack.setFixedWidth(w_insp)
        apply_win32_dark_titlebar(int(self.winId()), theme != "blueprint")

        self.world.max_history_frames = int(s.get("maxHistoryFrames", 1800))
        self.world.max_trail_length = int(s.get("maxTrailLength", 320))
        self.rel_world.max_history_frames = int(s.get("maxHistoryFrames", 1800))
        self.i18n.translate_world_entities(self.world)
        self.i18n.translate_world_entities(self.rel_world)

        icon_col = "#b8aed6" if theme == "cosmos" else ("#9ec0e6" if theme == "obsidian" else "#334d70")
        active_col = "#f5a623" if theme == "cosmos" else ("#38d9f5" if theme == "obsidian" else "#0284c7")
        for tid, btn in self._tool_buttons.items():
            btn.setIcon(make_tool_icon(tid, active_col if tid == self.viewport.tool else icon_col, 20))
        for tid, btn in self._rel_tool_buttons.items():
            btn.setIcon(make_tool_icon(tid, active_col if tid == self.rel_viewport.tool else icon_col, 20))

        for k, btn in self._overlay_btns.items():
            btn.setChecked(bool(s.get(k, True)))

        for tk, act in self._theme_actions.items():
            act.setChecked(tk == theme)

        self.retranslate()
        self.viewport._layout_overlays()
        self.viewport.update()
        self.rel_viewport._layout_overlays()
        self.rel_viewport.update()
        self.inspector.update_live_telemetry()
        self.rel_inspector.update_live_telemetry()
        self._update_timeline_ui()

    def retranslate(self) -> None:
        L = self.i18n.L
        realm_title = (
            L("相对论大尺度时空实验室", "Relativistic Spacetime Studio")
            if self.is_relativity
            else L("经典物理仿真与 CAD 实验室", "Classical Physics CAD Studio")
        )
        self.setWindowTitle(f"Physics Origin — {realm_title}")
        self.btn_realm_classical.setText(L("经典物理", "Classical"))
        self.btn_realm_relativity.setText(L("✦ 相对论", "✦ Relativity"))
        self.btn_realm_classical.setToolTip(L("切换至 48 个经典物理实验模型 (默认暗夜主题)", "Switch to 48 Classical Physics models (Obsidian default)"))
        self.btn_realm_relativity.setToolTip(L("切换至 10 个大尺度相对论时空模型 (默认深空主题)", "Switch to 10 Large-Scale Relativity models (Cosmos default)"))

        self._populate_template_combo()

        self.btn_new.setText(L("新建", "New"))
        self.btn_open.setText(L("打开", "Open"))
        self.btn_save.setText(L("保存", "Save"))
        self.btn_shot.setText(L("截图", "Shot"))
        self.btn_undo.setText(L("撤销", "Undo"))

        overlay_labels = {
            "showGrid": ("网格", "Grid"),
            "snapToGrid": ("吸附", "Snap"),
            "showVelocity": ("速度 v", "Vel v"),
            "showForces": ("受力 F/N", "Force"),
            "showCom": ("质心 CoM", "CoM"),
            "showTrails": ("轨迹", "Trails"),
            "showOscilloscope": ("示波器", "Scope"),
        }
        for k, (zh, en) in overlay_labels.items():
            self._overlay_btns[k].setText(L(zh, en))

        theme = self.i18n.active_theme
        theme_labels = {
            "obsidian": L("☾ 暗夜", "☾ Obsidian"),
            "cosmos": L("✦ 深空", "✦ Cosmos"),
            "blueprint": L("☀ 蓝图", "☀ Blueprint"),
        }
        self.btn_theme.setText(theme_labels.get(theme, "☾"))
        self.btn_theme.setToolTip(L("切换界面主题（支持深空 / 暗夜 / 蓝图自由切换）", "Switch UI Theme (Cosmos / Obsidian / Blueprint)"))

        self._theme_actions["cosmos"].setText(L("✦ 深空视界 (相对论默认)", "✦ Relativistic Cosmos (Relativity Default)"))
        self._theme_actions["obsidian"].setText(L("☾ 暗夜工程 (经典默认)", "☾ Obsidian Dark (Classical Default)"))
        self._theme_actions["blueprint"].setText(L("☀ 工程蓝图 (浅色模式)", "☀ Blueprint Light"))
        self.btn_settings.setToolTip(L("软件设置与偏好 (Ctrl+,)", "Preferences & Settings (Ctrl+,)"))

        for tid, zh, en, key in SHELF_TOOLS:
            btn = self._tool_buttons[tid]
            btn.setText(L(zh, en))
            btn.setToolTip(f"{L(zh, en)} ({key}) — {self.i18n.tool_prompt(tid)}")
        for tid, zh, en, key in REL_SHELF_TOOLS:
            btn = self._rel_tool_buttons[tid]
            btn.setText(L(zh, en))
            btn.setToolTip(f"{L(zh, en)} ({key})")

        self.btn_rewind.setText(L("⏮ 回初态", "⏮ Rewind"))
        self.btn_step.setText(L("⏭ 单步", "⏭ Step"))
        self._update_play_button()

        self.viewport.retranslate()
        self.inspector.retranslate()
        self.rel_viewport.retranslate()
        self.rel_inspector.retranslate()

    def _toggle_overlay(self, key: str, checked: bool) -> None:
        self.i18n.settings[key] = bool(checked)
        self.i18n.save()
        self.viewport._layout_overlays()
        self.viewport.update()
        self.rel_viewport._layout_overlays()
        self.rel_viewport.update()

    def open_settings_dialog(self) -> None:
        if self._settings_dlg is None:
            self._settings_dlg = SettingsDialog(
                i18n=self.i18n,
                on_changed=self.apply_settings_and_theme,
                parent=self,
            )
        else:
            self._settings_dlg.sync_from_settings()
            self._settings_dlg.retranslate()
        self._settings_dlg.exec()

    # ==================== SIMULATION LOOP & TIMELINE ====================

    def set_running(self, running: bool) -> None:
        self.is_running = running
        self._update_play_button()
        self.viewport.update()
        self.rel_viewport.update()

    def _update_play_button(self) -> None:
        L = self.i18n.L
        if self.is_running:
            self.btn_play.setText(L("⏸ 暂停", "⏸ Pause"))
            self.lbl_mode.setText(L("● 运行仿真 RUNNING", "● SIMULATING"))
            self.lbl_mode.setObjectName("modeBadgeRun")
        else:
            self.btn_play.setText(L("▶ 运行仿真", "▶ Simulate"))
            self.lbl_mode.setText(L("● 仿真已暂停 PAUSED", "● PAUSED"))
            self.lbl_mode.setObjectName("modeBadgePaused")
        self.lbl_mode.style().unpolish(self.lbl_mode)
        self.lbl_mode.style().polish(self.lbl_mode)

    def toggle_play(self) -> None:
        self.set_running(not self.is_running)

    def step_once(self) -> None:
        self.set_running(False)
        dt = (1.0 / 60.0) * self.sim_speed
        if self.is_relativity:
            n_prev = len(self.rel_world.bodies)
            self.rel_world.step(dt)
            if len(self.rel_world.bodies) != n_prev:
                self.i18n.translate_world_entities(self.rel_world)
                self.rel_inspector.refresh_outliner()
            self.rel_viewport.scope.push_sample(self.rel_world, self.rel_viewport.get_selected_body())
            self.rel_viewport.update()
            self.rel_inspector.update_live_telemetry()
        else:
            self.world.step(dt)
            self.viewport.scope.push_sample(self.world, self.viewport.get_selected_body())
            self.viewport.update()
            self.inspector.update_live_telemetry()
        self._update_timeline_ui()

    def rewind_to_start(self) -> None:
        self.set_running(False)
        if self.is_relativity:
            self.rel_world.restore_authored_state()
            self.i18n.translate_world_entities(self.rel_world)
            self.rel_viewport.scope.clear()
            self.rel_viewport.scope.push_sample(self.rel_world, self.rel_viewport.get_selected_body())
            self.rel_viewport.update()
            self.rel_inspector.sync_global_fields()
            self.rel_inspector.rebuild_selection(self.rel_viewport.selected_id)
        else:
            self.world.restore_authored_state()
            self.i18n.translate_world_entities(self.world)
            self.viewport.scope.clear()
            self.viewport.scope.push_sample(self.world, self.viewport.get_selected_body())
            self.viewport.update()
            self.inspector.sync_global_fields()
            self.inspector.rebuild_selection(self.viewport.selected_kind, self.viewport.selected_id)
        self._update_timeline_ui()

    def _on_sim_tick(self) -> None:
        if not self.is_running:
            return
        dt = (1.0 / 60.0) * self.sim_speed
        self._frame_tick += 1
        if self.is_relativity:
            n_prev = len(self.rel_world.bodies)
            self.rel_world.step(dt)
            if len(self.rel_world.bodies) != n_prev:
                self.i18n.translate_world_entities(self.rel_world)
                self.rel_inspector.refresh_outliner()
            self.rel_viewport.scope.push_sample(self.rel_world, self.rel_viewport.get_selected_body())
            self.rel_viewport.update()
            if self._frame_tick % 3 == 0:
                self.rel_inspector.update_live_telemetry()
                self._update_timeline_ui()
        else:
            self.viewport.apply_live_tug()
            self.world.step(dt)
            self.viewport.scope.push_sample(self.world, self.viewport.get_selected_body())
            self.viewport.update()
            if self._frame_tick % 3 == 0:
                self.inspector.update_live_telemetry()
                self._update_timeline_ui()

    def _on_scrub_changed(self, val: int) -> None:
        if self._suppress_scrubber:
            return
        self.set_running(False)
        if self.is_relativity:
            self.rel_world.scrub_to_history_index(val)
            self.rel_viewport.update()
            self.rel_inspector.update_live_telemetry()
        else:
            self.world.scrub_to_history_index(val)
            self.viewport.update()
            self.inspector.update_live_telemetry()
        self._update_timeline_ui(update_slider=False)

    def _update_timeline_ui(self, update_slider: bool = True) -> None:
        p_dec = int(self.i18n.settings.get("precision", 3))
        L = self.i18n.L

        if self.is_relativity:
            self.lbl_time.setText(f"t = {self.rel_world.time:.{min(2, p_dec)}f} {self.rel_world.time_unit}")
            if update_slider:
                self._suppress_scrubber = True
                max_idx = max(0, len(self.rel_world.history) - 1)
                self.scrubber.setRange(0, max_idx)
                self.scrubber.setValue(max_idx)
                self._suppress_scrubber = False
            tel = self.rel_world.compute_rel_telemetry(self.rel_viewport.get_selected_body())
            if self.rel_world.physics_mode == "cosmology_flrw":
                self.lbl_stats.setText(
                    f"a(t) {tel['scale_a']:.3f} · H {tel['hubble_h']:+.4f} · q {tel['decel_q']:+.3f} · "
                    f"{L('星系', 'Galaxies')} {len(self.rel_world.bodies)} · RK4"
                )
            else:
                self.lbl_stats.setText(
                    f"E {tel['total_e']:.{min(2, p_dec)}f} mc² · "
                    f"β_max {tel['max_beta']:.3f}c · γ_max {tel['max_gamma']:.2f} · "
                    f"{L('天体', 'Bodies')} {len(self.rel_world.bodies)} · "
                    f"{L('光子', 'γ-Rays')} {len(self.rel_world.photons)} · RK4"
                )
            return

        self.lbl_time.setText(f"t = {self.world.time:.{p_dec}f} s")
        if update_slider:
            self._suppress_scrubber = True
            max_idx = max(0, len(self.world.history) - 1)
            self.scrubber.setRange(0, max_idx)
            self.scrubber.setValue(max_idx)
            self._suppress_scrubber = False

        e = self.world.compute_energies()
        m = self.world.compute_momentum()
        hz = self.world.substeps * 60
        self.lbl_stats.setText(
            f"E {e['mechanical']:.{min(2, p_dec)}f} J · "
            f"Q {e['thermal']:.{min(2, p_dec)}f} J · "
            f"P ({m['px']:.1f}, {m['py']:.1f}) · "
            f"{L('刚体', 'B')} {len(self.world.bodies)} · "
            f"{L('约束', 'J')} {len(self.world.constraints)} · "
            f"{hz} Hz"
        )

    # ==================== TOOL, SELECTION, UNDO & FILE I/O ====================

    def select_tool(self, tool_id: str) -> None:
        self.viewport.set_tool(tool_id)
        theme = self.i18n.active_theme
        icon_col = "#b8aed6" if theme == "cosmos" else ("#9ec0e6" if theme == "obsidian" else "#334d70")
        active_col = "#f5a623" if theme == "cosmos" else ("#38d9f5" if theme == "obsidian" else "#0284c7")
        for tid, btn in self._tool_buttons.items():
            is_cur = tid == tool_id
            btn.setChecked(is_cur)
            btn.setIcon(make_tool_icon(tid, active_col if is_cur else icon_col, 20))

    def select_rel_tool(self, tool_id: str) -> None:
        self.rel_viewport.set_tool(tool_id)
        theme = self.i18n.active_theme
        icon_col = "#b8aed6" if theme == "cosmos" else ("#9ec0e6" if theme == "obsidian" else "#334d70")
        active_col = "#f5a623" if theme == "cosmos" else ("#38d9f5" if theme == "obsidian" else "#0284c7")
        for tid, btn in self._rel_tool_buttons.items():
            is_cur = tid == tool_id
            btn.setChecked(is_cur)
            btn.setIcon(make_tool_icon(tid, active_col if is_cur else icon_col, 20))

    def _on_viewport_selection_changed(self) -> None:
        self.inspector.rebuild_selection(self.viewport.selected_kind, self.viewport.selected_id)

    def _on_inspector_select(self, kind: str | None, obj_id: int | None) -> None:
        self.viewport.set_selection(kind, obj_id)

    def _on_scene_modified(self) -> None:
        self.viewport.update()
        self.inspector.refresh_outliner()
        self.inspector.update_live_telemetry()
        self._update_timeline_ui()

    def _on_rel_selection_changed(self) -> None:
        self.rel_inspector.rebuild_selection(self.rel_viewport.selected_id)

    def _on_rel_inspector_select(self, bid: int | None) -> None:
        self.rel_viewport.set_selection(bid)

    def _on_rel_scene_modified(self) -> None:
        self.rel_viewport.update()
        self.rel_inspector.refresh_outliner()
        self.rel_inspector.update_live_telemetry()
        self._update_timeline_ui()

    def push_undo(self) -> None:
        if self.is_relativity:
            return
        self._undo_stack.append(self.world.serialize_scene())
        if len(self._undo_stack) > 40:
            self._undo_stack.pop(0)

    def undo(self) -> None:
        if self.is_relativity or not self._undo_stack:
            return
        self.set_running(False)
        snap = self._undo_stack.pop()
        self.world.load_scene_data(snap)
        self.i18n.translate_world_entities(self.world)
        self.world.capture_authored_state()
        self.inspector.sync_global_fields()
        self.viewport.set_selection(None, None)
        self._update_timeline_ui()

    def duplicate_selected(self) -> None:
        if self.is_relativity or self.viewport.selected_kind != "body" or self.viewport.selected_id is None:
            return
        b = self.world.get_body_by_id(self.viewport.selected_id)
        if b is None:
            return
        self.push_undo()
        data = b.serialize()
        data.pop("id", None)
        data["x"] = b.x + 0.6
        data["y"] = b.y + 0.4
        data["name"] = b.name + " (Copy)"
        nb = self.world.add_body(data)
        self.world.capture_authored_state()
        self.viewport.set_selection("body", nb.id)
        self._on_scene_modified()

    def delete_selected(self) -> None:
        if self.is_relativity:
            bid = self.rel_viewport.selected_id
            if bid is not None and len(self.rel_world.bodies) > 1:
                self.rel_world.bodies = [x for x in self.rel_world.bodies if x.id != bid]
                self.rel_world._body_map.pop(bid, None)
                self.rel_world.capture_authored_state()
                self.rel_viewport.set_selection(None)
                self._on_rel_scene_modified()
            return
        kind = self.viewport.selected_kind
        oid = self.viewport.selected_id
        if kind is None or oid is None:
            return
        self.push_undo()
        if kind == "body":
            self.world.remove_body(oid)
        elif kind == "field":
            self.world.remove_field(oid)
        elif kind == "optics":
            self.world.remove_ray_source(oid)
        elif kind == "constraint":
            self.world.remove_constraint(oid)
        self.world.capture_authored_state()
        self.viewport.set_selection(None, None)
        self._on_scene_modified()

    def open_scene_file(self, path: str) -> None:
        try:
            data = json.loads(Path(path).read_text(encoding="utf-8"))
            self.set_running(False)
            if data.get("realm") == "relativity":
                self.rel_world.load_scene_data(data)
                self.i18n.translate_world_entities(self.rel_world)
                self.rel_world.capture_authored_state()
                self.set_realm("relativity")
                self.rel_inspector.sync_global_fields()
                self.rel_viewport.set_selection(None)
            else:
                self.world.load_scene_data(data)
                self.i18n.translate_world_entities(self.world)
                self.world.capture_authored_state()
                self.set_realm("classical")
                self.inspector.sync_global_fields()
                self.viewport.set_selection(None, None)
            self.current_file_path = path
            self._update_timeline_ui()
        except Exception as exc:
            QMessageBox.critical(self, self.i18n.L("打开文件失败", "Failed to Open Scene"), str(exc))

    def open_scene_dialog(self) -> None:
        L = self.i18n.L
        path, _ = QFileDialog.getOpenFileName(
            self,
            L("打开物理模型文件", "Open Physics Origin Scene"),
            "",
            "Physics Origin Scene (*.phso *.json);;All Files (*.*)",
        )
        if path:
            self.open_scene_file(path)

    def save_scene_dialog(self) -> None:
        if self.current_file_path:
            self._write_scene_file(self.current_file_path)
        else:
            self.save_scene_as_dialog()

    def save_scene_as_dialog(self) -> None:
        L = self.i18n.L
        default_name = self.current_rel_key if self.is_relativity else self.current_classical_key
        path, _ = QFileDialog.getSaveFileName(
            self,
            L("保存物理模型文件", "Save Physics Origin Scene"),
            f"{default_name}.phso",
            "Physics Origin Scene (*.phso);;JSON (*.json)",
        )
        if path:
            self._write_scene_file(path)

    def _write_scene_file(self, path: str) -> None:
        try:
            data = self.rel_world.serialize_scene() if self.is_relativity else self.world.serialize_scene()
            Path(path).write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
            self.current_file_path = path
        except Exception as exc:
            QMessageBox.critical(self, self.i18n.L("保存失败", "Failed to Save Scene"), str(exc))

    def save_snapshot_dialog(self) -> None:
        L = self.i18n.L
        name = self.current_rel_key if self.is_relativity else self.current_classical_key
        path, _ = QFileDialog.getSaveFileName(
            self,
            L("导出视口高清截图", "Export Viewport PNG Snapshot"),
            f"physics_origin_{name}.png",
            "PNG Image (*.png)",
        )
        if path:
            target = self.rel_viewport if self.is_relativity else self.viewport
            target.grab().save(path, "PNG")
