"""Native Entry Point for Physics Origin (Pure Python + PySide6 / Qt 6 + NumPy)."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from PySide6.QtCore import QTimer
from PySide6.QtWidgets import QApplication

from physics_origin.ui.i18n import SettingsAndI18n
from physics_origin.ui.main_window import PhysicsOriginWindow
from physics_origin.ui.settings_dialog import SettingsDialog


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="Physics Origin", add_help=True)
    parser.add_argument("scene_file", nargs="?", default=None, help="Optional .phso/.json scene file to open")
    parser.add_argument("--smoke-test", action="store_true", help="Run automated visual smoke verification and exit")
    parser.add_argument("--check-controls", action="store_true", help="Exercise the packaged relativity controls before smoke capture")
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

    check_controls = args.smoke_test and args.check_controls
    # The input-path check saves themes and resets preferences. Isolate it from user settings.
    check_dir = TemporaryDirectory() if check_controls else None
    i18n = SettingsAndI18n(settings_path=Path(check_dir.name) / "settings.json" if check_dir else args.settings_file)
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
            if win.is_relativity:
                if args.steps > 0 and not win.rel_world.scene_issue():
                    win._advance_relativity(args.steps)
                win.rel_viewport.fit_scene()
                win.rel_viewport.refresh_warning()
                win._refresh_rel_selection()
                win.rel_viewport.update()
            else:
                for _ in range(max(0, args.steps)):
                    win.world.step(1.0 / 60.0)
                    win.viewport.scope.push_sample(win.world, win.viewport.get_selected_body())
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

        def _check_controls() -> None:
            if not win.is_relativity:
                win.btn_realm_relativity.click()
            dlg = SettingsDialog(i18n=i18n, on_changed=win.apply_settings_and_theme, parent=win)
            dlg.btn_reset.click()
            dlg.close()
            start_t, classical_t = win.rel_world.time, win.world.time
            win.btn_play.click()
            win.theme_buttons["blueprint"].click()

            def check_progress() -> None:
                if not (win.is_running and win.is_relativity and i18n.active_realm == "relativity"
                        and i18n.active_theme == "blueprint" and win.rel_world.time > start_t
                        and win.world.time == classical_t and win.scrubber.maximum() > 0):
                    app.exit(2)
                    return
                win.btn_play.click()
                win.btn_rewind.click()
                if win.is_running or win.rel_world.time != 0:
                    app.exit(3)
                    return
                # Exercise the packaged inspector without requiring QtTest in the executable.
                probe = next((b for b in win.rel_world.bodies if b.can_apply_force()), None)
                if probe is None:
                    app.exit(4)
                    return
                win.rel_viewport.set_selection(probe.id)
                fields = win.rel_inspector._live_inputs
                fields["force_x"].setValue(0.02)
                fields["vy"].setValue(0.1)
                if probe.force_x != 0.02 or abs(probe.vy / win.rel_world.c - 0.1) > 1e-6:
                    app.exit(5)
                    return
                win.btn_undo.click()
                win.btn_undo.click()
                _finish_smoke()

            QTimer.singleShot(650, check_progress)

        QTimer.singleShot(280, _check_controls if check_controls else _finish_smoke)

    return app.exec()


if __name__ == "__main__":
    raise SystemExit(main())
