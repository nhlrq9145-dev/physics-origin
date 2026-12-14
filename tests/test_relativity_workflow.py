"""Exercise the same Qt input, transport and file paths used by the desktop app."""

import math
import os
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from PySide6.QtCore import QPoint, Qt
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QPushButton

from physics_origin.relativity.presets import REL_TEMPLATES, build_relativistic_template
from physics_origin.relativity.world import RelativisticWorld
from physics_origin.ui.i18n import SettingsAndI18n
from physics_origin.ui.main_window import PhysicsOriginWindow


class HistoryTests(unittest.TestCase):
    def test_every_preset_restores_and_resumes(self):
        for key in REL_TEMPLATES:
            with self.subTest(key=key):
                w = RelativisticWorld()
                build_relativistic_template(key, w)
                initial = w.serialize_scene()
                if key != "rel_empty":
                    self.assertIsNone(w.scene_issue())
                for _ in range(36):
                    w.step(1 / 60)
                resumed = RelativisticWorld()
                resumed.load_scene_data(w.serialize_scene())
                w.step(1 / 60)
                resumed.step(1 / 60)
                self.assertEqual(w.serialize_scene(), resumed.serialize_scene())
                w.restore_authored_state()
                self.assertEqual(w.serialize_scene(), initial)
                self.assertEqual((len(w.history), w.history_index), (1, 0))

    def test_branch_before_split_does_not_keep_future_fragment(self):
        w = RelativisticWorld()
        build_relativistic_template("penrose_energy_extraction", w)
        count = len(w.bodies)
        frames = 240  # Includes the split at t ≈ 36.25 M/c.
        for _ in range(frames):
            w.step(1 / 60)
        self.assertEqual(len(w.bodies), count + 1)
        fragment = w.bodies[-1]
        w.scrub_to_history_index(0)
        self.assertIsNone(w.get_body_by_id(fragment.id))
        w.scrub_to_history_index(frames)
        self.assertIs(w.get_body_by_id(fragment.id), fragment)
        w.scrub_to_history_index(0)
        for _ in range(frames):
            w.step(1 / 60)
        self.assertEqual(len(w.bodies), count + 1)
        self.assertIsNone(w.get_body_by_id(fragment.id))
        self.assertEqual(len(w.history), frames + 1)

    def test_branch_restores_photon_scatter_angle_and_trail(self):
        w = RelativisticWorld()
        w.physics_mode = "auto"
        w.add_body(dict(role="electron", radius=0.3))
        ray = w.add_photon(dict(x=-1, y=0.1))
        w.capture_authored_state()
        for _ in range(80):
            w.step(1 / 60)
        self.assertTrue(ray.compton_done)
        last = w.serialize_scene()
        path = ray.trail.copy()
        w.scrub_to_history_index(10)
        self.assertFalse(ray.compton_done)
        self.assertEqual(ray.compton_scatter_deg, 0)
        self.assertTrue(all(x <= ray.x for x, y in ray.trail))
        for _ in range(70):
            w.step(1 / 60)
        self.assertEqual(last, w.serialize_scene())
        self.assertEqual(path, ray.trail)

    def test_bounded_history_and_merger(self):
        w = RelativisticWorld()
        build_relativistic_template("binary_inspiral_gw", w)
        for _ in range(500):
            w.step(1 / 60)
        self.assertTrue(w.gw_merged)
        w.scrub_to_history_index(10)
        self.assertFalse(w.gw_merged)
        self.assertTrue(all(b.alive for b in w.bodies))
        self.assertEqual(w.gw_eccentricity, w.history[10]["gw_ecc"])
        w.max_history_frames = 4
        w.step(1 / 60)
        self.assertEqual((len(w.history), w.history_index), (4, 3))
        self.assertEqual(w.time, w.history[-1]["time"])


class DesktopTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = QApplication.instance() or QApplication([])
        cls.temp = TemporaryDirectory()
        i18n = SettingsAndI18n(Path(cls.temp.name) / "settings.json")
        cls.win = PhysicsOriginWindow(i18n, "rel_empty", "relativity")
        cls.win.setAttribute(Qt.WidgetAttribute.WA_DontShowOnScreen)
        cls.win.show()
        cls.win.timer.stop()
        cls.app.processEvents()

    @classmethod
    def tearDownClass(cls):
        cls.win.close()
        cls.temp.cleanup()

    def setUp(self):
        self.win.load_relativity_template("rel_empty")
        self.vp = self.win.rel_viewport
        self.w = self.win.rel_world
        self.center = QPoint(self.vp.width() // 2, self.vp.height() // 2)
        self.app.processEvents()

    def drag(self, tool, start, delta=QPoint(), shift=False):
        self.win.select_rel_tool(tool)
        mods = Qt.KeyboardModifier.ShiftModifier if shift else Qt.KeyboardModifier.NoModifier
        QTest.mousePress(self.vp, Qt.MouseButton.LeftButton, mods, start)
        # Deliberately omit an intermediate move to exercise coalesced events.
        QTest.mouseRelease(self.vp, Qt.MouseButton.LeftButton, mods, start + delta)
        self.app.processEvents()

    def test_click_does_not_reauthor_or_push_undo(self):
        self.drag("rel_particle", self.center, QPoint(80, 0))
        b = self.w.bodies[0]
        self.assertAlmostEqual(b.vx, 0.5)
        self.assertAlmostEqual(b.gamma, 2 / math.sqrt(3))
        self.win._advance_relativity(15)
        pos = QPoint(*map(round, self.vp.world_to_screen(b.x, b.y)))
        old = self.w.serialize_scene()
        self.drag("select", pos, QPoint(1, 1))
        self.assertEqual(self.w.serialize_scene(), old)
        self.assertEqual(len(self.win._rel_undo_stack), 1)
        self.assertEqual(len(self.w.history), 16)
        self.win.rewind_to_start()
        self.assertAlmostEqual(self.w.bodies[0].x, 0)
        self.win.undo()
        self.assertFalse(self.w.bodies)

    def test_shift_orbit_and_move_source(self):
        self.drag("rel_kerr_bh", self.center)
        self.drag("rel_star", self.center + QPoint(224, 0), QPoint(0, 70), shift=True)
        b = self.w.bodies[-1]
        self.assertLess(b.vy, 0)
        self.win._advance_relativity(60)
        self.assertAlmostEqual(math.hypot(b.x, b.y), 7, places=7)
        self.win.rewind_to_start()
        shift = 64.0 / self.vp.zoom
        hole = QPoint(*map(round, self.vp.world_to_screen(0, 0)))
        self.drag("select", hole, QPoint(-64, 0))
        self.assertAlmostEqual(self.w.bodies[-1].kerr_r, 7 + shift)
        self.win.step_once()
        self.assertAlmostEqual(self.w.bodies[-1].x, 7, places=2)

    def test_two_fixed_holes_to_binary_and_undo(self):
        self.drag("rel_bh", self.center + QPoint(-112, 0))
        self.drag("rel_bh", self.center + QPoint(112, 0))
        self.assertEqual(self.w.scene_issue(), "setup_binary")
        button = next(btn for btn in self.win.rel_inspector.findChildren(QPushButton)
                      if btn.isVisible() and btn.text() == "设置双黑洞绕转初速")
        button.click()
        self.assertIsNone(self.w.scene_issue())
        self.assertEqual(self.w.effective_physics_mode(), "gr_binary_gw")
        a, b = self.w.bodies
        self.assertAlmostEqual(a.vy, -0.25)
        self.assertAlmostEqual(b.vy, 0.25)
        self.win.step_once()
        self.assertGreater(b.y, 0.0)
        self.win.undo()
        self.assertTrue(all(obj.fixed for obj in self.w.bodies))

    def test_invalid_orbit_and_mixed_scene(self):
        self.drag("rel_star", self.center, shift=True)
        self.assertFalse(self.w.bodies)
        self.assertFalse(self.win._rel_undo_stack)
        self.drag("rel_galaxy", self.center, shift=True)
        self.assertEqual(len(self.w.bodies), 12)
        self.drag("rel_particle", self.center)
        self.win.set_running(True)
        self.assertFalse(self.win.is_running)
        self.assertFalse(self.vp.warning.isHidden())
        self.win.undo()
        self.assertIsNone(self.w.scene_issue())
        self.win.set_running(True)
        self.assertTrue(self.win.is_running)
        self.win.select_rel_tool("rel_galaxy")
        self.assertFalse(self.win.is_running)

    def test_drag_and_duplicate_galaxy_or_spring(self):
        for tool in ("rel_spring", "rel_galaxy"):
            self.win.load_relativity_template("rel_empty")
            self.drag(tool, self.center, QPoint(96, 0))
            self.win.duplicate_selected()
            a, b = self.w.bodies
            self.win.step_once()
            if tool == "rel_galaxy":
                self.assertAlmostEqual(b.x, b.comoving_x * self.w.scale_factor_a)
                self.assertGreater(b.x, 1.0)
            else:
                self.assertAlmostEqual(b.x - a.x, 1.0)
                self.assertAlmostEqual(b.y - a.y, 0.6)

    def test_scrub_then_save_open_and_rewind(self):
        self.win.load_relativity_template("compton_photon_scattering")
        initial = self.w.serialize_scene()
        self.win.set_running(True)
        self.win._advance_relativity(180)
        self.win._update_timeline_ui()
        self.win.scrubber.setValue(160)
        self.assertFalse(self.win.is_running)
        self.assertEqual(self.win.scrubber.value(), self.w.history_index)
        self.win.step_once()
        self.assertEqual(len(self.w.history), 162)
        saved = self.w.serialize_scene()
        self.assertTrue(any(ph.compton_done for ph in self.w.photons))
        path = str(Path(self.temp.name) / "sample.phso")
        self.win._write_scene_file(path)
        self.win.load_relativity_template("rel_empty")
        self.win.open_scene_file(path)
        self.assertIn("sample", self.win.cmb_template.currentText())
        self.assertEqual(self.win.rel_world.serialize_scene(), saved)
        self.win.rewind_to_start()
        self.assertEqual(self.win.rel_world.serialize_scene(), initial)
        self.win.cmb_template.setCurrentIndex(self.win.cmb_template.findData("twin_paradox_dilation"))
        self.assertEqual(self.win.cmb_template.currentData(), "twin_paradox_dilation")
        self.assertFalse(self.win.current_file_path)

    def test_rate_changes_while_playing_do_not_start_over(self):
        self.win.load_relativity_template("twin_paradox_dilation")
        self.win.set_running(True)
        self.win._advance_relativity(10)
        before = self.w.time
        self.win.rel_inspector.sp_ts.setValue(10.0)
        self.assertTrue(self.win.is_running)
        self.assertEqual(self.w.time, before)
        self.win.step_once()
        self.assertAlmostEqual(self.w.time, before + 10 / 60)
        self.win.rewind_to_start()
        self.assertEqual(self.w.time_scale, 10)


if __name__ == "__main__":
    unittest.main()
