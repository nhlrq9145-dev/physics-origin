# Physics Origin RS (v3.0.0)

**Physics Origin RS** is a pure native **Rust + WebGPU (`wgpu` / `egui`)** physics simulation engine and interactive 2D CAD desktop studio covering **three physics realms**: **Classical Mechanics**, **Special/General Relativity & Cosmology**, and **Quantum Mechanics**.

## Workspace Architecture

| Crate | Role | Numerical & Rendering Highlights |
| --- | --- | --- |
| [`crates/physics-core`](crates/physics-core) | Classical Mechanics, EM, Optics, Thermo, Waves, Astro (`f64`) | 4th-order Yoshida symplectic + 14,400 Hz Velocity-Verlet/SHAKE/RATTLE + Boris gyration + exact Bernoulli wind/Stokes ODE + central $1/r^2$ & harmonic fields + thermostat walls + 7-$\lambda$ Cauchy/Snell/Fresnel optics + emitters, gas lattice, photogates, absorbers & probes |
| [`crates/relativity-core`](crates/relativity-core) | Special Relativity, Schwarzschild/Kerr GR, 2.5PN Binary GW, Curved FLRW (`f64`) | Adaptive 5th-order `DOPRI5` (`rtol=1e-13, atol=1e-14`), exact Kerr/Schwarzschild geodesics, ZAMO Penrose split, 2.5PN GW inspiral, curved FLRW cosmology, localized relativistic EM zones (16× micro-stepping), 7-ray parallel photon beams & metric probes |
| [`crates/quantum-core`](crates/quantum-core) | 2D Pauli-Schrödinger & Gross-Pitaevskii BEC Engine (`f64`) | Precomputed Split-Operator 2D FFT (`128² ≈ 305 FPS`, `256² ≈ 69 FPS`), uniform magnetic gauge $B_z$ (cyclotron & Landau levels), unitary Peierls-gauge Aharonov-Bohm solenoids, exact $SU(2)$ Pauli spin-1/2 (Larmor & Stern-Gerlach), Gram-Schmidt excited eigenstates `|0>`–`|5>`, Born collapse, BEC $g|\psi|^2$, AC driving, 1D cross-sections, gauge-invariant $\vec{J}(x,y)$ streamlines & timeline keyframes |
| [`crates/physics-app`](crates/physics-app) | Native Windows WebGPU Desktop Studio (`eframe` / `egui` / `wgpu`) | 3 real-time WGSL shaders (`wave_field.wgsl`, `spacetime_field.wgsl`, `quantum_field.wgsl`), 12 persisted themes (`A/F/G/I/K/M/T1–T6`), blank sandbox + persistent local User Model Library, ZH-CN / EN-US toggle, Undo/Redo, Duplicate, Grid Snap, 3-tab oscilloscope & timeline scrubbing |

## Build & Verify

```powershell
# Run all workspace unit tests & exact analytical physics formula audits (14/14)
cargo test --release --workspace

# Build optimized standalone executable (~10.7 MB)
cargo build --release --workspace
.\target\release\Physics-Origin-RS.exe
```
