"""Regression tests for user-built SR scenes and edited FLRW initial values."""

import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from physics_origin.relativity.presets import build_relativistic_template
from physics_origin.relativity.world import RelativisticWorld


class SpecialRelativityTests(unittest.TestCase):
    def setUp(self):
        self.w = RelativisticWorld()
        self.w.physics_mode = "sr_kinematics"
        self.w.substeps = 4

    def test_offset_diagonal_round_trip_and_reunion(self):
        ship = self.w.add_body({"x": 10, "y": -4, "vx": -0.3, "vy": 0.4, "turnaround_dist": 1.5})
        self.w.step(4.4)
        self.assertTrue(ship.turnaround_done)
        self.assertAlmostEqual(ship.x, 9.52)
        self.assertAlmostEqual(ship.y, -3.36)
        self.w.step(2.7)
        self.assertEqual((ship.x, ship.y, ship.speed()), (10, -4, 0))
        self.assertAlmostEqual(ship.proper_time, 6 * math.sqrt(0.75) + 1.1)

    def test_acceleration_and_electric_field_sum_until_decay(self):
        self.w.electric_x = 0.25
        b = self.w.add_body({"proper_accel": 0.5, "charge": 2, "decay_tau0": 0.7})
        self.w.step(2)
        self.assertTrue(b.decayed)
        self.assertAlmostEqual(b.x, math.cosh(0.7) - 1, places=10)
        self.assertAlmostEqual(b.proper_time, 0.7)
        self.assertEqual(b.speed(), 0)

    def test_magnetic_radius_at_coarse_steps(self):
        self.w.magnetic_bz = 0.3
        b = self.w.add_body({"charge": 1, "vx": 0.6})
        radius = 1.25 * 0.6 / 0.3
        for _ in range(20):
            self.w.step(2)
            self.assertAlmostEqual(math.hypot(b.x, b.y + radius), radius, places=10)
            self.assertAlmostEqual(b.gamma, 1.25, places=10)

    def test_electrically_balanced_spring(self):
        self.w.electric_x = 3.0
        b = self.w.add_body({"spring_k": 1.5, "charge": 1, "x": 2})
        self.w.step(3)
        self.assertAlmostEqual(b.x, 2)
        self.assertAlmostEqual(b.proper_time, 3)

    def test_moving_compton_target_conserves_four_momentum(self):
        self.w.add_body({"role": "electron", "vx": 0.2, "vy": -0.1, "y": 0.2})
        ph = self.w.add_photon({"x": -1.6, "y": 0, "compton_scatter_deg": 90})
        before = self.w.compute_rel_telemetry()
        self.w.step(3)
        after = self.w.compute_rel_telemetry()
        self.assertTrue(ph.compton_done)
        self.assertAlmostEqual(ph.energy, 0.8 / (1.1 + math.sqrt(0.95)), places=12)
        for key in ("total_e", "px", "py"):
            self.assertAlmostEqual(before[key], after[key], places=12)

    def test_fast_playback_preserves_small_particle_collision(self):
        a = self.w.add_body({"collision_mode": "elastic", "radius": 0.05, "x": -1, "vx": 0.8})
        b = self.w.add_body({"collision_mode": "elastic", "radius": 0.05, "x": 1, "vx": -0.8})
        self.w.step(4)
        self.assertAlmostEqual(a.vx, -0.8)
        self.assertAlmostEqual(b.vx, 0.8)

    def test_beaming_keeps_wavelength_outside_visible_band(self):
        build_relativistic_template("velocity_addition_beaming", self.w)
        front, rear = self.w.photons[1], self.w.photons[7]
        self.assertLess(front.wavelength_nm, 200)
        self.assertGreater(rear.wavelength_nm, 1200)
        for ph in (front, rear):
            self.assertAlmostEqual(ph.wavelength_nm * ph.energy, 540)


class CosmologyTests(unittest.TestCase):
    def test_parameter_edits_update_galaxies_and_preserve_contraction(self):
        w = RelativisticWorld()
        build_relativistic_template("cosmology_big_crunch", w)
        self.assertAlmostEqual(w.cosmology_c, 0.306601394, places=8)
        self.assertTrue(w.sync_cosmology(contracting=True))
        w.scale_factor_a = 1.0
        self.assertTrue(w.sync_cosmology())
        self.assertAlmostEqual(w.hubble_h, -w.hubble_h0)
        self.assertAlmostEqual(w.decel_q, 1.2)
        g = w.bodies[1]
        self.assertAlmostEqual(g.x, g.comoving_x)
        self.assertAlmostEqual(g.vx, w.hubble_h * g.x)
        self.assertAlmostEqual(g.redshift_z, -g.speed() / w.cosmology_c)
        w.scale_factor_a = 2.0
        self.assertFalse(w.sync_cosmology())

    def test_collapse_cutoff_does_not_restart_or_leave_stale_velocities(self):
        w = RelativisticWorld()
        build_relativistic_template("cosmology_big_crunch", w)
        w.substeps = 15  # check both odd and even totals
        for _ in range(680):
            w.step(1 / 60)
        for _ in range(3):
            self.assertEqual((w.scale_factor_a, w.a_dot, w.hubble_h), (0.08, 0, 0))
            self.assertTrue(all(g.speed() == 0 and g.redshift_z == 0 for g in w.bodies))
            w.step(1 / 60)

    def test_fast_expansion_stays_finite(self):
        w = RelativisticWorld()
        build_relativistic_template("cosmic_inflation_desitter", w)
        w.time_scale, w.substeps, w.hubble_h0 = 200, 8, 0.4
        self.assertTrue(w.sync_cosmology())
        w.step(1 / 30)
        self.assertAlmostEqual(w.scale_factor_a, 0.18 * math.exp(w.hubble_h0 * w.time), places=6)
        for _ in range(25):
            w.step(1 / 30)
        self.assertTrue(w.cosmology_finished())
        self.assertAlmostEqual(w.hubble_h, 0.4)
        self.assertTrue(all(math.isfinite(g.speed()) for g in w.bodies))


if __name__ == "__main__":
    unittest.main()
