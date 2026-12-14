"""Build standalone native Windows executable: dist/Physics Origin.exe.

Uses PyInstaller --onefile --windowed and explicitly excludes unused Qt addons/WebEngine
modules so the native Qt 6 executable stays fast, clean, and free of any web runtime.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent

EXCLUDED_MODULES: list[str] = [
    # Strictly exclude any browser/web/QML/3D/multimedia/database Qt modules
    "PySide6.QtWebEngineCore",
    "PySide6.QtWebEngineWidgets",
    "PySide6.QtWebEngineQuick",
    "PySide6.QtWebChannel",
    "PySide6.QtWebSockets",
    "PySide6.QtPdf",
    "PySide6.QtPdfWidgets",
    "PySide6.QtQml",
    "PySide6.QtQuick",
    "PySide6.QtQuickWidgets",
    "PySide6.QtQuickControls2",
    "PySide6.QtQuick3D",
    "PySide6.QtMultimedia",
    "PySide6.QtMultimediaWidgets",
    "PySide6.QtSpatialAudio",
    "PySide6.QtSql",
    "PySide6.QtNetwork",
    "PySide6.QtNetworkAuth",
    "PySide6.QtCharts",
    "PySide6.QtGraphs",
    "PySide6.QtGraphsWidgets",
    "PySide6.QtDataVisualization",
    "PySide6.Qt3DCore",
    "PySide6.Qt3DRender",
    "PySide6.Qt3DInput",
    "PySide6.Qt3DLogic",
    "PySide6.Qt3DExtras",
    "PySide6.Qt3DAnimation",
    "PySide6.QtOpenGL",
    "PySide6.QtOpenGLWidgets",
    "PySide6.QtSvg",
    "PySide6.QtSvgWidgets",
    "PySide6.QtDesigner",
    "PySide6.QtUiTools",
    "PySide6.QtHelp",
    "PySide6.QtTest",
    "PySide6.QtBluetooth",
    "PySide6.QtNfc",
    "PySide6.QtPositioning",
    "PySide6.QtLocation",
    "PySide6.QtSensors",
    "PySide6.QtSerialPort",
    "PySide6.QtSerialBus",
    "PySide6.QtXml",
    "PySide6.QtPrintSupport",
    "PySide6.QtStateMachine",
    "PySide6.QtTextToSpeech",
    "PySide6.QtRemoteObjects",
    "PySide6.QtScxml",
    "PySide6.QtConcurrent",
    "PySide6.QtDBus",
    "PySide6.QtHttpServer",
    # Unused stdlib/scientific packages
    "tkinter",
    "unittest",
    "pydoc",
    "doctest",
    "pytest",
    "matplotlib",
    "scipy",
    "PIL",
]


def main() -> int:
    dist_dir = ROOT / "dist"
    build_dir = ROOT / "build"
    spec_file = ROOT / "Physics Origin.spec"

    for p in (build_dir,):
        if p.exists():
            shutil.rmtree(p, ignore_errors=True)
    if spec_file.exists():
        spec_file.unlink()

    icon_ico = ROOT / "assets" / "icon.ico"
    sep = ";" if sys.platform == "win32" else ":"

    cmd: list[str] = [
        sys.executable,
        "-m",
        "PyInstaller",
        "--noconfirm",
        "--clean",
        "--onefile",
        "--windowed",
        "--name",
        "Physics Origin",
        "--add-data",
        f"{ROOT / 'assets'}{sep}assets",
    ]
    if icon_ico.exists():
        cmd += ["--icon", str(icon_ico)]

    for mod in EXCLUDED_MODULES:
        cmd += ["--exclude-module", mod]

    cmd.append(str(ROOT / "physics_origin" / "main.py"))

    print("Running PyInstaller build...")
    res = subprocess.run(cmd, cwd=str(ROOT))
    if res.returncode != 0:
        return res.returncode

    exe_path = dist_dir / ("Physics Origin.exe" if sys.platform == "win32" else "Physics Origin")
    if exe_path.exists():
        size_mb = exe_path.stat().st_size / (1024 * 1024)
        print(f"SUCCESS: Built {exe_path} ({size_mb:.1f} MB)")
        # Remove temporary .spec file to keep repo root clean
        if spec_file.exists():
            spec_file.unlink()
        return 0

    print("ERROR: Expected output executable not found:", exe_path)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
