"""Symplectic 2D Classical Physics, EM Field & Geometrical Optics Core."""

from .vec2 import clamp, compute_polygon_mass_props, normalize, rotate
from .body import MATERIALS, ExternalForce, RigidBody
from .fields import FieldZone
from .optics import (
    WHITE_SPECTRUM_NM,
    RaySource,
    get_lens_spec,
    refractive_index_at_wavelength,
    trace_world_rays,
    wavelength_to_hex,
)
from .collision import ContactConstraint, detect_collision
from .constraints import (
    DistanceJoint,
    GearJoint,
    PinJoint,
    PrismaticJoint,
    PulleyJoint,
    SpringJoint,
    WeldJoint,
    create_constraint_from_data,
)
from .world import PhysicsWorld

__all__ = [
    "clamp",
    "normalize",
    "rotate",
    "compute_polygon_mass_props",
    "MATERIALS",
    "ExternalForce",
    "RigidBody",
    "FieldZone",
    "WHITE_SPECTRUM_NM",
    "RaySource",
    "wavelength_to_hex",
    "refractive_index_at_wavelength",
    "get_lens_spec",
    "trace_world_rays",
    "detect_collision",
    "ContactConstraint",
    "PinJoint",
    "DistanceJoint",
    "SpringJoint",
    "PulleyJoint",
    "PrismaticJoint",
    "WeldJoint",
    "GearJoint",
    "create_constraint_from_data",
    "PhysicsWorld",
]
