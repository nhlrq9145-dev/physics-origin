"""Regression tests for authored black-hole scenes and the first simulation frame."""

import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from physics_origin.relativity.presets import build_relativistic_template
from physics_origin.relativity.world import RelativisticWorld


class GeodesicTests(unittest.TestCase):
    @staticmethod
    def scene(spin=0.0):
        world = RelativisticWorld()
        world.physics_mode = "auto"
        world.add_body(dict(role="black_hole", x=4, y=-3, spin_a=spin, r_s=2, rest_mass=1))
        return world

    def test_preset_velocity_is_continuous_at_start(self):
        for key in ("isco_black_hole", "kerr_frame_dragging", "penrose_energy_extraction"):
            with self.subTest(key=key):
                w = RelativisticWorld()
                build_relativistic_template(key, w)
                before = [(b.vx, b.vy) for b in w.bodies[1:]]
                w.step(1e-8)
                for b, (vx, vy) in zip(w.bodies[1:], before):
                    self.assertGreater(math.hypot(vx, vy), 0.01)
                    self.assertLess(math.hypot(b.vx - vx, b.vy - vy), 1e-6)

    def test_authored_circular_orbits_both_directions(self):
        for spin in (0.0, 0.95, -0.95):
            for clockwise in (False, True):
                with self.subTest(spin=spin, clockwise=clockwise):
                    w = self.scene(spin)
                    self.assertIsNone(w.circular_orbit_velocity(4, -3))
                    vx, vy = w.circular_orbit_velocity(4, 7, clockwise)
                    self.assertAlmostEqual(vx, -10 / (math.copysign(10**1.5, -1 if clockwise else 1) + spin))
                    b = w.add_body(dict(role="star", x=4, y=7, vx=vx, vy=vy))
                    for _ in range(100):
                        w.step(0.2)
                    self.assertAlmostEqual(math.hypot(b.x - 4, b.y + 3), 10, places=9)
                    self.assertEqual(b.x > 4, clockwise)
        self.assertIsNone(self.scene().circular_orbit_velocity(7, -3))
        self.assertIsNone(RelativisticWorld().circular_orbit_velocity(10, 0))

    def test_source_added_last_and_edited_no_teleport(self):
        w = RelativisticWorld()
        w.physics_mode = "auto"
        b = w.add_body(dict(role="star", x=9, y=5, vx=-0.1, vy=0.25))
        ph = w.add_photon(dict(x=4, y=5, kx=1, ky=0))
        bh = w.add_body(dict(role="black_hole", x=4, y=1, spin_a=0.9, r_s=2))
        self.assertEqual(ph.emit_r, 4)
        for spin in (0.9, 0.0, -0.8):
            bh.x += 1
            bh.spin_a = spin
            w.sync_gr_state_from_cartesian(bh)
            self.assertAlmostEqual(ph.emit_r, math.hypot(ph.x - bh.x, ph.y - bh.y))
            x0, y0, vx, vy = b.x, b.y, b.vx, b.vy
            w.step(1e-5)
            self.assertAlmostEqual((b.x - x0) / 1e-5, vx, places=6)
            self.assertAlmostEqual((b.y - y0) / 1e-5, vy, places=6)

    def test_strong_field_preview_matches_spawn(self):
        for spin in (0.0, 0.95, -0.95):
            w = self.scene(spin)
            before = w.serialize_scene()
            vx, vy = w.constrain_gr_velocity(6.3, -3, 0.9, -0.25)
            self.assertEqual(before, w.serialize_scene())
            self.assertLess(vx, 0.9)
            b = w.add_body(dict(role="star", x=6.3, y=-3, vx=0.9, vy=-0.25))
            self.assertEqual((b.vx, b.vy), (vx, vy))
            w.step(1e-7)
            self.assertLess(math.hypot(b.vx - vx, b.vy - vy), 1e-6)
        w.physics_mode = "sr_kinematics"
        self.assertEqual(w.constrain_gr_velocity(6.3, -3, 0.9, -0.25), (0.9, -0.25))

    def test_center_is_captured_and_distant_ray_keeps_moving(self):
        for spin in (0.0, 0.9):
            w = self.scene(spin)
            b = w.add_body(dict(x=4, y=-3))
            ray = w.add_photon(dict(x=4, y=-3))
            far = w.add_photon(dict(x=404, y=-3))
            w.step(0.1)
            self.assertTrue(b.captured and ray.captured)
            self.assertEqual((b.x, b.y), (4, -3))
            self.assertGreater(far.x, 404.09)

    def test_kerr_null_rays_and_clock(self):
        results = []
        for spin in (-0.95, 0.95):
            w = self.scene(spin)
            clock = w.add_body(dict(role="clock", x=10, y=-3))
            ray = w.add_photon(dict(x=10, y=-3))
            flat = w.add_photon(dict(x=10, y=-3, flat_reference=True))
            w.step(1.0)
            self.assertAlmostEqual(clock.proper_time, math.sqrt(1 - 2 / 6))
            self.assertAlmostEqual(flat.x, 11.0)
            self.assertGreater(ray.x, 10)
            self.assertLess(ray.x, flat.x)
            self.assertGreater((ray.y + 3) * spin, 0)
            self.assertGreater(ray.obs_wavelength_nm, ray.wavelength_nm)
            results.append((ray.x, ray.y))
        self.assertAlmostEqual(results[0][0], results[1][0])
        self.assertAlmostEqual(results[0][1] + results[1][1], -6.0)

    def test_kerr_zero_spin_limit(self):
        def propagate(mode):
            w = self.scene()
            w.physics_mode = mode
            b = w.add_body(dict(x=11, y=2, vx=-0.1, vy=0.24))
            ph = w.add_photon(dict(x=-5, y=3, kx=1, ky=-0.1))
            for _ in range(100):
                w.step(0.1)
            return b.x, b.y, b.proper_time, ph.x, ph.y, ph.obs_wavelength_nm

        for a, b in zip(propagate("gr_schwarzschild"), propagate("gr_kerr")):
            self.assertAlmostEqual(a, b, places=8)

    def test_auto_binary_merger_and_drift(self):
        w = RelativisticWorld()
        w.physics_mode = "auto"
        for x in (3, 3.01):
            w.add_body(dict(role="black_hole", x=x, y=-1, vx=0.2, fixed=False, r_s=1, rest_mass=0.5))
        w.step(0.1)
        w.step(1.0)
        self.assertTrue(w.gw_merged)
        self.assertEqual(w.effective_physics_mode(), "gr_binary_gw")
        remnant = w.get_primary_black_hole()
        self.assertAlmostEqual(remnant.x, 3.005 + 1.1 * 0.2)
        self.assertAlmostEqual(remnant.rest_mass, 0.95)
        self.assertAlmostEqual(remnant.r_s, 1.9)

    def test_fast_close_encounter_is_bounded(self):
        w = RelativisticWorld()
        w.physics_mode = "auto"
        w.substeps = 4
        w.gw_strength = 5.0
        for sign in (1, -1):
            w.add_body(dict(role="black_hole", fixed=False, rest_mass=0.1, r_s=0.2,
                            x=0.24 * sign, vx=-0.72 * sign, vy=0.15 * sign))
        w.step(1.6)
        for b in w.bodies:
            self.assertLess(b.speed(), w.c)
            self.assertLess(math.hypot(b.x, b.y), 2.0)


if __name__ == "__main__":
    unittest.main()
