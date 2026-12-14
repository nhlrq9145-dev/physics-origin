"""Native Entry Point for Physics Origin (Pure Python + PySide6 / Qt 6 + NumPy)."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication

from physics_origin.ui.i18n import SettingsAndI18n
from physics_origin.ui.main_window import PhysicsOriginWindow
from physics_origin.ui.settings_dialog import SettingsDialog


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="Physics Origin", add_help=True)
    parser.add_argument("scene_file", nargs="?", default=None, help="Optional .phso/.json scene file to open")
    parser.add_argument("--smoke-test", action="store_true", help="Run automated visual smoke verification and exit")
    parser.add_argument("--realm", choices=["classical", "relativity"], default=None, help="Initial physics realm")
    parser.add_argument("--lang", choices=["zh-CN", "en-US"], default=None, help="Override UI language")
    parser.add_argument("--theme", choices=["obsidian", "blueprint", "cosmos"], default=None, help="Override active theme")
    parser.add_argument("--scale", choices=["compact", "standard", "comfortable"], default=None, help="Override UI scale")
    parser.add_argument("--template", default=None, help="Initial preset template key")
    parser.add_argument("--steps", type=int, default=0, help="Advance N simulation frames before capture")
    parser.add_argument("--open-settings", action="store_true", help="Open settings dialog for screenshot verification")
    parser.add_argument("--capture", default=None, help="Output PNG screenshot path (used with --smoke-test)")
    parser.add_argument("--settings-file", default=None, help="Custom JSON path for settings persistence")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)

    app = QApplication(sys.argv)
    app.setApplicationName("Physics Origin")
    app.setOrganizationName("Physics Origin")

    i18n = SettingsAndI18n(settings_path=args.settings_file)
    if args.lang:
        i18n.settings["lang"] = args.lang
    if args.realm:
        i18n.settings["realm"] = args.realm
    if args.theme:
        i18n.set_active_theme(args.theme)
    if args.scale:
        i18n.settings["uiScale"] = args.scale

    win = PhysicsOriginWindow(
        i18n=i18n,
        initial_template=args.template,
        initial_realm=args.realm,
    )

    if args.scene_file and Path(args.scene_file).exists():
        win.open_scene_file(args.scene_file)

    win.show()

    if args.smoke_test:
        def _finish_smoke() -> None:
            for _ in range(max(0, args.steps)):
                if win.is_relativity:
                    win.rel_world.step(1.0 / 60.0)
                    win.rel_viewport.scope.push_sample(win.rel_world, win.rel_viewport.get_selected_body())
                else:
                    win.world.step(1.0 / 60.0)
                    win.viewport.scope.push_sample(win.world, win.viewport.get_selected_body())
            if win.is_relativity:
                win.rel_viewport.fit_scene()
                win.rel_viewport.update()
                win.rel_inspector.update_live_telemetry()
            else:
                win.viewport.fit_scene()
                win.viewport.update()
                win.inspector.update_live_telemetry()
            win._update_timeline_ui()
            app.processEvents()

            if args.open_settings:
                dlg = SettingsDialog(i18n=i18n, on_changed=win.apply_settings_and_theme, parent=win)
                dlg.show()
                app.processEvents()
                if args.capture:
                    Path(args.capture).parent.mkdir(parents=True, exist_ok=True)
                    dlg.grab().save(args.capture, "PNG")
                dlg.close()
            elif args.capture:
                Path(args.capture).parent.mkdir(parents=True, exist_ok=True)
                win.grab().save(args.capture, "PNG")

            print(
                f"SMOKE_OK realm={i18n.active_realm} theme={i18n.active_theme} "
                f"lang={i18n.lang} scale={i18n.settings['uiScale']}"
            )
            app.quit()

        QTimer.singleShot(280, _finish_smoke)

    return app.exec()


if __name__ == "__main__":
    raise SystemExit(main())
