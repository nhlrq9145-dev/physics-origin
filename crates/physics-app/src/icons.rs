//! Crisp Minimalist Anti-Aliased Vector Icon System (Zero Ugly Unicode Emojis).

use eframe::egui::{Color32, Painter, Pos2, Rect, Rounding, Shape, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    // Brand & Navigation
    Atom,
    ClassicalGear,
    CosmosOrbit,
    Plus,
    FolderOpen,
    Save,
    FitView,
    ScopeChart,
    Layers,
    PanelRight,
    ThemeDark,
    ThemeLight,
    Palette,
    ChevronDown,
    Search,
    Close,
    Trash,
    Edit,
    Check,
    Export,
    Undo,
    Redo,
    Copy,
    MagnetSnap,
    MoreGrid,

    // Playback Transport
    Reset,
    Play,
    Pause,
    StepForward,

    // Classical CAD Tools
    Cursor,
    Box,
    Circle,
    Particle,
    Polygon,
    Wedge,
    ArcTrack,
    Conveyor,
    EmField,
    WindField,
    CentralField,
    RayLight,
    Emitter,
    GasGrid,
    Absorber,
    Photogate,
    Probe,
    PinJoint,
    RigidRod,
    Rope,
    Spring,
    Pulley,
    Prismatic,
    Weld,
    Gear,
    VelocityVec,
    ForceBolt,

    // Relativity Tools
    BlackHole,
    KerrSpin,
    StarProbe,
    Starship,
    Electron,
    Clock,
    Photon,
    PhotonBeam,
    Galaxy,

    // Quantum Mechanics Tools
    QuantumWave,
    HermiteMode,
    Barrier,
    DoubleSlit,
    HarmonicWell,
    DoubleWell,
    AbSolenoid,
    SternGerlach,
    CoulombAtom,
    DetectorScreen,
    GroundState,
    MeasureCollapse,
}

/// Paint a crisp, balanced geometric vector icon centered in `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, col: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let sw = (s * 0.21).clamp(1.25_f32, 1.9_f32);
    let st = Stroke::new(sw, col);
    let st_thin = Stroke::new((sw * 0.82).max(1.0_f32), col);

    let pt = |nx: f32, ny: f32| Pos2::new(c.x + nx * s, c.y + ny * s);

    match icon {
        Icon::Atom => {
            painter.circle_filled(c, s * 0.20, col);
            for k in 0..3 {
                let ang = k as f32 * PI / 3.0;
                let (sa, ca) = ang.sin_cos();
                let mut pts = Vec::with_capacity(21);
                for i in 0..=20 {
                    let t = i as f32 * TAU / 20.0;
                    let lx = t.cos() * s * 0.88;
                    let ly = t.sin() * s * 0.36;
                    pts.push(Pos2::new(c.x + lx * ca - ly * sa, c.y + lx * sa + ly * ca));
                }
                painter.add(Shape::line(pts, st_thin));
            }
        }
        Icon::ClassicalGear => {
            painter.circle_stroke(c, s * 0.52, st);
            painter.circle_filled(c, s * 0.18, col);
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let p1 = Pos2::new(c.x + a.cos() * s * 0.56, c.y + a.sin() * s * 0.56);
                let p2 = Pos2::new(c.x + a.cos() * s * 0.84, c.y + a.sin() * s * 0.84);
                painter.line_segment([p1, p2], st);
            }
        }
        Icon::CosmosOrbit => {
            painter.circle_filled(c, s * 0.28, col);
            let mut pts = Vec::with_capacity(25);
            let tilt = -0.45_f32;
            let (st_a, ct_a) = tilt.sin_cos();
            for i in 0..=24 {
                let t = i as f32 * TAU / 24.0;
                let lx = t.cos() * s * 0.90;
                let ly = t.sin() * s * 0.42;
                pts.push(Pos2::new(c.x + lx * ct_a - ly * st_a, c.y + lx * st_a + ly * ct_a));
            }
            painter.add(Shape::line(pts, st_thin));
            painter.circle_filled(pt(0.66, -0.34), s * 0.14, col);
        }
        Icon::Plus => {
            painter.line_segment([pt(-0.62, 0.0), pt(0.62, 0.0)], st);
            painter.line_segment([pt(0.0, -0.62), pt(0.0, 0.62)], st);
        }
        Icon::FolderOpen => {
            let pts = vec![
                pt(-0.78, -0.52),
                pt(-0.18, -0.52),
                pt(-0.02, -0.32),
                pt(0.78, -0.32),
                pt(0.78, 0.62),
                pt(-0.78, 0.62),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        Icon::Save => {
            let pts = vec![
                pt(-0.68, -0.68),
                pt(0.38, -0.68),
                pt(0.68, -0.38),
                pt(0.68, 0.68),
                pt(-0.68, 0.68),
            ];
            painter.add(Shape::closed_line(pts, st));
            painter.rect_stroke(Rect::from_min_max(pt(-0.36, -0.68), pt(0.28, -0.18)), Rounding::ZERO, st_thin);
            painter.rect_stroke(Rect::from_min_max(pt(-0.38, 0.14), pt(0.38, 0.68)), Rounding::ZERO, st_thin);
        }
        Icon::FitView => {
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                painter.line_segment([pt(sx * 0.74, sy * 0.34), pt(sx * 0.74, sy * 0.74)], st);
                painter.line_segment([pt(sx * 0.34, sy * 0.74), pt(sx * 0.74, sy * 0.74)], st);
            }
            painter.circle_filled(c, s * 0.16, col);
        }
        Icon::ScopeChart => {
            let pts = vec![
                pt(-0.82, 0.18),
                pt(-0.46, 0.18),
                pt(-0.24, -0.58),
                pt(0.08, 0.58),
                pt(0.36, -0.26),
                pt(0.54, 0.18),
                pt(0.82, 0.18),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icon::Layers => {
            let top = vec![pt(0.0, -0.70), pt(0.76, -0.28), pt(0.0, 0.14), pt(-0.76, -0.28)];
            painter.add(Shape::closed_line(top, st));
            painter.add(Shape::line(vec![pt(-0.74, 0.10), pt(0.0, 0.50), pt(0.74, 0.10)], st_thin));
            painter.add(Shape::line(vec![pt(-0.74, 0.42), pt(0.0, 0.80), pt(0.74, 0.42)], st_thin));
        }
        Icon::PanelRight => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.78, -0.62), pt(0.78, 0.62)), Rounding::same(2.0), st);
            painter.line_segment([pt(0.24, -0.60), pt(0.24, 0.60)], st);
        }
        Icon::ThemeDark => {
            // Crisp closed crescent moon (outer arc + concave inner arc)
            let mut pts = Vec::with_capacity(28);
            // Outer arc from ~-40 deg CCW to ~130 deg (around left/bottom)
            for i in 0..=14 {
                let a = -0.82 + (i as f32 / 14.0) * 4.35;
                pts.push(Pos2::new(c.x + a.cos() * s * 0.72, c.y + a.sin() * s * 0.72));
            }
            // Inner concave arc returning back to start
            let ic = Pos2::new(c.x + s * 0.34, c.y - s * 0.24);
            let p_start = pts[0];
            let p_end = *pts.last().unwrap();
            let a0 = (p_end.y - ic.y).atan2(p_end.x - ic.x);
            let mut a1 = (p_start.y - ic.y).atan2(p_start.x - ic.x);
            if a1 > a0 {
                a1 -= TAU;
            }
            let r_in = ((p_start.x - ic.x).hypot(p_start.y - ic.y) + (p_end.x - ic.x).hypot(p_end.y - ic.y)) * 0.5;
            for i in 1..12 {
                let t = i as f32 / 12.0;
                let a = a0 + (a1 - a0) * t;
                pts.push(Pos2::new(ic.x + a.cos() * r_in, ic.y + a.sin() * r_in));
            }
            painter.add(Shape::closed_line(pts, st));
        }
        Icon::ThemeLight => {
            painter.circle_stroke(c, s * 0.36, st);
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                painter.line_segment(
                    [
                        Pos2::new(c.x + a.cos() * s * 0.56, c.y + a.sin() * s * 0.56),
                        Pos2::new(c.x + a.cos() * s * 0.84, c.y + a.sin() * s * 0.84),
                    ],
                    st_thin,
                );
            }
        }
        Icon::Palette => {
            // Crisp artist palette silhouette with 3 swatch dots
            painter.circle_stroke(c, s * 0.72, st);
            painter.circle_filled(pt(-0.30, -0.22), s * 0.14, col);
            painter.circle_filled(pt(0.06, -0.36), s * 0.14, col);
            painter.circle_filled(pt(0.34, -0.10), s * 0.14, col);
            painter.circle_stroke(pt(0.24, 0.30), s * 0.16, st_thin);
        }
        Icon::ChevronDown => {
            painter.add(Shape::line(vec![pt(-0.48, -0.18), pt(0.0, 0.30), pt(0.48, -0.18)], st));
        }
        Icon::Search => {
            painter.circle_stroke(pt(-0.14, -0.14), s * 0.50, st);
            painter.line_segment([pt(0.22, 0.22), pt(0.74, 0.74)], st);
        }
        Icon::Close => {
            painter.line_segment([pt(-0.48, -0.48), pt(0.48, 0.48)], st);
            painter.line_segment([pt(-0.48, 0.48), pt(0.48, -0.48)], st);
        }
        Icon::Trash => {
            painter.line_segment([pt(-0.68, -0.44), pt(0.68, -0.44)], st);
            painter.line_segment([pt(-0.24, -0.72), pt(0.24, -0.72)], st);
            painter.add(Shape::line(
                vec![pt(-0.52, -0.44), pt(-0.42, 0.70), pt(0.42, 0.70), pt(0.52, -0.44)],
                st,
            ));
        }
        Icon::Edit => {
            let pts = vec![
                pt(-0.68, 0.68),
                pt(-0.52, 0.16),
                pt(0.38, -0.74),
                pt(0.74, -0.38),
                pt(-0.16, 0.52),
            ];
            painter.add(Shape::closed_line(pts, st_thin));
            painter.line_segment([pt(0.18, -0.54), pt(0.54, -0.18)], st_thin);
        }
        Icon::Check => {
            painter.add(Shape::line(vec![pt(-0.64, 0.04), pt(-0.16, 0.54), pt(0.68, -0.48)], st));
        }
        Icon::Export => {
            painter.add(Shape::line(
                vec![pt(-0.72, 0.16), pt(-0.72, 0.68), pt(0.72, 0.68), pt(0.72, 0.16)],
                st,
            ));
            painter.line_segment([pt(0.0, 0.28), pt(0.0, -0.70)], st);
            painter.add(Shape::line(vec![pt(-0.34, -0.36), pt(0.0, -0.70), pt(0.34, -0.36)], st));
        }
        Icon::Undo => {
            painter.add(Shape::line(vec![pt(-0.34, -0.58), pt(-0.72, -0.24), pt(-0.34, 0.10)], st));
            let mut pts = Vec::with_capacity(11);
            pts.push(pt(-0.70, -0.24));
            pts.push(pt(0.22, -0.24));
            for i in 0..=8 {
                let a = -PI * 0.5 + (i as f32 / 8.0) * PI;
                pts.push(Pos2::new(c.x + (0.22 + a.cos() * 0.44) * s, c.y + (0.20 + a.sin() * 0.44) * s));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::Redo => {
            painter.add(Shape::line(vec![pt(0.34, -0.58), pt(0.72, -0.24), pt(0.34, 0.10)], st));
            let mut pts = Vec::with_capacity(11);
            pts.push(pt(0.70, -0.24));
            pts.push(pt(-0.22, -0.24));
            for i in 0..=8 {
                let a = -PI * 0.5 - (i as f32 / 8.0) * PI;
                pts.push(Pos2::new(c.x + (-0.22 + a.cos() * 0.44) * s, c.y + (0.20 + a.sin() * 0.44) * s));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::Copy => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.24, -0.24), pt(0.72, 0.72)), Rounding::same(1.5), st_thin);
            painter.add(Shape::line(
                vec![pt(-0.24, 0.24), pt(-0.72, 0.24), pt(-0.72, -0.72), pt(0.24, -0.72), pt(0.24, -0.24)],
                st_thin,
            ));
        }
        Icon::MagnetSnap => {
            // Crisp grid-snap reticle
            for &v in &[-0.45_f32, 0.45] {
                painter.line_segment([pt(v, -0.76), pt(v, 0.76)], st_thin);
                painter.line_segment([pt(-0.76, v), pt(0.76, v)], st_thin);
            }
            painter.circle_filled(pt(0.45, -0.45), s * 0.20, col);
        }
        Icon::MoreGrid => {
            for &(x, y) in &[(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                painter.rect_stroke(
                    Rect::from_center_size(pt(x, y), Vec2::splat(s * 0.52)),
                    Rounding::same(1.5),
                    st_thin,
                );
            }
        }

        // Playback Transport
        Icon::Reset => {
            painter.line_segment([pt(-0.54, -0.54), pt(-0.54, 0.54)], st);
            painter.add(Shape::convex_polygon(
                vec![pt(-0.36, 0.0), pt(0.56, -0.54), pt(0.56, 0.54)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![pt(-0.42, -0.60), pt(0.64, 0.0), pt(-0.42, 0.60)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            let r1 = Rect::from_min_max(pt(-0.52, -0.58), pt(-0.14, 0.58));
            let r2 = Rect::from_min_max(pt(0.14, -0.58), pt(0.52, 0.58));
            painter.rect_filled(r1, Rounding::same(1.5), col);
            painter.rect_filled(r2, Rounding::same(1.5), col);
        }
        Icon::StepForward => {
            painter.add(Shape::convex_polygon(
                vec![pt(-0.58, -0.54), pt(0.32, 0.0), pt(-0.58, 0.54)],
                col,
                Stroke::NONE,
            ));
            painter.line_segment([pt(0.52, -0.54), pt(0.52, 0.54)], st);
        }

        // Classical CAD Tools
        Icon::Cursor => {
            let pts = vec![
                pt(-0.46, -0.72),
                pt(-0.46, 0.56),
                pt(-0.10, 0.24),
                pt(0.24, 0.72),
                pt(0.44, 0.60),
                pt(0.12, 0.14),
                pt(0.54, 0.12),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        Icon::Box => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.66, -0.54), pt(0.66, 0.54)), Rounding::same(2.0), st);
        }
        Icon::Circle => {
            painter.circle_stroke(c, s * 0.66, st);
        }
        Icon::Particle => {
            painter.circle_filled(c, s * 0.34, col);
            painter.circle_stroke(c, s * 0.72, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 120)));
        }
        Icon::Polygon => {
            // Equilateral triangle / optical prism
            painter.add(Shape::closed_line(vec![pt(0.0, -0.72), pt(0.72, 0.58), pt(-0.72, 0.58)], st));
        }
        Icon::WindField => {
            painter.add(Shape::line(vec![pt(-0.76, -0.38), pt(0.34, -0.38), pt(0.56, -0.58)], st_thin));
            painter.add(Shape::line(vec![pt(-0.82, 0.04), pt(0.68, 0.04)], st));
            painter.add(Shape::line(vec![pt(0.46, -0.14), pt(0.72, 0.04), pt(0.46, 0.22)], st_thin));
            painter.add(Shape::line(vec![pt(-0.62, 0.44), pt(0.34, 0.44), pt(0.52, 0.64)], st_thin));
        }
        Icon::CentralField => {
            painter.circle_filled(c, s * 0.20, col);
            painter.circle_stroke(c, s * 0.54, st_thin);
            for k in 0..4 {
                let a = k as f32 * PI * 0.5 + PI * 0.25;
                painter.line_segment(
                    [
                        Pos2::new(c.x + a.cos() * s * 0.84, c.y + a.sin() * s * 0.84),
                        Pos2::new(c.x + a.cos() * s * 0.40, c.y + a.sin() * s * 0.40),
                    ],
                    st_thin,
                );
            }
        }
        Icon::Emitter => {
            painter.add(Shape::closed_line(vec![pt(-0.78, -0.36), pt(-0.08, -0.22), pt(-0.08, 0.22), pt(-0.78, 0.36)], st_thin));
            painter.circle_filled(pt(0.24, 0.0), s * 0.14, col);
            painter.circle_filled(pt(0.64, -0.22), s * 0.13, col);
            painter.circle_filled(pt(0.64, 0.22), s * 0.13, col);
        }
        Icon::GasGrid => {
            for r in -1..=1 {
                for cl in -1..=1 {
                    painter.circle_filled(pt(cl as f32 * 0.48, r as f32 * 0.48), s * 0.14, col);
                }
            }
        }
        Icon::Absorber => {
            painter.rect_stroke(Rect::from_min_max(pt(0.20, -0.74), pt(0.74, 0.74)), Rounding::same(1.5), st);
            painter.line_segment([pt(-0.78, 0.0), pt(0.02, 0.0)], st);
            painter.add(Shape::line(vec![pt(-0.22, -0.24), pt(0.04, 0.0), pt(-0.22, 0.24)], st_thin));
        }
        Icon::Photogate => {
            painter.rect_filled(Rect::from_center_size(pt(0.0, -0.66), Vec2::new(s * 0.64, s * 0.26)), Rounding::same(1.0), col);
            painter.rect_filled(Rect::from_center_size(pt(0.0, 0.66), Vec2::new(s * 0.64, s * 0.26)), Rounding::same(1.0), col);
            painter.line_segment([pt(0.0, -0.50), pt(0.0, 0.50)], st);
            painter.circle_stroke(c, s * 0.28, st_thin);
        }
        Icon::Probe => {
            painter.circle_stroke(c, s * 0.48, st);
            painter.line_segment([pt(-0.82, 0.0), pt(-0.24, 0.0)], st_thin);
            painter.line_segment([pt(0.24, 0.0), pt(0.82, 0.0)], st_thin);
            painter.line_segment([pt(0.0, -0.82), pt(0.0, -0.24)], st_thin);
            painter.line_segment([pt(0.0, 0.24), pt(0.0, 0.82)], st_thin);
            painter.circle_filled(c, s * 0.12, col);
        }
        Icon::Pulley => {
            painter.circle_stroke(pt(0.0, -0.34), s * 0.36, st);
            painter.circle_filled(pt(0.0, -0.34), s * 0.11, col);
            painter.line_segment([pt(-0.36, -0.34), pt(-0.36, 0.68)], st_thin);
            painter.line_segment([pt(0.36, -0.34), pt(0.36, 0.48)], st_thin);
            painter.rect_filled(Rect::from_center_size(pt(-0.36, 0.66), Vec2::splat(s * 0.28)), Rounding::same(1.0), col);
            painter.rect_filled(Rect::from_center_size(pt(0.36, 0.48), Vec2::splat(s * 0.28)), Rounding::same(1.0), col);
        }
        Icon::Weld => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(s * 0.96)), Rounding::same(1.5), st_thin);
            painter.line_segment([pt(-0.58, -0.58), pt(0.58, 0.58)], st);
            painter.line_segment([pt(-0.58, 0.58), pt(0.58, -0.58)], st);
        }
        Icon::Gear => {
            painter.circle_stroke(pt(-0.30, 0.22), s * 0.44, st);
            painter.circle_filled(pt(-0.30, 0.22), s * 0.12, col);
            painter.circle_stroke(pt(0.38, -0.26), s * 0.34, st);
            painter.circle_filled(pt(0.38, -0.26), s * 0.10, col);
        }
        Icon::PhotonBeam => {
            for &y in &[-0.44_f32, 0.0, 0.44] {
                painter.line_segment([pt(-0.78, y), pt(0.68, y)], st_thin);
                painter.add(Shape::line(vec![pt(0.46, y - 0.16), pt(0.72, y), pt(0.46, y + 0.16)], st_thin));
            }
        }
        Icon::Wedge => {
            painter.add(Shape::closed_line(vec![pt(-0.70, 0.58), pt(0.70, 0.58), pt(-0.70, -0.56)], st));
        }
        Icon::ArcTrack => {
            let mut pts = Vec::with_capacity(17);
            for i in 0..=16 {
                let a = (i as f32 / 16.0) * PI;
                pts.push(Pos2::new(c.x + a.cos() * s * 0.70, c.y + a.sin() * s * 0.65 - s * 0.15));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::Conveyor => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.82, -0.34), pt(0.82, 0.34)), Rounding::same(s * 0.34), st);
            painter.circle_filled(pt(-0.46, 0.0), s * 0.13, col);
            painter.circle_filled(pt(0.46, 0.0), s * 0.13, col);
            painter.line_segment([pt(-0.18, -0.60), pt(0.28, -0.60)], st_thin);
            painter.add(Shape::line(vec![pt(0.14, -0.74), pt(0.32, -0.60), pt(0.14, -0.46)], st_thin));
        }
        Icon::EmField => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.74, -0.64), pt(0.74, 0.64)), Rounding::same(2.0), st_thin);
            for &(x, y) in &[(-0.34, -0.26), (0.34, -0.26), (-0.34, 0.26), (0.34, 0.26)] {
                painter.circle_stroke(pt(x, y), s * 0.16, st_thin);
                painter.circle_filled(pt(x, y), s * 0.06, col);
            }
        }
        Icon::RayLight => {
            painter.circle_filled(pt(-0.56, 0.0), s * 0.24, col);
            painter.line_segment([pt(-0.26, 0.0), pt(0.80, 0.0)], st);
            painter.line_segment([pt(-0.28, -0.24), pt(0.68, -0.56)], st_thin);
            painter.line_segment([pt(-0.28, 0.24), pt(0.68, 0.56)], st_thin);
        }
        Icon::PinJoint => {
            painter.circle_stroke(c, s * 0.62, st);
            painter.circle_filled(c, s * 0.22, col);
        }
        Icon::RigidRod => {
            painter.line_segment([pt(-0.62, 0.62), pt(0.62, -0.62)], st);
            painter.circle_filled(pt(-0.62, 0.62), s * 0.20, col);
            painter.circle_filled(pt(0.62, -0.62), s * 0.20, col);
        }
        Icon::Rope => {
            let mut pts = Vec::with_capacity(13);
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = -0.72 + t * 1.44;
                let y = (t * PI * 2.0).sin() * 0.28;
                pts.push(pt(x, y));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::Spring => {
            let pts = vec![
                pt(-0.80, 0.0),
                pt(-0.56, 0.0),
                pt(-0.42, -0.46),
                pt(-0.18, 0.46),
                pt(0.06, -0.46),
                pt(0.30, 0.46),
                pt(0.48, 0.0),
                pt(0.80, 0.0),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icon::Prismatic => {
            painter.line_segment([pt(-0.82, 0.0), pt(0.82, 0.0)], st_thin);
            painter.rect_stroke(Rect::from_min_max(pt(-0.34, -0.36), pt(0.34, 0.36)), Rounding::same(2.0), st);
        }
        Icon::VelocityVec => {
            painter.line_segment([pt(-0.66, 0.52), pt(0.62, -0.52)], st);
            painter.add(Shape::line(vec![pt(0.16, -0.54), pt(0.64, -0.54), pt(0.56, -0.06)], st));
        }
        Icon::ForceBolt => {
            let pts = vec![pt(0.14, -0.78), pt(-0.46, 0.06), pt(0.06, 0.06), pt(-0.16, 0.78), pt(0.48, -0.08), pt(-0.04, -0.08)];
            painter.add(Shape::closed_line(pts, st_thin));
        }

        // Relativity Tools
        Icon::BlackHole => {
            painter.circle_filled(c, s * 0.44, col);
            painter.circle_stroke(c, s * 0.74, st_thin);
        }
        Icon::KerrSpin => {
            painter.circle_filled(c, s * 0.30, col);
            for k in 0..2 {
                let base = k as f32 * PI;
                let mut pts = Vec::with_capacity(14);
                for i in 0..=12 {
                    let u = i as f32 / 12.0;
                    let r = s * (0.42 + u * 0.44);
                    let a = base + u * 2.3;
                    pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
                }
                painter.add(Shape::line(pts, st_thin));
            }
        }
        Icon::StarProbe => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let a = -PI * 0.5 + i as f32 * PI / 5.0;
                let r = if i % 2 == 0 { s * 0.80 } else { s * 0.36 };
                pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            painter.add(Shape::closed_line(pts, st_thin));
        }
        Icon::Starship => {
            let pts = vec![pt(0.76, 0.0), pt(-0.62, -0.54), pt(-0.34, 0.0), pt(-0.62, 0.54)];
            painter.add(Shape::closed_line(pts, st));
        }
        Icon::Electron => {
            painter.circle_stroke(c, s * 0.68, st);
            painter.line_segment([pt(-0.32, 0.0), pt(0.32, 0.0)], st);
        }
        Icon::Clock => {
            painter.circle_stroke(c, s * 0.70, st);
            painter.line_segment([c, pt(0.0, -0.44)], st);
            painter.line_segment([c, pt(0.38, 0.16)], st);
        }
        Icon::Photon => {
            let mut pts = Vec::with_capacity(15);
            for i in 0..=14 {
                let t = i as f32 / 14.0;
                pts.push(pt(-0.78 + t * 1.24, (t * TAU * 1.5).sin() * 0.28));
            }
            painter.add(Shape::line(pts, st_thin));
            painter.add(Shape::line(vec![pt(0.38, -0.28), pt(0.76, 0.0), pt(0.38, 0.28)], st));
        }
        Icon::Galaxy => {
            painter.circle_filled(c, s * 0.18, col);
            for k in 0..3 {
                let base = k as f32 * TAU / 3.0;
                let mut pts = Vec::with_capacity(10);
                for i in 0..=8 {
                    let u = i as f32 / 8.0;
                    let r = s * (0.20 + u * 0.64);
                    let a = base + u * 1.7;
                    pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
                }
                painter.add(Shape::line(pts, st_thin));
            }
        }

        // Quantum Mechanics Tools
        Icon::QuantumWave => {
            // Gaussian-modulated wavepacket ψ(x)
            let mut pts = Vec::with_capacity(25);
            for i in 0..=24 {
                let u = -1.0 + 2.0 * (i as f32 / 24.0);
                let env = (-u * u * 3.2).exp();
                let y = -env * (u * PI * 3.5).cos() * 0.78;
                pts.push(pt(u * 0.84, y));
            }
            painter.add(Shape::line(pts, st));
        }
        Icon::HermiteMode => {
            // 2D Hermite-Gaussian nodal lobes (n_x=1, n_y=0)
            painter.circle_stroke(pt(-0.38, 0.0), s * 0.34, st);
            painter.circle_stroke(pt(0.38, 0.0), s * 0.34, st);
            painter.circle_filled(pt(-0.38, 0.0), s * 0.11, col);
            painter.line_segment([pt(0.0, -0.74), pt(0.0, 0.74)], st_thin);
        }
        Icon::Barrier => {
            painter.rect_stroke(Rect::from_min_max(pt(-0.26, -0.76), pt(0.26, 0.76)), Rounding::same(1.5), st);
            painter.line_segment([pt(-0.24, -0.34), pt(0.24, -0.64)], st_thin);
            painter.line_segment([pt(-0.24, 0.12), pt(0.24, -0.18)], st_thin);
            painter.line_segment([pt(-0.24, 0.58), pt(0.24, 0.28)], st_thin);
        }
        Icon::DoubleSlit => {
            // Vertical barrier wall with 2 crisp open slits
            let w = s * 0.22;
            painter.rect_filled(Rect::from_min_max(pt(-0.14, -0.78), Pos2::new(c.x + w * 0.6, c.y - s * 0.40)), Rounding::same(1.0), col);
            painter.rect_filled(Rect::from_min_max(pt(-0.14, -0.16), Pos2::new(c.x + w * 0.6, c.y + s * 0.16)), Rounding::same(1.0), col);
            painter.rect_filled(Rect::from_min_max(pt(-0.14, 0.40), Pos2::new(c.x + w * 0.6, c.y + s * 0.78)), Rounding::same(1.0), col);
            // Tiny diffracted wave arcs on right
            for &r in &[0.36_f32, 0.66] {
                let mut arc = Vec::with_capacity(9);
                for i in 0..=8 {
                    let a = -0.75 + (i as f32 / 8.0) * 1.5;
                    arc.push(Pos2::new(c.x + s * 0.14 + a.cos() * s * r, c.y + a.sin() * s * r));
                }
                painter.add(Shape::line(arc, st_thin));
            }
        }
        Icon::HarmonicWell => {
            // Smooth parabolic potential V = 1/2 m ω² x² + energy level rung
            let mut pts = Vec::with_capacity(17);
            for i in 0..=16 {
                let u = -1.0 + 2.0 * (i as f32 / 16.0);
                pts.push(pt(u * 0.74, 0.64 - u * u * 1.32));
            }
            painter.add(Shape::line(pts, st));
            painter.line_segment([pt(-0.42, 0.22), pt(0.42, 0.22)], st_thin);
        }
        Icon::DoubleWell => {
            // Symmetric quartic W-shaped double-well potential V = V0((x/a)² - 1)²
            let mut pts = Vec::with_capacity(21);
            for i in 0..=20 {
                let u = -1.25 + 2.5 * (i as f32 / 20.0);
                let v = (u * u - 0.85) * (u * u - 0.85);
                let y = 0.62 - v * 1.15;
                pts.push(pt(u * 0.64, y.clamp(-0.78, 0.70)));
            }
            painter.add(Shape::line(pts, st));
            painter.line_segment([pt(-0.56, 0.34), pt(-0.18, 0.34)], st_thin);
            painter.line_segment([pt(0.18, 0.34), pt(0.56, 0.34)], st_thin);
        }
        Icon::AbSolenoid => {
            // Aharonov-Bohm magnetic flux tube (core + circular phase loop arrow)
            painter.circle_filled(c, s * 0.24, col);
            let mut pts = Vec::with_capacity(19);
            for i in 0..=18 {
                let a = -0.3 + (i as f32 / 18.0) * (TAU * 0.82);
                pts.push(Pos2::new(c.x + a.cos() * s * 0.68, c.y + a.sin() * s * 0.68));
            }
            painter.add(Shape::line(pts, st));
            painter.add(Shape::line(vec![pt(0.48, -0.52), pt(0.72, -0.20), pt(0.36, -0.14)], st_thin));
        }
        Icon::SternGerlach => {
            // Inhomogeneous magnet wedge + spin-up / spin-down diverging beams
            painter.add(Shape::closed_line(vec![pt(-0.76, -0.70), pt(-0.12, -0.70), pt(-0.44, -0.26)], st_thin));
            painter.rect_stroke(Rect::from_min_max(pt(-0.76, 0.34), pt(-0.12, 0.72)), Rounding::same(1.0), st_thin);
            painter.line_segment([pt(-0.78, 0.0), pt(-0.10, 0.0)], st_thin);
            painter.add(Shape::line(vec![pt(-0.10, 0.0), pt(0.76, -0.52)], st));
            painter.add(Shape::line(vec![pt(-0.10, 0.0), pt(0.76, 0.52)], st));
            painter.circle_filled(pt(0.76, -0.52), s * 0.13, col);
            painter.circle_filled(pt(0.76, 0.52), s * 0.13, col);
        }
        Icon::CoulombAtom => {
            painter.circle_filled(c, s * 0.20, col);
            painter.circle_stroke(c, s * 0.48, st_thin);
            painter.circle_stroke(c, s * 0.78, st_thin);
            painter.circle_filled(pt(0.55, -0.55), s * 0.11, col);
        }
        Icon::DetectorScreen => {
            painter.line_segment([pt(-0.34, -0.78), pt(-0.34, 0.78)], st);
            // Interference fringe profile curve sticking out to the right
            let mut pts = Vec::with_capacity(17);
            for i in 0..=16 {
                let u = -1.0 + 2.0 * (i as f32 / 16.0);
                let env = (-u * u * 2.2).exp();
                let peak = env * (0.55 + 0.45 * (u * PI * 3.0).cos());
                pts.push(pt(-0.34 + peak * 0.96, u * 0.76));
            }
            painter.add(Shape::line(pts, st_thin));
        }
        Icon::GroundState => {
            painter.line_segment([pt(-0.70, 0.64), pt(0.70, 0.64)], st);
            painter.line_segment([pt(0.0, -0.72), pt(0.0, 0.34)], st);
            painter.add(Shape::line(vec![pt(-0.30, 0.04), pt(0.0, 0.36), pt(0.30, 0.04)], st));
        }
        Icon::MeasureCollapse => {
            painter.circle_stroke(c, s * 0.56, st);
            painter.circle_filled(c, s * 0.20, col);
            painter.line_segment([pt(-0.82, 0.0), pt(-0.46, 0.0)], st_thin);
            painter.line_segment([pt(0.46, 0.0), pt(0.82, 0.0)], st_thin);
            painter.line_segment([pt(0.0, -0.82), pt(0.0, -0.46)], st_thin);
            painter.line_segment([pt(0.0, 0.46), pt(0.0, 0.82)], st_thin);
        }
    }
    let _ = Vec2::ZERO;
}
