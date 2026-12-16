"""Native Qt 6 Theme System (Obsidian Dark & Blueprint Light), UI Scaling, Win32 Titlebar & Vector Icons."""

from __future__ import annotations

import ctypes
import math
import sys
from pathlib import Path
from typing import Any

from PySide6.QtCore import QPointF, QRectF, Qt
from PySide6.QtGui import QColor, QIcon, QPainter, QPainterPath, QPen, QPixmap

CANVAS_PALETTES: dict[str, dict[str, str]] = {
    "obsidian": {
        "bg_center": "#131b2c",
        "bg_edge": "#0a0f1a",
        "grid_minor": "#192438",
        "grid_major": "#23324d",
        "axis_x": "#3e5880",
        "axis_y": "#3e5880",
        "axis_label": "#6c84a8",
        "fluid_top": "#38bdf8",
        "fluid_fill_top": "#2838bdf8",
        "fluid_fill_bot": "#550284c7",
        "text_main": "#e6edf8",
        "text_muted": "#94a7c4",
        "static_fill": "#1f2b3f",
        "static_hatch": "#2e3f5b",
        "static_stroke": "#526888",
        "body_stroke": "#d8e6fb",
        "selection": "#38d9f5",
        "vel_color": "#34d399",
        "force_color": "#fb7185",
        "normal_color": "#38bdf8",
        "friction_color": "#f5ae52",
        "spring_color": "#38d9f5",
        "rod_color": "#94a3b8",
        "rope_color": "#e2c792",
        "pulley_color": "#f5ae52",
        "prismatic_color": "#a78bfa",
        "hud_bg": "#d90f1726",
        "hud_border": "#334766",
        "scope_bg": "#e80d1422",
        "scope_grid": "#1e2d45",
        "scope_border": "#2e4160",
    },
    "blueprint": {
        "bg_center": "#f5f8fd",
        "bg_edge": "#e6eef9",
        "grid_minor": "#dce6f5",
        "grid_major": "#c2d4ec",
        "axis_x": "#6d89b0",
        "axis_y": "#6d89b0",
        "axis_label": "#4e678c",
        "fluid_top": "#0284c7",
        "fluid_fill_top": "#240284c7",
        "fluid_fill_bot": "#420369a1",
        "text_main": "#142238",
        "text_muted": "#4b6180",
        "static_fill": "#d5e0ef",
        "static_hatch": "#b9c9df",
        "static_stroke": "#657d9e",
        "body_stroke": "#1e324f",
        "selection": "#0284c7",
        "vel_color": "#059669",
        "force_color": "#e11d48",
        "normal_color": "#0284c7",
        "friction_color": "#d97706",
        "spring_color": "#0284c7",
        "rod_color": "#475569",
        "rope_color": "#9a6b2f",
        "pulley_color": "#d97706",
        "prismatic_color": "#7c3aed",
        "hud_bg": "#ebf4f8fd",
        "hud_border": "#b8cae2",
        "scope_bg": "#f2ffffff",
        "scope_grid": "#d7e2f0",
        "scope_border": "#b6c7df",
    },
    "cosmos": {
        "bg_center": "#120f26",
        "bg_edge": "#050611",
        "grid_minor": "#191533",
        "grid_major": "#28204d",
        "axis_x": "#6c4aa3",
        "axis_y": "#6c4aa3",
        "axis_label": "#a596c7",
        "fluid_top": "#a855f7",
        "fluid_fill_top": "#28a855f7",
        "fluid_fill_bot": "#554c1d95",
        "text_main": "#f5efe3",
        "text_muted": "#a99fc2",
        "static_fill": "#191530",
        "static_hatch": "#2a234d",
        "static_stroke": "#695599",
        "body_stroke": "#fde8c8",
        "selection": "#f5a623",
        "vel_color": "#fde047",
        "force_color": "#fb7185",
        "normal_color": "#c084fc",
        "friction_color": "#f5a623",
        "spring_color": "#f5a623",
        "rod_color": "#a99fc2",
        "rope_color": "#f5c97a",
        "pulley_color": "#f5a623",
        "prismatic_color": "#c084fc",
        "hud_bg": "#e00a0819",
        "hud_border": "#42336b",
        "scope_bg": "#eb090716",
        "scope_grid": "#20193d",
        "scope_border": "#4a3875",
    },
}


def scale_factor_for(ui_scale: str) -> float:
    if ui_scale == "compact":
        return 0.90
    if ui_scale == "comfortable":
        return 1.15
    return 1.0


def inspector_width_for_scale(ui_scale: str) -> int:
    if ui_scale == "compact":
        return 294
    if ui_scale == "comfortable":
        return 358
    return 320


def resource_path(rel_path: str) -> Path:
    """Resolve bundled resource path both in source tree and PyInstaller --onefile."""
    base = getattr(sys, "_MEIPASS", None)
    if base:
        p = Path(base) / rel_path
        if p.exists():
            return p
    return Path(__file__).resolve().parent.parent.parent / rel_path


def apply_win32_dark_titlebar(hwnd: int, dark: bool) -> None:
    """Set Windows 10/11 native titlebar dark/light mode via DwmSetWindowAttribute."""
    if sys.platform != "win32" or not hwnd:
        return
    try:
        dwmapi = ctypes.windll.dwmapi
        val = ctypes.c_int(1 if dark else 0)
        # 20 = DWMWA_USE_IMMERSIVE_DARK_MODE (Win10 2004+ & Win11)
        res = dwmapi.DwmSetWindowAttribute(
            ctypes.c_void_p(int(hwnd)),
            ctypes.c_uint(20),
            ctypes.byref(val),
            ctypes.sizeof(val),
        )
        if res != 0:
            # Fallback 19 for older Win10 1903/1909
            dwmapi.DwmSetWindowAttribute(
                ctypes.c_void_p(int(hwnd)),
                ctypes.c_uint(19),
                ctypes.byref(val),
                ctypes.sizeof(val),
            )
    except Exception:
        pass


def build_stylesheet(theme: str = "obsidian", ui_scale: str = "standard") -> str:
    k = scale_factor_for(ui_scale)

    def px(v: float) -> int:
        return max(8, round(v * k))

    f_base = px(12.5)
    f_sm = px(11.2)
    f_xs = px(10.2)
    f_lg = px(14.5)
    f_title = px(13.5)
    pad_v = max(3, round(4 * k))
    pad_h = max(6, round(8 * k))

    if theme == "blueprint":
        c: dict[str, Any] = {
            "bg0": "#e7eef8",
            "bg1": "#f3f7fc",
            "bg2": "#ffffff",
            "bg3": "#dde7f5",
            "hover": "#d3e0f2",
            "border": "#bfd0e6",
            "border_hi": "#8faed4",
            "text": "#15233a",
            "muted": "#4b6282",
            "accent": "#0284c7",
            "accent_soft": "#d7eefb",
            "accent_text": "#0369a1",
            "accent_btn_fg": "#ffffff",
            "success": "#059669",
            "success_bg": "#d1fae5",
            "warn": "#d97706",
            "warn_bg": "#fef3c7",
            "danger": "#dc2626",
            "danger_bg": "#fee2e2",
            "scroll_handle": "#b0c4de",
        }
    elif theme == "cosmos":
        c = {
            "bg0": "#060612",
            "bg1": "#0c0a1d",
            "bg2": "#151230",
            "bg3": "#1e1942",
            "hover": "#282254",
            "border": "#31285c",
            "border_hi": "#54428c",
            "text": "#f5efe3",
            "muted": "#a69bc4",
            "accent": "#f5a623",
            "accent_soft": "#3a2612",
            "accent_text": "#ffd178",
            "accent_btn_fg": "#140b02",
            "success": "#34d399",
            "success_bg": "#0f332a",
            "warn": "#c084fc",
            "warn_bg": "#281542",
            "danger": "#fb7185",
            "danger_bg": "#3b1721",
            "scroll_handle": "#483a78",
        }
    else:
        c = {
            "bg0": "#0b111d",
            "bg1": "#101828",
            "bg2": "#162136",
            "bg3": "#1d2b44",
            "hover": "#243554",
            "border": "#263652",
            "border_hi": "#3b537a",
            "text": "#e6edf8",
            "muted": "#8fa4c4",
            "accent": "#38d9f5",
            "accent_soft": "#16354d",
            "accent_text": "#7ae8fb",
            "accent_btn_fg": "#07131e",
            "success": "#34d399",
            "success_bg": "#0f332a",
            "warn": "#f5ae52",
            "warn_bg": "#382814",
            "danger": "#fb7185",
            "danger_bg": "#3b1721",
            "scroll_handle": "#314668",
        }

    return f"""
    QMainWindow, QDialog {{
        background-color: {c['bg0']};
        color: {c['text']};
        font-family: "Segoe UI", "Microsoft YaHei UI", sans-serif;
        font-size: {f_base}px;
    }}
    QWidget {{
        color: {c['text']};
        font-family: "Segoe UI", "Microsoft YaHei UI", sans-serif;
        font-size: {f_base}px;
    }}
    QFrame#topbar {{
        background-color: {c['bg1']};
        border-bottom: 1px solid {c['border']};
    }}
    QFrame#toolShelf {{
        background-color: {c['bg1']};
        border-right: 1px solid {c['border']};
    }}
    QFrame#timelineBar {{
        background-color: {c['bg1']};
        border-top: 1px solid {c['border']};
    }}
    QFrame#inspectorPane {{
        background-color: {c['bg1']};
        border-left: 1px solid {c['border']};
    }}
    QLabel#brandTitle {{
        font-size: {f_title}px;
        font-weight: 700;
        color: {c['text']};
        letter-spacing: 0.4px;
    }}
    QLabel#brandSub {{
        font-size: {f_xs}px;
        color: {c['muted']};
    }}
    QLabel#sectionTitle {{
        font-size: {f_sm}px;
        font-weight: 700;
        color: {c['accent_text']};
        padding-top: 4px;
        padding-bottom: 2px;
    }}
    QLabel#mutedLabel {{
        color: {c['muted']};
        font-size: {f_sm}px;
    }}
    QLabel#modeBadgePaused {{
        background-color: {c['warn_bg']};
        color: {c['warn']};
        border: 1px solid {c['warn']};
        border-radius: 10px;
        padding: 2px 9px;
        font-size: {f_xs}px;
        font-weight: 700;
    }}
    QLabel#modeBadgeRun {{
        background-color: {c['success_bg']};
        color: {c['success']};
        border: 1px solid {c['success']};
        border-radius: 10px;
        padding: 2px 9px;
        font-size: {f_xs}px;
        font-weight: 700;
    }}
    QPushButton, QToolButton {{
        background-color: {c['bg2']};
        color: {c['text']};
        border: 1px solid {c['border']};
        border-radius: 5px;
        padding: {pad_v}px {pad_h}px;
        font-size: {f_sm}px;
    }}
    QPushButton:hover, QToolButton:hover {{
        background-color: {c['hover']};
        border-color: {c['border_hi']};
    }}
    QPushButton:pressed, QToolButton:pressed {{
        background-color: {c['bg3']};
    }}
    QPushButton:checked, QToolButton:checked {{
        background-color: {c['accent_soft']};
        border-color: {c['accent']};
        color: {c['accent_text']};
        font-weight: 600;
    }}
    QPushButton#primaryBtn {{
        background-color: {c['accent']};
        color: {c['accent_btn_fg']};
        border: 1px solid {c['accent']};
        font-weight: 700;
    }}
    QPushButton#primaryBtn:hover {{
        background-color: {c['accent_text']};
    }}
    QFrame#realmSwitchBox {{
        background-color: {c['bg0']};
        border: 1px solid {c['border_hi']};
        border-radius: 6px;
    }}
    QPushButton#realmClassicalBtn {{
        background-color: transparent;
        border: none;
        border-radius: 5px;
        padding: 3px 9px;
        font-size: {f_xs}px;
        font-weight: 600;
        color: {c['muted']};
    }}
    QPushButton#realmClassicalBtn:checked {{
        background-color: #163b54;
        color: #7ae8fb;
        font-weight: 700;
    }}
    QPushButton#realmRelativityBtn {{
        background-color: transparent;
        border: none;
        border-radius: 5px;
        padding: 3px 9px;
        font-size: {f_xs}px;
        font-weight: 600;
        color: {c['muted']};
    }}
    QPushButton#realmRelativityBtn:checked {{
        background-color: #3f2710;
        color: #ffd178;
        font-weight: 700;
    }}
    QPushButton#dangerBtn {{
        background-color: {c['danger_bg']};
        color: {c['danger']};
        border: 1px solid {c['danger']};
        font-weight: 600;
    }}
    QPushButton#dangerBtn:hover {{
        background-color: {c['danger']};
        color: #ffffff;
    }}
    QToolButton#shelfToolBtn {{
        background-color: transparent;
        border: 1px solid transparent;
        border-radius: 6px;
        padding: 3px 2px;
        font-size: {f_xs}px;
        color: {c['muted']};
    }}
    QToolButton#shelfToolBtn:hover {{
        background-color: {c['bg2']};
        border-color: {c['border']};
        color: {c['text']};
    }}
    QToolButton#shelfToolBtn:checked {{
        background-color: {c['accent_soft']};
        border-color: {c['accent']};
        color: {c['accent_text']};
        font-weight: 700;
    }}
    QPushButton#overlayPill {{
        background-color: {c['bg2']};
        border: 1px solid {c['border']};
        border-radius: 4px;
        padding: {max(2, pad_v - 1)}px {max(5, pad_h - 1)}px;
        font-size: {f_xs}px;
        color: {c['muted']};
    }}
    QPushButton#overlayPill:checked {{
        background-color: {c['accent_soft']};
        border-color: {c['accent']};
        color: {c['accent_text']};
        font-weight: 600;
    }}
    QPushButton#themeChoice {{
        padding: 4px 6px;
        font-size: {f_xs}px;
        border-radius: 4px;
    }}
    QPushButton#themeChoice:checked {{
        color: {c['accent_btn_fg']};
        background-color: {c['accent']};
        border-color: {c['accent']};
    }}
    QComboBox, QLineEdit, QSpinBox, QDoubleSpinBox {{
        background-color: {c['bg2']};
        color: {c['text']};
        border: 1px solid {c['border']};
        border-radius: 4px;
        padding: {max(2, pad_v - 1)}px 6px;
        font-size: {f_sm}px;
        selection-background-color: {c['accent']};
        selection-color: #07131e;
    }}
    QComboBox:hover, QLineEdit:hover, QSpinBox:hover, QDoubleSpinBox:hover {{
        border-color: {c['border_hi']};
    }}
    QComboBox:focus, QLineEdit:focus, QSpinBox:focus, QDoubleSpinBox:focus {{
        border-color: {c['accent']};
    }}
    QComboBox::drop-down {{
        border: none;
        width: 22px;
        subcontrol-origin: padding;
        subcontrol-position: top right;
    }}
    QComboBox::down-arrow {{
        width: 0px;
        height: 0px;
        border-left: 4px solid transparent;
        border-right: 4px solid transparent;
        border-top: 5px solid {c['muted']};
        margin-right: 6px;
    }}
    QComboBox QAbstractItemView {{
        background-color: {c['bg1']};
        color: {c['text']};
        border: 1px solid {c['border_hi']};
        selection-background-color: {c['accent_soft']};
        selection-color: {c['accent_text']};
        padding: 3px;
        outline: 0;
    }}
    QCheckBox {{
        spacing: 6px;
        font-size: {f_sm}px;
    }}
    QCheckBox::indicator {{
        width: {px(14)}px;
        height: {px(14)}px;
        border-radius: 3px;
        border: 1px solid {c['border_hi']};
        background-color: {c['bg2']};
    }}
    QCheckBox::indicator:checked {{
        background-color: {c['accent']};
        border-color: {c['accent']};
    }}
    QTabWidget::pane {{
        border: none;
        background-color: {c['bg1']};
    }}
    QTabBar::tab {{
        background-color: {c['bg0']};
        color: {c['muted']};
        border-bottom: 2px solid transparent;
        padding: {px(7)}px {px(10)}px;
        font-size: {f_sm}px;
        font-weight: 600;
    }}
    QTabBar::tab:selected {{
        background-color: {c['bg1']};
        color: {c['accent_text']};
        border-bottom: 2px solid {c['accent']};
    }}
    QTabBar::tab:hover:!selected {{
        color: {c['text']};
    }}
    QScrollArea, QWidget#scrollContent {{
        border: none;
        background-color: {c['bg1']};
    }}
    QScrollBar:vertical {{
        background: transparent;
        width: 8px;
        margin: 0px;
    }}
    QScrollBar::handle:vertical {{
        background: {c['scroll_handle']};
        border-radius: 4px;
        min-height: 24px;
    }}
    QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical {{
        height: 0px;
    }}
    QListWidget {{
        background-color: {c['bg2']};
        border: 1px solid {c['border']};
        border-radius: 5px;
        padding: 2px;
        outline: 0;
    }}
    QListWidget::item {{
        padding: {px(4)}px {px(6)}px;
        border-radius: 3px;
        font-size: {f_sm}px;
    }}
    QListWidget::item:selected {{
        background-color: {c['accent_soft']};
        color: {c['accent_text']};
        font-weight: 600;
    }}
    QListWidget::item:hover:!selected {{
        background-color: {c['hover']};
    }}
    QSlider::groove:horizontal {{
        height: 5px;
        background: {c['bg3']};
        border-radius: 3px;
    }}
    QSlider::sub-page:horizontal {{
        background: {c['accent']};
        border-radius: 3px;
    }}
    QSlider::handle:horizontal {{
        background: {c['accent']};
        border: 2px solid {c['bg1']};
        width: 13px;
        height: 13px;
        margin: -5px 0;
        border-radius: 7px;
    }}
    QFrame#cardBox {{
        background-color: {c['bg2']};
        border: 1px solid {c['border']};
        border-radius: 6px;
    }}
    QFrame#settingsCard {{
        background-color: {c['bg1']};
        border: 1px solid {c['border']};
        border-radius: 8px;
    }}
    QLabel#dialogTitle {{
        font-size: {f_lg}px;
        font-weight: 700;
        color: {c['text']};
    }}
    QLabel#telemetryReadout {{
        font-family: "Consolas", "Cascadia Mono", monospace;
        font-size: {f_sm}px;
        color: {c['text']};
    }}
    QFrame#scopeFrame {{
        background-color: {c['bg1']};
        border: 1px solid {c['border_hi']};
        border-radius: 8px;
    }}
    QFrame#hudPill {{
        background-color: {c['bg1']};
        border: 1px solid {c['border']};
        border-radius: 6px;
    }}
    """


def make_tool_icon(tool_id: str, color_hex: str = "#9fb4d4", size: int = 22) -> QIcon:
    """Draw a crisp native vector icon for each CAD/Physics tool using QPainter."""
    pm = QPixmap(size, size)
    pm.fill(Qt.GlobalColor.transparent)
    p = QPainter(pm)
    p.setRenderHint(QPainter.RenderHint.Antialiasing, True)
    col = QColor(color_hex)
    pen = QPen(col, 1.7, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap, Qt.PenJoinStyle.RoundJoin)
    p.setPen(pen)

    s = float(size)
    m = s * 0.18
    cx, cy = s * 0.5, s * 0.5

    if tool_id == "select":
        path = QPainterPath()
        path.moveTo(s * 0.24, s * 0.16)
        path.lineTo(s * 0.24, s * 0.78)
        path.lineTo(s * 0.44, s * 0.62)
        path.lineTo(s * 0.58, s * 0.86)
        path.lineTo(s * 0.68, s * 0.80)
        path.lineTo(s * 0.54, s * 0.56)
        path.lineTo(s * 0.78, s * 0.54)
        path.closeSubpath()
        p.drawPath(path)
    elif tool_id == "particle":
        p.setBrush(col)
        p.drawEllipse(QPointF(cx, cy), s * 0.18, s * 0.18)
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.drawEllipse(QPointF(cx, cy), s * 0.34, s * 0.34)
    elif tool_id == "box":
        p.drawRoundedRect(QRectF(m, s * 0.26, s - 2 * m, s * 0.48), 2.0, 2.0)
    elif tool_id == "circle":
        p.drawEllipse(QPointF(cx, cy), s * 0.32, s * 0.32)
        p.drawLine(QPointF(cx, cy), QPointF(cx + s * 0.25, cy - s * 0.18))
    elif tool_id == "wedge":
        path = QPainterPath()
        path.moveTo(m, s - m)
        path.lineTo(s - m, s - m)
        path.lineTo(m, m + 1.5)
        path.closeSubpath()
        p.drawPath(path)
    elif tool_id == "arc":
        p.drawArc(QRectF(m, m + 1, s - 2 * m, s - 2 * m), 195 * 16, 150 * 16)
    elif tool_id == "conveyor":
        p.drawRoundedRect(QRectF(m, s * 0.34, s - 2 * m, s * 0.32), s * 0.16, s * 0.16)
        p.drawEllipse(QPointF(m + s * 0.16, cy), s * 0.08, s * 0.08)
        p.drawEllipse(QPointF(s - m - s * 0.16, cy), s * 0.08, s * 0.08)
    elif tool_id == "field":
        pen2 = QPen(col, 1.4, Qt.PenStyle.DashLine)
        p.setPen(pen2)
        p.drawRect(QRectF(m, m, s - 2 * m, s - 2 * m))
        p.setPen(pen)
        for gx in (0.36, 0.64):
            for gy in (0.36, 0.64):
                p.drawEllipse(QPointF(s * gx, s * gy), 1.5, 1.5)
    elif tool_id == "optics":
        p.drawLine(QPointF(m, cy), QPointF(s * 0.46, cy))
        p.drawLine(QPointF(s * 0.46, cy), QPointF(s - m, s * 0.26))
        p.drawLine(QPointF(s * 0.46, cy), QPointF(s - m, cy))
        p.drawLine(QPointF(s * 0.46, cy), QPointF(s - m, s * 0.74))
    elif tool_id in ("velocity", "rel_velocity"):
        p.drawLine(QPointF(m, s * 0.72), QPointF(s * 0.78, s * 0.24))
        p.drawLine(QPointF(s * 0.78, s * 0.24), QPointF(s * 0.56, s * 0.26))
        p.drawLine(QPointF(s * 0.78, s * 0.24), QPointF(s * 0.70, s * 0.46))
    elif tool_id in ("force", "rel_force"):
        p.drawLine(QPointF(m, cy), QPointF(s - m, cy))
        p.drawLine(QPointF(s - m, cy), QPointF(s * 0.62, s * 0.28))
        p.drawLine(QPointF(s - m, cy), QPointF(s * 0.62, s * 0.72))
        p.drawLine(QPointF(m, s * 0.34), QPointF(m, s * 0.66))
    elif tool_id == "pin":
        p.drawEllipse(QPointF(cx, cy), s * 0.24, s * 0.24)
        p.drawLine(QPointF(cx, m), QPointF(cx, cy - s * 0.24))
        p.drawLine(QPointF(cx, cy + s * 0.24), QPointF(cx, s - m))
        p.drawLine(QPointF(m, cy), QPointF(cx - s * 0.24, cy))
        p.drawLine(QPointF(cx + s * 0.24, cy), QPointF(s - m, cy))
    elif tool_id == "prismatic":
        p.drawLine(QPointF(m, cy), QPointF(s - m, cy))
        p.drawRect(QRectF(cx - s * 0.16, cy - s * 0.16, s * 0.32, s * 0.32))
    elif tool_id == "weld":
        p.drawLine(QPointF(m + 2, m + 2), QPointF(s - m - 2, s - m - 2))
        p.drawLine(QPointF(s - m - 2, m + 2), QPointF(m + 2, s - m - 2))
        p.drawRect(QRectF(m, m, s - 2 * m, s - 2 * m))
    elif tool_id == "spring":
        path = QPainterPath()
        path.moveTo(m, cy)
        pts = [
            (0.28, 0.26),
            (0.40, 0.74),
            (0.52, 0.26),
            (0.64, 0.74),
            (0.76, 0.26),
            (0.84, 0.50),
        ]
        for px_f, py_f in pts:
            path.lineTo(s * px_f, s * py_f)
        p.drawPath(path)
    elif tool_id == "rod":
        p.drawLine(QPointF(m + 2, s - m - 2), QPointF(s - m - 2, m + 2))
        p.drawEllipse(QPointF(m + 2, s - m - 2), 2.3, 2.3)
        p.drawEllipse(QPointF(s - m - 2, m + 2), 2.3, 2.3)
    elif tool_id == "pulley":
        p.drawEllipse(QPointF(cx, s * 0.32), s * 0.17, s * 0.17)
        p.drawLine(QPointF(cx - s * 0.17, s * 0.32), QPointF(cx - s * 0.17, s * 0.78))
        p.drawLine(QPointF(cx + s * 0.17, s * 0.32), QPointF(cx + s * 0.17, s * 0.68))
        p.drawRect(QRectF(cx - s * 0.27, s * 0.74, s * 0.20, s * 0.14))
        p.drawRect(QRectF(cx + s * 0.07, s * 0.64, s * 0.20, s * 0.14))
    elif tool_id == "rel_bh":
        p.setBrush(col)
        p.drawEllipse(QPointF(cx, cy), s * 0.18, s * 0.18)
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.drawEllipse(QPointF(cx, cy), s * 0.36, s * 0.16)
    elif tool_id == "rel_kerr_bh":
        p.setBrush(col)
        p.drawEllipse(QPointF(cx, cy), s * 0.14, s * 0.14)
        p.setBrush(Qt.BrushStyle.NoBrush)
        pen_d = QPen(col, 1.3, Qt.PenStyle.DashLine)
        p.setPen(pen_d)
        p.drawEllipse(QPointF(cx, cy), s * 0.30, s * 0.30)
        p.setPen(pen)
        p.drawArc(QRectF(m * 0.6, m * 0.6, s - 1.2 * m, s - 1.2 * m), 25 * 16, 130 * 16)
        p.drawArc(QRectF(m * 0.6, m * 0.6, s - 1.2 * m, s - 1.2 * m), 205 * 16, 130 * 16)
    elif tool_id == "rel_photon":
        p.drawLine(QPointF(m, cy), QPointF(s * 0.45, cy))
        path = QPainterPath()
        path.moveTo(s * 0.45, cy)
        path.quadTo(s * 0.65, s * 0.24, s - m, s * 0.32)
        p.drawPath(path)
    elif tool_id == "rel_star":
        p.drawEllipse(QPointF(cx, cy), s * 0.16, s * 0.16)
        p.drawArc(QRectF(m, m, s - 2 * m, s - 2 * m), 20 * 16, 260 * 16)
    elif tool_id == "rel_cluster":
        for dx, dy in ((0.0, 0.0), (-0.22, -0.14), (0.22, -0.12), (-0.18, 0.20), (0.18, 0.18), (0.0, -0.26)):
            p.setBrush(col)
            p.drawEllipse(QPointF(cx + dx * s, cy + dy * s), s * 0.065, s * 0.065)
    elif tool_id == "rel_ship":
        path = QPainterPath()
        path.moveTo(s - m, cy)
        path.lineTo(m + 1.0, s * 0.26)
        path.lineTo(s * 0.34, cy)
        path.lineTo(m + 1.0, s * 0.74)
        path.closeSubpath()
        p.drawPath(path)
    elif tool_id == "rel_particle":
        p.drawLine(QPointF(m, cy), QPointF(cx - 2.0, cy))
        p.drawLine(QPointF(s - m, cy), QPointF(cx + 2.0, cy))
        p.drawLine(QPointF(cx, cy), QPointF(s * 0.74, s * 0.24))
        p.drawLine(QPointF(cx, cy), QPointF(s * 0.74, s * 0.76))
        p.setBrush(col)
        p.drawEllipse(QPointF(cx, cy), s * 0.11, s * 0.11)
    elif tool_id == "rel_electron":
        p.drawEllipse(QPointF(cx, cy), s * 0.30, s * 0.30)
        p.drawLine(QPointF(cx - s * 0.14, cy), QPointF(cx + s * 0.14, cy))
    elif tool_id == "rel_muon":
        p.drawLine(QPointF(cx, m), QPointF(cx, s * 0.58))
        p.drawLine(QPointF(cx - s * 0.18, s * 0.56), QPointF(cx + s * 0.18, s * 0.84))
        p.drawLine(QPointF(cx + s * 0.18, s * 0.56), QPointF(cx - s * 0.18, s * 0.84))
    elif tool_id == "rel_spring":
        path = QPainterPath()
        path.moveTo(m, cy)
        for px_f, py_f in ((0.28, 0.26), (0.40, 0.74), (0.52, 0.26), (0.64, 0.74), (0.76, 0.26), (0.84, 0.50)):
            path.lineTo(s * px_f, s * py_f)
        p.drawPath(path)
    elif tool_id == "rel_galaxy":
        p.setBrush(col)
        p.drawEllipse(QPointF(cx, cy), s * 0.10, s * 0.10)
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.drawArc(QRectF(m, m, s - 2 * m, s - 2 * m), 10 * 16, 140 * 16)
        p.drawArc(QRectF(m, m, s - 2 * m, s - 2 * m), 190 * 16, 140 * 16)
        p.drawArc(QRectF(m + 2.5, m + 2.5, s - 2 * m - 5.0, s - 2 * m - 5.0), 60 * 16, 120 * 16)
    elif tool_id == "rel_clock":
        p.drawEllipse(QPointF(cx, cy), s * 0.33, s * 0.33)
        p.drawLine(QPointF(cx, cy), QPointF(cx, cy - s * 0.20))
        p.drawLine(QPointF(cx, cy), QPointF(cx + s * 0.16, cy + s * 0.06))
    else:
        # Generic gear / settings icon
        p.drawEllipse(QPointF(cx, cy), s * 0.16, s * 0.16)
        for k in range(8):
            ang = k * math.pi / 4.0
            p.drawLine(
                QPointF(cx + math.cos(ang) * s * 0.24, cy + math.sin(ang) * s * 0.24),
                QPointF(cx + math.cos(ang) * s * 0.36, cy + math.sin(ang) * s * 0.36),
            )

    p.end()
    return QIcon(pm)
