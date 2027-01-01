//! Physics Origin RS — Ultra-High-Precision Relativity Engine (`relativity-core`).

pub mod body;
pub mod dopri5;
pub mod fields;
pub mod presets;
pub mod world;

pub use body::{f64_ulp, hypot3, lorentz_gamma, RelativisticBody, RelativisticPhoton};
pub use dopri5::{integrate_dopri5, step_rk5};
pub use fields::{RelFieldZone, RelProbe, RelProbeReading};
pub use presets::{
    build_relativistic_template, RelTemplateMeta, ALL_REL_TEMPLATES, REL_CATEGORY_NAMES,
};
pub use world::{RelHistoryFrame, RelSceneData, RelTelemetry, RelativisticWorld};
