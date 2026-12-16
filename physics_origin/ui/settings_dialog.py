"""Native Qt preferences for the active physics lab."""

from __future__ import annotations

from typing import Callable

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QComboBox,
    QDialog,
    QFormLayout,
    QFrame,
    QHBoxLayout,
    QLabel,
    QPushButton,
    QSlider,
    QVBoxLayout,
    QWidget,
)

from .i18n import SettingsAndI18n
from .theme import apply_win32_dark_titlebar


class SettingsDialog(QDialog):
    """Preferences dialog with per-lab themes."""

    def __init__(
        self,
        i18n: SettingsAndI18n,
        on_changed: Callable[[], None],
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.i18n = i18n
        self.on_changed = on_changed
        self._suppress = False

        self.setModal(True)
        self.setMinimumWidth(470)

        root = QVBoxLayout(self)
        root.setContentsMargins(18, 16, 18, 16)
        root.setSpacing(12)

        # Header
        self.lbl_title = QLabel()
        self.lbl_title.setObjectName("dialogTitle")
        self.lbl_sub = QLabel()
        self.lbl_sub.setObjectName("mutedLabel")
        self.lbl_sub.setWordWrap(True)
        root.addWidget(self.lbl_title)
        root.addWidget(self.lbl_sub)

        # Card 1: Language & Interface Density
        card1 = QFrame()
        card1.setObjectName("settingsCard")
        c1_lay = QVBoxLayout(card1)
        c1_lay.setContentsMargins(14, 10, 14, 12)
        c1_lay.setSpacing(8)
        self.lbl_sec1 = QLabel()
        self.lbl_sec1.setObjectName("sectionTitle")
        c1_lay.addWidget(self.lbl_sec1)

        form1 = QFormLayout()
        form1.setSpacing(8)
        form1.setLabelAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)

        self.lbl_lang = QLabel()
        self.cmb_lang = QComboBox()
        self.cmb_lang.addItem("简体中文 (Simplified Chinese)", "zh-CN")
        self.cmb_lang.addItem("English (US)", "en-US")
        self.cmb_lang.currentIndexChanged.connect(self._on_lang_changed)
        form1.addRow(self.lbl_lang, self.cmb_lang)

        self.lbl_theme = QLabel()
        self.cmb_theme = QComboBox()
        for name in ("obsidian", "cosmos", "blueprint"):
            self.cmb_theme.addItem("", name)
        self.cmb_theme.currentIndexChanged.connect(self._on_theme_changed)
        form1.addRow(self.lbl_theme, self.cmb_theme)

        self.lbl_scale = QLabel()
        self.cmb_scale = QComboBox()
        self.cmb_scale.addItem("", "compact")
        self.cmb_scale.addItem("", "standard")
        self.cmb_scale.addItem("", "comfortable")
        self.cmb_scale.currentIndexChanged.connect(self._on_scale_changed)
        form1.addRow(self.lbl_scale, self.cmb_scale)

        c1_lay.addLayout(form1)
        root.addWidget(card1)

        # Card 2: Vector & Motion Trail Geometry
        card2 = QFrame()
        card2.setObjectName("settingsCard")
        c2_lay = QVBoxLayout(card2)
        c2_lay.setContentsMargins(14, 10, 14, 12)
        c2_lay.setSpacing(8)
        self.lbl_sec2 = QLabel()
        self.lbl_sec2.setObjectName("sectionTitle")
        c2_lay.addWidget(self.lbl_sec2)

        form2 = QFormLayout()
        self.vector_form = form2
        form2.setSpacing(8)
        form2.setLabelAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)

        self.lbl_vel = QLabel()
        vel_row = QHBoxLayout()
        self.sld_vel = QSlider(Qt.Orientation.Horizontal)
        self.sld_vel.setRange(10, 45)
        self.sld_vel.valueChanged.connect(self._on_vel_changed)
        self.lbl_vel_val = QLabel("0.22×")
        self.lbl_vel_val.setObjectName("telemetryReadout")
        self.lbl_vel_val.setFixedWidth(48)
        vel_row.addWidget(self.sld_vel, 1)
        vel_row.addWidget(self.lbl_vel_val)
        form2.addRow(self.lbl_vel, vel_row)

        self.lbl_force = QLabel()
        frc_row = QHBoxLayout()
        self.sld_force = QSlider(Qt.Orientation.Horizontal)
        self.sld_force.setRange(15, 100)
        self.sld_force.valueChanged.connect(self._on_force_changed)
        self.lbl_force_val = QLabel("0.045×")
        self.lbl_force_val.setObjectName("telemetryReadout")
        self.lbl_force_val.setFixedWidth(54)
        frc_row.addWidget(self.sld_force, 1)
        frc_row.addWidget(self.lbl_force_val)
        form2.addRow(self.lbl_force, frc_row)

        self.lbl_trail = QLabel()
        self.cmb_trail = QComboBox()
        self.cmb_trail.addItem("", 120)
        self.cmb_trail.addItem("", 320)
        self.cmb_trail.addItem("", 720)
        self.cmb_trail.currentIndexChanged.connect(self._on_trail_changed)
        form2.addRow(self.lbl_trail, self.cmb_trail)

        c2_lay.addLayout(form2)
        root.addWidget(card2)

        # Card 3: Scientific Readout & Timeline Buffer
        card3 = QFrame()
        card3.setObjectName("settingsCard")
        c3_lay = QVBoxLayout(card3)
        c3_lay.setContentsMargins(14, 10, 14, 12)
        c3_lay.setSpacing(8)
        self.lbl_sec3 = QLabel()
        self.lbl_sec3.setObjectName("sectionTitle")
        c3_lay.addWidget(self.lbl_sec3)

        form3 = QFormLayout()
        form3.setSpacing(8)
        form3.setLabelAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)

        self.lbl_prec = QLabel()
        self.cmb_prec = QComboBox()
        self.cmb_prec.addItem("", 2)
        self.cmb_prec.addItem("", 3)
        self.cmb_prec.addItem("", 4)
        self.cmb_prec.currentIndexChanged.connect(self._on_prec_changed)
        form3.addRow(self.lbl_prec, self.cmb_prec)

        self.lbl_hist = QLabel()
        self.cmb_hist = QComboBox()
        self.cmb_hist.addItem("", 600)
        self.cmb_hist.addItem("", 1800)
        self.cmb_hist.addItem("", 3600)
        self.cmb_hist.currentIndexChanged.connect(self._on_hist_changed)
        form3.addRow(self.lbl_hist, self.cmb_hist)

        c3_lay.addLayout(form3)
        root.addWidget(card3)

        # Footer Buttons
        foot = QHBoxLayout()
        foot.setSpacing(10)
        self.btn_reset = QPushButton()
        self.btn_reset.clicked.connect(self._on_reset)
        foot.addWidget(self.btn_reset)
        foot.addStretch(1)
        self.btn_done = QPushButton()
        self.btn_done.setObjectName("primaryBtn")
        self.btn_done.setMinimumWidth(90)
        self.btn_done.clicked.connect(self.accept)
        foot.addWidget(self.btn_done)
        root.addLayout(foot)

        self.sync_from_settings()
        self.retranslate()

    def showEvent(self, event) -> None:
        super().showEvent(event)
        apply_win32_dark_titlebar(int(self.winId()), self.i18n.active_theme != "blueprint")

    def sync_from_settings(self) -> None:
        self._suppress = True
        s = self.i18n.settings
        self.cmb_theme.setCurrentIndex(self.cmb_theme.findData(self.i18n.active_theme))
        for label in (self.lbl_vel, self.lbl_force):
            self.vector_form.setRowVisible(label, self.i18n.active_realm == "classical")
        idx = self.cmb_lang.findData(s.get("lang", "zh-CN"))
        if idx >= 0:
            self.cmb_lang.setCurrentIndex(idx)
        idx = self.cmb_scale.findData(s.get("uiScale", "standard"))
        if idx >= 0:
            self.cmb_scale.setCurrentIndex(idx)
        vel = float(s.get("velScale", 0.22))
        self.sld_vel.setValue(max(10, min(45, round(vel * 100))))
        self.lbl_vel_val.setText(f"{vel:.2f}×")
        frc = float(s.get("forceScale", 0.045))
        self.sld_force.setValue(max(15, min(100, round(frc * 1000))))
        self.lbl_force_val.setText(f"{frc:.3f}×")
        idx = self.cmb_trail.findData(int(s.get("maxTrailLength", 320)))
        if idx >= 0:
            self.cmb_trail.setCurrentIndex(idx)
        idx = self.cmb_prec.findData(int(s.get("precision", 3)))
        if idx >= 0:
            self.cmb_prec.setCurrentIndex(idx)
        idx = self.cmb_hist.findData(int(s.get("maxHistoryFrames", 1800)))
        if idx >= 0:
            self.cmb_hist.setCurrentIndex(idx)
        self._suppress = False

    def retranslate(self) -> None:
        L = self.i18n.L
        self.setWindowTitle(L("软件设置与偏好 — Physics Origin", "Preferences & Settings — Physics Origin"))
        self.lbl_title.setText(L("软件设置与偏好", "Preferences & Settings"))
        self.lbl_sub.setText(
            L(
                "更改立即生效。经典物理和相对论分别记住各自的主题。",
                "Changes apply immediately. Each lab remembers its own theme.",
            )
        )
        self.lbl_sec1.setText(L("语言与外观", "LANGUAGE & APPEARANCE"))
        self.lbl_lang.setText(L("界面显示语言", "Display Language"))
        self.lbl_theme.setText(L("当前模式主题", "Lab theme"))
        self.cmb_theme.setItemText(0, L("暗夜", "Obsidian"))
        self.cmb_theme.setItemText(1, L("深空", "Cosmos"))
        self.cmb_theme.setItemText(2, L("蓝图", "Blueprint"))
        self.lbl_scale.setText(L("界面字体密度", "UI Font Scale"))
        self.cmb_scale.setItemText(0, L("紧凑模式 (90%)", "Compact (90%)"))
        self.cmb_scale.setItemText(1, L("标准默认 (100%)", "Standard (100%)"))
        self.cmb_scale.setItemText(2, L("舒适放大 (115%)", "Comfortable (115%)"))

        self.lbl_sec2.setText(L("运动轨迹", "MOTION TRAILS") if self.i18n.active_realm == "relativity"
                              else L("矢量箭头与轨迹几何", "VECTORS & MOTION TRAILS"))
        self.lbl_vel.setText(L("速度矢量长度比例", "Velocity Arrow Scale"))
        self.lbl_force.setText(L("受力矢量长度比例", "Force Arrow Scale"))
        self.lbl_trail.setText(L("运动轨迹采样点数", "Motion Trail Length"))
        self.cmb_trail.setItemText(0, L("精简 (120 点)", "Short (120 pts)"))
        self.cmb_trail.setItemText(1, L("标准 (320 点)", "Standard (320 pts)"))
        self.cmb_trail.setItemText(2, L("长轨迹 (720 点)", "Long (720 pts)"))

        self.lbl_sec3.setText(L("科学读数与时间轴缓冲", "SCIENTIFIC TELEMETRY & HISTORY"))
        self.lbl_prec.setText(L("遥测小数位精度", "Telemetry Precision"))
        self.cmb_prec.setItemText(0, L("2 位小数 (0.00)", "2 decimals (0.00)"))
        self.cmb_prec.setItemText(1, L("3 位小数 (0.000)", "3 decimals (0.000)"))
        self.cmb_prec.setItemText(2, L("4 位小数 (0.0000)", "4 decimals (0.0000)"))
        self.lbl_hist.setText(L("时间轴回放缓存帧数", "Timeline Scrub Buffer"))
        self.cmb_hist.setItemText(0, L("600 帧 (~10s)", "600 frames (~10s)"))
        self.cmb_hist.setItemText(1, L("1800 帧 (~30s)", "1800 frames (~30s)"))
        self.cmb_hist.setItemText(2, L("3600 帧 (~60s)", "3600 frames (~60s)"))

        self.btn_reset.setText(L("恢复默认设置", "Reset to Defaults"))
        self.btn_done.setText(L("完成", "Done"))
        self.adjustSize()

    def _emit_change(self) -> None:
        self.i18n.save()
        self.on_changed()
        self.retranslate()
        apply_win32_dark_titlebar(int(self.winId()), self.i18n.active_theme != "blueprint")

    def _on_lang_changed(self) -> None:
        if self._suppress:
            return
        self.i18n.settings["lang"] = self.cmb_lang.currentData()
        self._emit_change()

    def _on_theme_changed(self, index: int) -> None:
        if not self._suppress and index >= 0:
            self.i18n.set_active_theme(self.cmb_theme.itemData(index))
            self._emit_change()

    def _on_scale_changed(self) -> None:
        if self._suppress:
            return
        self.i18n.settings["uiScale"] = self.cmb_scale.currentData()
        self._emit_change()

    def _on_vel_changed(self, val: int) -> None:
        if self._suppress:
            return
        v = val / 100.0
        self.i18n.settings["velScale"] = v
        self.lbl_vel_val.setText(f"{v:.2f}×")
        self._emit_change()

    def _on_force_changed(self, val: int) -> None:
        if self._suppress:
            return
        v = val / 1000.0
        self.i18n.settings["forceScale"] = v
        self.lbl_force_val.setText(f"{v:.3f}×")
        self._emit_change()

    def _on_trail_changed(self) -> None:
        if self._suppress:
            return
        self.i18n.settings["maxTrailLength"] = int(self.cmb_trail.currentData())
        self._emit_change()

    def _on_prec_changed(self) -> None:
        if self._suppress:
            return
        self.i18n.settings["precision"] = int(self.cmb_prec.currentData())
        self._emit_change()

    def _on_hist_changed(self) -> None:
        if self._suppress:
            return
        self.i18n.settings["maxHistoryFrames"] = int(self.cmb_hist.currentData())
        self._emit_change()

    def _on_reset(self) -> None:
        self.i18n.reset_defaults()
        self.sync_from_settings()
        self._emit_change()
