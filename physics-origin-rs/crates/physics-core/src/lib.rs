//! Physics Origin RS — Ultra-High-Precision Classical Physics Engine (`physics-core`).

pub mod body;
pub mod collision;
pub mod constraints;
pub mod fields;
pub mod optics;
pub mod presets;
pub mod sensors;
pub mod vec2;
pub mod world;

pub use body::{find_material, BodyType, ExternalForce, MaterialPreset, RigidBody, ShapeKind, MATERIALS};
pub use collision::{detect_collision, ContactConstraint, ContactManifold};
pub use constraints::{
    Constraint, DistanceJoint, GearJoint, PinJoint, PrismaticJoint, PulleyJoint, SpringJoint,
    WeldJoint,
};
pub use fields::FieldZone;
pub use optics::{
    get_lens_spec, refractive_index_at_wavelength, trace_world_rays, wavelength_to_hex,
    wavelength_to_rgb, LensKind, LensSpec, RaySegment, RaySource, WHITE_SPECTRUM_NM,
};
pub use presets::{build_template, ALL_CLASSICAL_TEMPLATES, CATEGORY_NAMES, ClassicalTemplateMeta};
pub use sensors::{AbsorberSink, FieldProbe, ParticleEmitter, Photogate, ProbeReading};
pub use vec2::{clamp_f64, compute_polygon_mass_props, wrap_angle_diff, Vec2};
pub use world::{
    CenterOfMass, EnergyReport, HistoryFrame, LiveContact, MomentumReport, PhysicsWorld, SceneData,
    ThermalStats,
};
