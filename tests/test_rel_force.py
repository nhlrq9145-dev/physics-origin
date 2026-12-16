"""Applied-force regression tests in lab and local orthonormal frames."""

import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from physics_origin.relativity.world import RelativisticBody, RelativisticWorld


class AppliedForceTests(unittest.TestCase):
    @staticmethod
    def make_world(mode="sr_kinematics", spin=0.0):
        world = RelativisticWorld()
        world.physics_mode = mode
        if mode.startswith("gr_"):
            world.add_body(dict(role="black_hole", r_s=2, rest_mass=1, spin_a=spin, x=1, y=-2))
        return world

    def test_eligibility_and_old_files(self):
        self.assertTrue(RelativisticBody().can_apply_force())
        for opts in (dict(role="black_hole", fixed=False), dict(role="galaxy"), dict(fixed=True),
                     dict(alive=False), dict(captured=True), dict(decayed=True)):
            with self.subTest(opts=opts):
                b = RelativisticBody(dict(opts, force_x=1))
                self.assertFalse(b.can_apply_force())
                self.assertIsNone(b.applied_force_per_mass())
        w = self.make_world()
        w.load_scene_data(dict(physics_mode="sr_kinematics", bodies=[dict(x=1, vx=0.2)]))
        b = w.bodies[0]
        self.assertEqual((b.force_x, b.force_y), (0, 0))
        w.step(1)
        self.assertAlmostEqual(b.x, 1.2)

    def test_lab_impulse_work_and_mass_dependence(self):
        w = self.make_world()
        light, heavy = [w.add_body(dict(force_x=3, force_y=-4, rest_mass=m)) for m in (1, 5)]
        w.step(2)
        for b in (light, heavy):
            px, py = b.relativistic_momentum()
            self.assertAlmostEqual(px, 6, places=10)
            self.assertAlmostEqual(py, -8, places=10)
            self.assertAlmostEqual(b.relativistic_energy() - b.rest_mass, 3*b.x - 4*b.y, places=10)
            self.assertAlmostEqual(b.proper_time, math.asinh(10 / b.rest_mass) * b.rest_mass / 5, places=10)
            self.assertLess(b.speed(), 1)
        self.assertGreater(light.speed(), heavy.speed())
        self.assertLess(light.proper_time, heavy.proper_time)

    def test_combined_force_spring_em_and_thrust(self):
        for bz in (0.0, 2.0):
            with self.subTest(bz=bz):
                w = self.make_world()
                w.electric_x, w.magnetic_bz = 0.5, bz
                # +1 electric, +2 external, -3 spring. The y thrust also cancels.
                b = w.add_body(dict(x=2, rest_mass=2, spring_k=1.5, charge=2,
                                    force_x=2, force_y=-1, proper_accel=0.5, proper_accel_dir=(0, 1)))
                w.step(4)
                self.assertEqual((b.x, b.y, b.vx, b.vy), (2, 0, 0, 0))
                self.assertAlmostEqual(b.proper_time, 4)

    def test_high_gamma_uses_momentum_and_survives_edit_replay_and_load(self):
        w = self.make_world()
        w.time_scale, w.substeps = 200, 8
        w.electric_x, w.electric_y = 20, 20
        b = w.add_body(dict(rest_mass=0.01, force_x=100, force_y=100, charge=20))
        w.capture_authored_state()
        for _ in range(400):
            w.step(2 / 60)
            self.assertLess(b.speed(), w.c)
        impulse = 500 * w.time
        self.assertAlmostEqual(b.gamma / math.hypot(1, impulse / 0.01, impulse / 0.01), 1, places=10)
        for p in b.relativistic_momentum():
            self.assertAlmostEqual(p / impulse, 1, places=10)
        rate = math.hypot(500, 500) / 0.01
        self.assertAlmostEqual(b.proper_time, math.asinh(rate * w.time) / rate, places=12)
        final = w.serialize_scene()
        w.scrub_to_history_index(395)
        for _ in range(5):
            w.step(2 / 60)
        self.assertEqual(w.serialize_scene(), final)
        w.load_scene_data(final)
        b = w.bodies[0]
        p = b.relativistic_momentum()
        w.capture_authored_state()
        self.assertEqual(b.relativistic_momentum(), p)
        b.vx, b.vy = 0.6, 0.0
        w.capture_authored_state()
        self.assertAlmostEqual(b.gamma, 1.25)
        self.assertAlmostEqual(b.relativistic_momentum()[0], 0.0075)

    def test_high_gamma_magnetic_push_and_comoving_photon(self):
        w = self.make_world()
        w.time_scale, w.substeps = 200, 8
        w.electric_x = w.electric_y = w.magnetic_bz = 20
        b = w.add_body(dict(rest_mass=0.01, charge=20, force_x=100, force_y=100))
        for _ in range(600):
            w.step(2 / 60)
            self.assertLess(b.speed(), w.c)
        self.assertTrue(math.isfinite(b.gamma))
        w = self.make_world()
        w.time_scale, w.substeps = 200, 8
        el = w.add_body(dict(role="electron", rest_mass=0.01, force_x=1000))
        for _ in range(200):
            w.step(2 / 60)
        el.force_x = 0
        photon = w.add_photon(dict(x=el.x, y=el.y, compton_scatter_deg=90))
        w.step(0.0001)
        self.assertTrue(photon.compton_done)
        self.assertGreater(photon.energy, 0)
        self.assertLess(photon.energy, 1e-12)
        self.assertTrue(math.isfinite(photon.obs_wavelength_nm))
        self.assertLess(el.speed(), w.c)
        w.load_scene_data(w.serialize_scene())
        self.assertEqual(w.photons[0].energy, photon.energy)

    def test_external_impulse_through_fusion_and_replay(self):
        w = self.make_world()
        a = w.add_body(dict(x=-0.5, vx=0.4, collision_mode="inelastic", force_x=0.1, force_y=-0.2))
        b = w.add_body(dict(x=0.5, vx=-0.4, collision_mode="inelastic", force_x=-0.05, force_y=0.1))
        w.capture_authored_state()
        for _ in range(2):
            w.step(2)
            self.assertFalse(b.alive)
            self.assertEqual((a.force_x, a.force_y), (0.05, -0.1))
            px, py = a.relativistic_momentum()
            self.assertAlmostEqual(px, 0.1, places=10)
            self.assertAlmostEqual(py, -0.2, places=10)
            w.scrub_to_history_index(0)
            self.assertTrue(b.alive)
            self.assertEqual((a.force_x, a.force_y), (0.1, -0.2))

    def test_newtonian_reference_and_accelerating_ship(self):
        w = self.make_world()
        starship = w.add_body(dict(role="starship", force_x=2, turnaround_dist=0.5))
        reference = w.add_body(dict(role="newton_ref", newtonian_only=True, force_x=2))
        w.step(2)
        self.assertAlmostEqual(reference.x, 4)
        self.assertAlmostEqual(reference.vx, 4)
        self.assertAlmostEqual(starship.vx, 4 / math.sqrt(17))
        self.assertFalse(starship.turnaround_done)  # Turnaround is an inertial-flight option.

    def test_static_schwarzschild_balance(self):
        # At r=6M a static observer needs local force m M / (r² sqrt(1 - 2M/r)).
        radius, mass = 6, 2
        lapse = math.sqrt(1 - 2 / radius)
        for mode in ("gr_schwarzschild", "gr_kerr"):
            w = self.make_world(mode)
            b = w.add_body(dict(role="star", x=1, y=-2+radius, rest_mass=mass,
                                force_y=mass / (radius**2 * lapse)))
            for _ in range(50):
                w.step(0.1)
            self.assertAlmostEqual(b.y, 4, places=7)
            self.assertAlmostEqual(b.speed(), 0, places=7)
            self.assertAlmostEqual(b.proper_time, 5 * lapse, places=7)

    def test_zero_spin_and_save_resume(self):
        results = []
        for mode in ("gr_schwarzschild", "gr_kerr"):
            w = self.make_world(mode)
            b = w.add_body(dict(role="star", x=11, y=-2, rest_mass=2, vx=-0.2, vy=0.25,
                                force_x=0.2, proper_accel=0.05, proper_accel_dir=(0, 1)))
            w.capture_authored_state()
            w.step(0.2)
            saved = w.serialize_scene()
            for _ in range(30):
                w.step(0.1)
            results.append((b.x, b.y, b.vx, b.vy, b.proper_time))
            w.restore_authored_state()
            self.assertEqual(w.bodies[-1].force_x, 0.2)
            w.load_scene_data(saved)
            for _ in range(30):
                w.step(0.1)
            restored = w.bodies[-1]
            self.assertEqual((restored.x, restored.y), (b.x, b.y))
        for a, b in zip(*results):
            self.assertAlmostEqual(a, b, places=9)

    def test_kerr_mass_shell_and_release(self):
        w = self.make_world("gr_kerr", spin=0.93)
        probe = w.add_body(dict(role="starship", x=7, y=-2, vy=0.25, force_y=0.15, rest_mass=2))
        initial_L = probe.gr_ang_mom
        for _ in range(40):
            w.step(0.1)
            E = probe.gr_energy / probe.rest_mass
            L = probe.gr_ang_mom / probe.rest_mass
            a, r = 0.93, probe.kerr_r
            rhs = E*E - 1 + 2/r + (a*a*(E*E-1) - L*L)/r**2 + 2*(L-a*E)**2/r**3
            self.assertAlmostEqual(probe.kerr_ur**2, rhs, places=11)
            self.assertFalse(probe.captured)
        self.assertGreater(probe.gr_ang_mom, initial_L)
        probe.force_y = 0
        last = (probe.gr_ang_mom, probe.gr_energy)
        w.step(1)
        self.assertEqual((probe.gr_ang_mom, probe.gr_energy), last)


if __name__ == "__main__":
    unittest.main()
