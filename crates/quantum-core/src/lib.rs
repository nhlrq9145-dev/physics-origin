//! Physics Origin RS — Exact 2D Split-Operator FFT Quantum Mechanics Engine (`quantum-core`).

pub mod elements;
pub mod fft2d;
pub mod world;

pub use elements::{
    hermite_poly, BoundaryKind, QuantumDetector, QuantumPotential, QuantumProbe,
    QuantumProbeReading, WavePacketSource,
};
pub use fft2d::{Complex64, Fft2dPlan};
pub use world::{QuantumHistoryFrame, QuantumSceneData, QuantumTelemetry, QuantumWorld};
