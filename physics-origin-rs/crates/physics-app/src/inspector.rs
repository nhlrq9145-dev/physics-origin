//! Calm Minimalist Smoked-Glass Inspector & Tabular Telemetry Dashboard (100% Engine & Lab Apparatus Authoring).

use crate::classical_view::ClassicalSelection;
use crate::i18n::Lang;
use crate::icons::Icon;
use crate::quantum_view::{QuantumSelection, QuantumVizMode};
use crate::relativity_view::RelSelection;
use crate::theme::{paint_win95_bevel, ThemeChrome, ThemePalette};
use crate::widgets::{
    hairline_sep, icon_button, pill_button, retro95_titlebar, section_caption, sleek_slider,
    sleek_slider_usize, sleek_toggle,
};
use eframe::egui::{self, Color32, Frame, Margin, Pos2, Rect, RichText, Rounding, Stroke, Vec2 as EguiVec2};
use physics_core::constraints::Constraint;
use physics_core::{BodyType, ExternalForce, PhysicsWorld, ShapeKind, Vec2, MATERIALS};
use quantum_core::{BoundaryKind, QuantumWorld};
use relativity_core::RelativisticWorld;

fn metric_cell(ui: &mut egui::Ui, palette: ThemePalette, label: &str, value: String, dot_col: Option<Color32>) {
    let (fill, stroke, lbl_col, val_col) = match palette.chrome {
        ThemeChrome::Retro95 => (
            Color32::from_rgb(0, 24, 0),
            Stroke::NONE,
            Color32::from_rgb(110, 210, 130),
            Color32::from_rgb(0, 255, 102),
        ),
        ThemeChrome::NixieBrass => (
            Color32::from_rgb(11, 6, 4),
            Stroke::new(1.0_f32, palette.hairline_soft),
            palette.text_muted,
            Color32::from_rgb(255, 146, 42),
        ),
        ThemeChrome::ComicCel => (
            dot_col
                .map(|c| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 46))
                .unwrap_or(palette.surface),
            Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)),
            palette.text,
            palette.text,
        ),
        ThemeChrome::CrtScope | ThemeChrome::NervHex => (
            palette.surface,
            Stroke::new(0.8_f32, palette.hairline_soft),
            palette.text_muted,
            dot_col.unwrap_or(palette.accent),
        ),
        ThemeChrome::Modern | ThemeChrome::LiquidGlass => (
            palette.surface,
            Stroke::NONE,
            palette.text_muted,
            palette.text,
        ),
    };

    let resp = Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(palette.card_rounding))
        .inner_margin(Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(c) = dot_col {
                    if palette.chrome != ThemeChrome::Retro95 {
                        let (r, _) = ui.allocate_exact_size(EguiVec2::new(6.0, 6.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 2.6, c);
                    }
                }
                ui.label(RichText::new(label).size(10.5).color(lbl_col));
            });
            ui.add_space(1.0);
            ui.label(RichText::new(value).monospace().strong().size(12.8).color(val_col));
        });

    if palette.chrome == ThemeChrome::Retro95 {
        paint_win95_bevel(ui.painter(), resp.response.rect, false);
    } else if palette.chrome == ThemeChrome::NervHex {
        let r = resp.response.rect;
        ui.painter().rect_filled(
            Rect::from_min_max(r.min, Pos2::new(r.min.x + 3.0, r.max.y)),
            Rounding::ZERO,
            dot_col.unwrap_or(palette.accent),
        );
    }
}

fn scrub_pair(
    ui: &mut egui::Ui,
    label_a: &str,
    a: &mut f64,
    label_b: &str,
    b: &mut f64,
    speed: f64,
    decimals: usize,
    range: Option<std::ops::RangeInclusive<f64>>,
    palette: ThemePalette,
) -> bool {
    let mut ch = false;
    ui.columns(2, |cols| {
        for (idx, (lbl, val)) in [(label_a, a), (label_b, b)].into_iter().enumerate() {
            Frame::none()
                .fill(palette.surface)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(8.0, 3.5))
                .show(&mut cols[idx], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(lbl).size(10.5).color(palette.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut dv = egui::DragValue::new(val).speed(speed).fixed_decimals(decimals);
                            if let Some(ref r) = range {
                                dv = dv.range(r.clone());
                            }
                            ch |= ui.add(dv).changed();
                        });
                    });
                });
        }
    });
    ch
}

pub fn show_classical_inspector(
    ui: &mut egui::Ui,
    world: &mut PhysicsWorld,
    selection: &mut ClassicalSelection,
    palette: ThemePalette,
    lang: Lang,
) -> bool {
    let mut mutated = false;
    retro95_titlebar(ui, lang.pick("参数与守恒遥测", "Inspector & Telemetry"), palette);
    egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
        // ==================== 1. SELECTED OBJECT ====================
        match *selection {
            ClassicalSelection::Body(bid) => {
                let mut delete_me = false;
                if let Some(b) = world.get_body_mut_by_id(bid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut b.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除 (Del)", "Delete (Del)"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        if pill_button(ui, None, lang.pick("动态刚体", "Dynamic"), b.body_type == BodyType::Dynamic, None, palette).clicked() {
                            b.body_type = BodyType::Dynamic;
                            b.rebuild_geometry();
                            mutated = true;
                        }
                        if pill_button(ui, None, lang.pick("静态固定", "Static"), b.body_type == BodyType::Static, None, palette).clicked() {
                            b.body_type = BodyType::Static;
                            b.vx = 0.0;
                            b.vy = 0.0;
                            b.omega = 0.0;
                            b.rebuild_geometry();
                            mutated = true;
                        }
                    });
                    ui.add_space(5.0);

                    if scrub_pair(ui, "X", &mut b.x, "Y", &mut b.y, 0.05, 3, None, palette) {
                        b.update_world_transform();
                        mutated = true;
                    }
                    ui.add_space(3.0);
                    if b.body_type == BodyType::Dynamic {
                        if scrub_pair(ui, "vx", &mut b.vx, "vy", &mut b.vy, 0.1, 3, None, palette) {
                            mutated = true;
                        }
                        ui.add_space(3.0);
                    }
                    if scrub_pair(ui, "m", &mut b.mass, "ω", &mut b.omega, 0.1, 2, None, palette) {
                        b.mass = b.mass.max(0.01);
                        b.custom_mass = true;
                        b.update_mass_properties();
                        mutated = true;
                    }
                    ui.add_space(3.0);

                    match b.shape {
                        ShapeKind::Box | ShapeKind::Conveyor | ShapeKind::Wedge => {
                            let min_w = if b.shape == ShapeKind::Conveyor { 1.0 } else { 0.08 };
                            let min_h = if b.shape == ShapeKind::Conveyor { 0.36 } else { 0.08 };
                            if scrub_pair(ui, "W", &mut b.width, "H", &mut b.height, 0.05, 2, Some(min_w..=40.0), palette) {
                                b.width = b.width.max(min_w);
                                b.height = b.height.max(min_h);
                                b.rebuild_geometry();
                                mutated = true;
                            }
                            if b.shape == ShapeKind::Wedge {
                                ui.add_space(2.0);
                                if sleek_toggle(ui, lang.pick("水平镜像斜面", "Flip Wedge X"), &mut b.flip_x, palette) {
                                    b.rebuild_geometry();
                                    mutated = true;
                                }
                            }
                        }
                        ShapeKind::Circle | ShapeKind::Particle => {
                            if sleek_slider(ui, lang.pick("半径 R", "Radius R"), &mut b.radius, 0.08..=6.0, "m", 2, palette) {
                                b.rebuild_geometry();
                                mutated = true;
                            }
                            if b.shape == ShapeKind::Circle {
                                if sleek_toggle(ui, lang.pick("空心圆环 (I=mR²)", "Hollow Ring (I=mR²)"), &mut b.hollow, palette) {
                                    b.rebuild_geometry();
                                    mutated = true;
                                }
                            }
                        }
                        ShapeKind::Arc => {
                            let mut geom_ch = false;
                            geom_ch |= scrub_pair(ui, "R", &mut b.radius, lang.pick("壁厚", "Thick"), &mut b.wall_thickness, 0.04, 2, Some(0.06..=15.0), palette);
                            let mut start_deg = b.arc_start.to_degrees();
                            let mut sweep_deg = b.arc_sweep.to_degrees();
                            if scrub_pair(ui, lang.pick("起角°", "Start°"), &mut start_deg, lang.pick("张角°", "Sweep°"), &mut sweep_deg, 1.0, 1, Some(-360.0..=360.0), palette) {
                                b.arc_start = start_deg.to_radians();
                                b.arc_sweep = sweep_deg.clamp(12.0, 360.0).to_radians();
                                geom_ch = true;
                            }
                            if geom_ch {
                                b.rebuild_geometry();
                                mutated = true;
                            }
                        }
                        ShapeKind::Polygon => {
                            let mut geom_ch = false;
                            geom_ch |= sleek_slider_usize(ui, lang.pick("正多边形边数", "Polygon Sides"), &mut b.sides, 3..=12, "", palette);
                            geom_ch |= sleek_slider(ui, lang.pick("外接半径 R", "Radius R"), &mut b.radius, 0.15..=6.0, "m", 2, palette);
                            if geom_ch {
                                b.raw_poly = None;
                                b.rebuild_geometry();
                                mutated = true;
                            }
                        }
                    }

                    let mut ang_deg = b.angle.to_degrees();
                    if sleek_slider(ui, lang.pick("旋转倾角 θ", "Angle θ"), &mut ang_deg, -180.0..=180.0, "°", 1, palette) {
                        b.angle = ang_deg.to_radians();
                        b.update_world_transform();
                        mutated = true;
                    }

                    if b.shape == ShapeKind::Conveyor {
                        mutated |= sleek_slider(ui, lang.pick("带速 v_belt", "Belt Speed"), &mut b.belt_speed, -15.0..=15.0, "m/s", 2, palette);
                        mutated |= sleek_slider(ui, lang.pick("带加速度 a", "Belt Accel"), &mut b.belt_accel, -10.0..=10.0, "m/s²", 2, palette);
                    }

                    ui.add_space(3.0);
                    mutated |= sleek_slider(ui, lang.pick("恢复系数 e", "Restitution e"), &mut b.restitution, 0.0..=1.0, "", 2, palette);
                    mutated |= scrub_pair(ui, "μs", &mut b.mu_static, "μk", &mut b.mu_dynamic, 0.02, 2, Some(0.0..=2.0), palette);
                    ui.add_space(3.0);
                    mutated |= sleek_slider(ui, lang.pick("电荷 q", "Charge q"), &mut b.charge, -20.0..=20.0, "C", 2, palette);

                    if b.shape != ShapeKind::Particle {
                        if sleek_toggle(ui, lang.pick("锁定旋转 (I=∞)", "Lock Rotation"), &mut b.lock_rotation, palette) {
                            if b.lock_rotation {
                                b.omega = 0.0;
                            }
                            b.update_mass_properties();
                            mutated = true;
                        }
                    }
                    mutated |= sleek_toggle(ui, lang.pick("碰撞固接 (完全非弹性)", "Stick on Hit"), &mut b.stick_on_hit, palette);

                    if b.body_type == BodyType::Static {
                        mutated |= sleek_toggle(ui, lang.pick("恒温热源壁面 (Thermostat)", "Thermostat Wall"), &mut b.thermostat_enabled, palette);
                        if b.thermostat_enabled {
                            mutated |= sleek_slider(ui, lang.pick("壁面目标动能 kT", "Target Temp kT"), &mut b.thermostat_temp, 0.1..=25.0, "J", 2, palette);
                        }
                    }

                    ui.add_space(4.0);
                    egui::ComboBox::from_id_salt("cl_mat_combo_v4")
                        .width(ui.available_width())
                        .selected_text(format!("{} · {}", lang.pick("材质", "Material"), b.material))
                        .show_ui(ui, |ui| {
                            for m in MATERIALS {
                                if ui.selectable_label(b.material == m.id, lang.pick(m.zh_name, m.en_name)).clicked() {
                                    b.apply_material_preset(m.id);
                                    mutated = true;
                                }
                            }
                        });

                    // External Forces Management List
                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(
                        RichText::new(format!("{} ({})", lang.pick("施加外力列表", "External Forces"), b.forces.len()))
                            .size(11.0)
                            .color(palette.text_secondary),
                    )
                    .id_salt(("cl_forces_list", bid))
                    .default_open(!b.forces.is_empty())
                    .show(ui, |ui| {
                        let mut remove_idx: Option<usize> = None;
                        for (idx, f) in b.forces.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("F{} {}", idx + 1, f.name)).size(10.8).color(palette.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if icon_button(ui, Icon::Trash, 20.0, false, lang.pick("移除外力", "Remove"), palette).clicked() {
                                        remove_idx = Some(idx);
                                    }
                                });
                            });
                            mutated |= scrub_pair(ui, "Fx", &mut f.fx, "Fy", &mut f.fy, 0.2, 2, None, palette);
                            let mut is_sin = f.waveform == "sine";
                            if sleek_toggle(ui, lang.pick("正弦周期力", "Sine Waveform"), &mut is_sin, palette) {
                                f.waveform = if is_sin { "sine".into() } else { "constant".into() };
                                mutated = true;
                            }
                            if is_sin {
                                mutated |= sleek_slider(ui, lang.pick("频率 f", "Freq"), &mut f.freq, 0.1..=10.0, "Hz", 2, palette);
                            }
                            mutated |= sleek_slider(ui, lang.pick("持续时长 (0=永久)", "Duration (0=inf)"), &mut f.duration, 0.0..=20.0, "s", 2, palette);
                            ui.add_space(3.0);
                        }
                        if let Some(rm) = remove_idx {
                            b.forces.remove(rm);
                            mutated = true;
                        }
                        if pill_button(ui, Some(Icon::Plus), lang.pick("添加恒定/周期外力", "Add External Force"), false, None, palette).clicked() {
                            let next_fid = b.forces.iter().map(|f| f.id).max().unwrap_or(0) + 1;
                            b.forces.push(ExternalForce {
                                id: next_fid,
                                name: format!("外力_{next_fid}"),
                                fx: 10.0,
                                fy: 0.0,
                                ..Default::default()
                            });
                            mutated = true;
                        }
                        mutated |= sleek_slider(ui, lang.pick("外力矩 τ", "Torque τ"), &mut b.applied_torque, -40.0..=40.0, "N·m", 2, palette);
                    });

                    // Contextual collapsible Optics / Wave / Conductor / Aerodynamics modules
                    ui.add_space(3.0);
                    egui::CollapsingHeader::new(
                        RichText::new(lang.pick("光学 / 波动 / 导体 / 气动扩展", "Optics / Wave / EM / Aero"))
                            .size(11.0)
                            .color(palette.text_secondary),
                    )
                    .id_salt(("cl_adv_body", bid))
                    .default_open(b.optical_mode != "none" || b.wave_emitter || b.is_conductor || b.magnus_coeff != 0.0 || b.quad_drag > 0.0)
                    .show(ui, |ui| {
                        let cur_opt = match b.optical_mode.as_str() {
                            "glass" => lang.pick("光学玻璃介质", "Optical Glass"),
                            "mirror" => lang.pick("全反射镜面", "Mirror Surface"),
                            _ => lang.pick("普通力学刚体", "Standard Rigid Body"),
                        };
                        egui::ComboBox::from_id_salt(("cl_opt_mode", bid))
                            .width(ui.available_width())
                            .selected_text(cur_opt)
                            .show_ui(ui, |ui| {
                                for (k, zh, en) in [
                                    ("none", "普通力学刚体", "Standard Rigid Body"),
                                    ("glass", "光学玻璃介质", "Optical Glass"),
                                    ("mirror", "全反射镜面", "Mirror Surface"),
                                ] {
                                    if ui.selectable_label(b.optical_mode == k, lang.pick(zh, en)).clicked() {
                                        b.optical_mode = k.to_string();
                                        mutated = true;
                                    }
                                }
                            });
                        if b.optical_mode == "glass" {
                            mutated |= sleek_slider(ui, lang.pick("折射率 n", "Index n"), &mut b.refractive_index, 1.05..=2.6, "", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("色散系数", "Dispersion"), &mut b.dispersion, 0.0..=0.15, "", 3, palette);
                            let cur_lens = match b.lens_type.as_str() {
                                "biconvex" => lang.pick("双凸透镜", "Biconvex Lens"),
                                "planoconvex" => lang.pick("平凸透镜", "Planoconvex Lens"),
                                "biconcave" => lang.pick("双凹透镜", "Biconcave Lens"),
                                _ => lang.pick("平面棱镜/砖块", "Flat Prism/Block"),
                            };
                            egui::ComboBox::from_id_salt(("cl_lens_mode", bid))
                                .width(ui.available_width())
                                .selected_text(cur_lens)
                                .show_ui(ui, |ui| {
                                    for (k, zh, en) in [
                                        ("none", "平面棱镜/砖块", "Flat Prism/Block"),
                                        ("biconvex", "双凸透镜", "Biconvex Lens"),
                                        ("planoconvex", "平凸透镜", "Planoconvex Lens"),
                                        ("biconcave", "双凹透镜", "Biconcave Lens"),
                                    ] {
                                        if ui.selectable_label(b.lens_type == k, lang.pick(zh, en)).clicked() {
                                            b.lens_type = k.to_string();
                                            mutated = true;
                                        }
                                    }
                                });
                            if b.lens_type != "none" {
                                mutated |= sleek_slider(ui, lang.pick("曲率半径 R_L", "Lens R"), &mut b.lens_radius, 0.8..=8.0, "m", 2, palette);
                            }
                        }

                        ui.add_space(3.0);
                        mutated |= sleek_toggle(ui, lang.pick("启用波源发射器", "Wave Emitter"), &mut b.wave_emitter, palette);
                        if b.wave_emitter {
                            mutated |= sleek_slider(ui, lang.pick("波速 c_w", "Wave Speed"), &mut b.wave_speed, 0.5..=12.0, "m/s", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("频率 f", "Frequency"), &mut b.wave_freq, 0.2..=10.0, "Hz", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("初相位 φ₀", "Phase φ₀"), &mut b.wave_phase_deg, 0.0..=360.0, "°", 0, palette);
                        }

                        ui.add_space(3.0);
                        mutated |= sleek_toggle(ui, lang.pick("电磁感应导体棒", "EM Conductor Rod"), &mut b.is_conductor, palette);
                        if b.is_conductor {
                            mutated |= sleek_slider(ui, lang.pick("切割长度 L", "Rod Length L"), &mut b.conductor_length, 0.2..=8.0, "m", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("回路电阻 R", "Resistance R"), &mut b.resistance, 0.05..=20.0, "Ω", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("串联电容 C", "Capacitor C"), &mut b.capacitor_c, 0.0..=5.0, "F", 2, palette);
                            if b.capacitor_c > 0.0 {
                                if sleek_slider(ui, lang.pick("初始电压 U₀", "Init Voltage"), &mut b.capacitor_voltage, -20.0..=20.0, "V", 2, palette) {
                                    b.cap_u = b.capacitor_voltage;
                                    mutated = true;
                                }
                            }
                        }

                        ui.add_space(3.0);
                        mutated |= sleek_slider(ui, lang.pick("马格努斯升力系数", "Magnus Lift"), &mut b.magnus_coeff, -2.0..=2.0, "", 2, palette);
                        mutated |= sleek_slider(ui, lang.pick("二次风阻 c_d", "Quad Air Drag"), &mut b.quad_drag, 0.0..=2.0, "", 3, palette);
                    });
                }
                if delete_me {
                    world.remove_body(bid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Field(fid) => {
                let mut delete_me = false;
                if let Some(fz) = world.fields.iter_mut().find(|f| f.id == fid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut fz.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, None, lang.pick("矩形场区", "Rect"), fz.shape != "circle", None, palette).clicked() {
                            fz.shape = "rect".into();
                            mutated = true;
                        }
                        if pill_button(ui, None, lang.pick("圆形场区", "Circle"), fz.shape == "circle", None, palette).clicked() {
                            fz.shape = "circle".into();
                            mutated = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut fz.x, "Y", &mut fz.y, 0.05, 2, None, palette);
                    ui.add_space(3.0);
                    if fz.shape == "circle" {
                        mutated |= sleek_slider(ui, lang.pick("场半径 R", "Radius R"), &mut fz.radius, 0.4..=14.0, "m", 2, palette);
                    } else {
                        mutated |= scrub_pair(ui, "W", &mut fz.width, "H", &mut fz.height, 0.08, 2, Some(0.4..=30.0), palette);
                        let mut deg = fz.angle.to_degrees();
                        if sleek_slider(ui, lang.pick("场区倾角", "Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                            fz.angle = deg.to_radians();
                            mutated = true;
                        }
                    }
                    mutated |= sleek_slider(ui, "B_z", &mut fz.bz, -10.0..=10.0, "T", 2, palette);
                    mutated |= scrub_pair(ui, "∇Bx", &mut fz.grad_bx, "∇By", &mut fz.grad_by, 0.05, 2, Some(-5.0..=5.0), palette);
                    ui.add_space(2.0);
                    mutated |= sleek_slider(ui, "E_x", &mut fz.ex, -25.0..=25.0, "V/m", 1, palette);
                    mutated |= sleek_slider(ui, "E_y", &mut fz.ey, -25.0..=25.0, "V/m", 1, palette);
                    let mut is_ac = fz.waveform == "sine";
                    if sleek_toggle(ui, lang.pick("交变正弦调制 (AC)", "Alternating Sine (AC)"), &mut is_ac, palette) {
                        fz.waveform = if is_ac { "sine".into() } else { "constant".into() };
                        mutated = true;
                    }
                    if is_ac {
                        mutated |= sleek_slider(ui, lang.pick("交变频率 f", "AC Freq"), &mut fz.freq, 0.1..=10.0, "Hz", 2, palette);
                    }

                    ui.add_space(3.0);
                    section_caption(ui, lang.pick("风场 / 局部阻尼 / 中心力场", "WIND / VISCOUS / CENTRAL"), palette);
                    mutated |= scrub_pair(ui, "Wx", &mut fz.wind_vx, "Wy", &mut fz.wind_vy, 0.1, 2, Some(-30.0..=30.0), palette);
                    ui.add_space(2.0);
                    mutated |= sleek_slider(ui, lang.pick("气动风阻 k_w", "Wind Drag"), &mut fz.wind_drag, 0.0..=5.0, "", 2, palette);
                    mutated |= sleek_slider(ui, lang.pick("局部粘滞阻尼", "Local Damping"), &mut fz.local_damping, 0.0..=8.0, "", 2, palette);

                    let cur_law = match fz.central_law.as_str() {
                        "inv_sq" => lang.pick("反平方中心力 (1/r²)", "Inverse-Square (1/r²)"),
                        "harmonic" => lang.pick("各向同性谐振势 (kr)", "Harmonic Well (kr)"),
                        _ => lang.pick("关闭中心力场", "No Central Force"),
                    };
                    egui::ComboBox::from_id_salt(("cl_central_law", fid))
                        .width(ui.available_width())
                        .selected_text(cur_law)
                        .show_ui(ui, |ui| {
                            for (k, zh, en) in [
                                ("none", "关闭中心力场", "No Central Force"),
                                ("inv_sq", "反平方中心力 (1/r²)", "Inverse-Square (1/r²)"),
                                ("harmonic", "各向同性谐振势 (kr)", "Harmonic Well (kr)"),
                            ] {
                                if ui.selectable_label(fz.central_law == k, lang.pick(zh, en)).clicked() {
                                    fz.central_law = k.to_string();
                                    if k != "none" && fz.central_strength == 0.0 {
                                        fz.central_strength = -12.0;
                                    }
                                    mutated = true;
                                }
                            }
                        });
                    if fz.central_law != "none" {
                        mutated |= sleek_slider(ui, lang.pick("强度 k (负=吸引)", "Strength k (<0 attract)"), &mut fz.central_strength, -60.0..=60.0, "", 1, palette);
                    }
                }
                if delete_me {
                    world.remove_field(fid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::RaySource(rid) => {
                let mut delete_me = false;
                if let Some(rs) = world.ray_sources.iter_mut().find(|r| r.id == rid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut rs.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut rs.x, "Y", &mut rs.y, 0.05, 2, None, palette);
                    ui.add_space(3.0);
                    let mut deg = rs.angle.to_degrees();
                    if sleek_slider(ui, lang.pick("入射角", "Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                        rs.angle = deg.to_radians();
                        mutated = true;
                    }
                    let cur_rmode = match rs.mode.as_str() {
                        "single" => lang.pick("单束激光", "Single Beam"),
                        "fan" => lang.pick("扇形点光源", "Point Fan"),
                        "white" => lang.pick("七色白光 (色散)", "White Light (7λ)"),
                        _ => lang.pick("平行光束", "Parallel Beams"),
                    };
                    egui::ComboBox::from_id_salt(("cl_ray_mode", rid))
                        .width(ui.available_width())
                        .selected_text(cur_rmode)
                        .show_ui(ui, |ui| {
                            for (k, zh, en) in [
                                ("single", "单束激光", "Single Beam"),
                                ("parallel", "平行光束", "Parallel Beams"),
                                ("fan", "扇形点光源", "Point Fan"),
                                ("white", "七色白光 (色散)", "White Light (7λ)"),
                            ] {
                                if ui.selectable_label(rs.mode == k, lang.pick(zh, en)).clicked() {
                                    rs.mode = k.to_string();
                                    mutated = true;
                                }
                            }
                        });
                    if rs.mode != "white" {
                        mutated |= sleek_slider(ui, lang.pick("波长 λ", "Wavelength"), &mut rs.wavelength_nm, 380.0..=720.0, "nm", 0, palette);
                    }
                    if rs.mode == "parallel" || rs.mode == "fan" {
                        mutated |= sleek_slider_usize(ui, lang.pick("光束条数", "Ray Count"), &mut rs.ray_count, 1..=11, "", palette);
                        mutated |= sleek_slider(ui, lang.pick("光束展宽", "Spread"), &mut rs.spread, 0.1..=4.0, "", 2, palette);
                    }
                }
                if delete_me {
                    world.remove_ray_source(rid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Emitter(eid) => {
                let mut delete_me = false;
                if let Some(em) = world.emitters.iter_mut().find(|e| e.id == eid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut em.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut em.x, "Y", &mut em.y, 0.05, 2, None, palette);
                    ui.add_space(3.0);
                    let mut deg = em.angle.to_degrees();
                    if sleek_slider(ui, lang.pick("发射角 θ", "Aim Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                        em.angle = deg.to_radians();
                        mutated = true;
                    }
                    mutated |= sleek_slider(ui, lang.pick("出射速率 v₀", "Speed v₀"), &mut em.speed, 0.2..=25.0, "m/s", 2, palette);
                    mutated |= sleek_slider(ui, lang.pick("发射频率", "Rate Hz"), &mut em.rate_hz, 0.2..=20.0, "Hz", 1, palette);
                    mutated |= sleek_slider(ui, lang.pick("发散张角", "Spread"), &mut em.spread_deg, 0.0..=120.0, "°", 0, palette);
                    mutated |= scrub_pair(ui, "m", &mut em.mass, "R", &mut em.radius, 0.05, 2, Some(0.08..=5.0), palette);
                    ui.add_space(2.0);
                    mutated |= sleek_slider(ui, lang.pick("粒子电荷 q", "Charge q"), &mut em.charge, -10.0..=10.0, "C", 2, palette);
                    mutated |= sleek_slider_usize(ui, lang.pick("发射上限", "Max Count"), &mut em.max_spawned, 1..=120, "", palette);
                    egui::ComboBox::from_id_salt(("cl_em_shape", eid))
                        .width(ui.available_width())
                        .selected_text(format!("{} · {}", lang.pick("发射形状", "Shape"), em.shape))
                        .show_ui(ui, |ui| {
                            for (k, zh, en) in [
                                ("circle", "刚体圆球", "Circle"),
                                ("particle", "理想质点", "Particle"),
                                ("box", "刚体方盒", "Box"),
                            ] {
                                if ui.selectable_label(em.shape == k, lang.pick(zh, en)).clicked() {
                                    em.shape = k.to_string();
                                    mutated = true;
                                }
                            }
                        });
                    ui.add_space(3.0);
                    metric_cell(ui, palette, lang.pick("已发射计数", "Spawned"), format!("{} / {}", em.spawned_count, em.max_spawned), Some(palette.accent));
                }
                if delete_me {
                    world.remove_emitter(eid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Absorber(aid) => {
                let mut delete_me = false;
                if let Some(ab) = world.absorbers.iter_mut().find(|a| a.id == aid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut ab.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut ab.x, "Y", &mut ab.y, 0.05, 2, None, palette);
                    ui.add_space(3.0);
                    mutated |= scrub_pair(ui, "W", &mut ab.width, "H", &mut ab.height, 0.05, 2, Some(0.15..=20.0), palette);
                    let mut deg = ab.angle.to_degrees();
                    if sleek_slider(ui, lang.pick("倾角 θ", "Angle θ"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                        ab.angle = deg.to_radians();
                        mutated = true;
                    }
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("吸收计数", "Count"), format!("{}", ab.absorbed_count), Some(palette.danger));
                        metric_cell(&mut cols[1], palette, lang.pick("吸收动能", "Energy"), format!("{:.2} J", ab.absorbed_energy), Some(palette.accent_secondary));
                    });
                }
                if delete_me {
                    world.remove_absorber(aid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Photogate(pid) => {
                let mut delete_me = false;
                if let Some(pg) = world.photogates.iter_mut().find(|p| p.id == pid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut pg.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut pg.x, "Y", &mut pg.y, 0.05, 2, None, palette);
                    ui.add_space(3.0);
                    mutated |= sleek_slider(ui, lang.pick("光门长度 L", "Gate Length"), &mut pg.length, 0.4..=12.0, "m", 2, palette);
                    let mut deg = pg.angle.to_degrees();
                    if sleek_slider(ui, lang.pick("光门倾角", "Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                        pg.angle = deg.to_radians();
                        mutated = true;
                    }
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("瞬时速率", "Speed v"), format!("{:.3} m/s", pg.last_speed), Some(palette.success));
                        metric_cell(&mut cols[1], palette, lang.pick("触发次数", "Triggers"), format!("{}", pg.trigger_count), Some(palette.accent));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("通过时刻 t", "Last t"), format!("{:.4} s", pg.last_time), Some(palette.accent_secondary));
                        metric_cell(&mut cols[1], palette, lang.pick("间隔 Δt", "Interval Δt"), format!("{:.4} s", pg.last_dt), Some(palette.accent));
                    });
                }
                if delete_me {
                    world.remove_photogate(pid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Probe(pid) => {
                let mut delete_me = false;
                let sample_pos = world.probes.iter().find(|p| p.id == pid).map(|p| (p.x, p.y));
                let reading = sample_pos.map(|(x, y)| world.sample_probe(x, y)).unwrap_or_default();
                if let Some(pr) = world.probes.iter_mut().find(|p| p.id == pid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut pr.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut pr.x, "Y", &mut pr.y, 0.05, 2, None, palette);
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, "B_z", format!("{:+.3} T", reading.bz), Some(palette.accent));
                        metric_cell(&mut cols[1], palette, "|E|", format!("{:.2} V/m", reading.ex.hypot(reading.ey)), Some(palette.accent_secondary));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("风速 |W|", "Wind |W|"), format!("{:.2} m/s", reading.wind_vx.hypot(reading.wind_vy)), Some(palette.success));
                        metric_cell(&mut cols[1], palette, lang.pick("加速度 |a|", "Accel |a|"), format!("{:.2} m/s²", reading.accel_x.hypot(reading.accel_y)), Some(palette.danger));
                    });
                }
                if delete_me {
                    world.remove_probe(pid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::Constraint(cid) => {
                let mut delete_me = false;
                if let Some(c) = world.constraints.iter_mut().find(|c| c.id() == cid) {
                    let c_title = c.name().to_string();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(c_title).strong().size(12.5).color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                                delete_me = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    match c {
                        Constraint::Pin(p) => {
                            mutated |= sleek_toggle(ui, lang.pick("启用定速马达", "Enable Motor"), &mut p.motor_enabled, palette);
                            if p.motor_enabled {
                                mutated |= sleek_slider(ui, lang.pick("马达转速 ω", "Motor ω"), &mut p.motor_speed, -15.0..=15.0, "rad/s", 2, palette);
                                mutated |= sleek_slider(ui, lang.pick("最大扭矩", "Max Torque"), &mut p.max_motor_torque, 1.0..=400.0, "N·m", 0, palette);
                            }
                            mutated |= sleek_slider(ui, lang.pick("扭簧刚度 κ", "Torsion κ"), &mut p.torsion_stiffness, 0.0..=100.0, "", 1, palette);
                            mutated |= sleek_slider(ui, lang.pick("扭转阻尼", "Torsion Damp"), &mut p.torsion_damping, 0.0..=15.0, "", 2, palette);
                        }
                        Constraint::Rod(d) => {
                            mutated |= sleek_slider(ui, lang.pick("杆/绳长度 L", "Length L"), &mut d.length, 0.1..=20.0, "m", 2, palette);
                            mutated |= sleek_toggle(ui, lang.pick("仅受拉 (单向轻绳)", "Tension-Only Rope"), &mut d.rope_only, palette);
                            metric_cell(ui, palette, lang.pick("实时张力 T", "Live Tension T"), format!("{:+.2} N", d.tension_force), Some(palette.accent_secondary));
                        }
                        Constraint::Spring(s) => {
                            mutated |= sleek_slider(ui, lang.pick("原长 L₀", "Rest Length"), &mut s.rest_length, 0.05..=20.0, "m", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("劲度系数 k", "Stiffness k"), &mut s.stiffness, 0.5..=500.0, "N/m", 1, palette);
                            mutated |= sleek_slider(ui, lang.pick("弹簧阻尼 c", "Damping c"), &mut s.damping, 0.0..=20.0, "", 2, palette);
                        }
                        Constraint::Prismatic(pr) => {
                            mutated |= sleek_slider(ui, lang.pick("导轨长度", "Guide Len"), &mut pr.guide_length, 1.0..=30.0, "m", 1, palette);
                            let mut deg = pr.local_axis_a.y.atan2(pr.local_axis_a.x).to_degrees();
                            if sleek_slider(ui, lang.pick("导轨方向角", "Axis Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                                let rad = deg.to_radians();
                                pr.local_axis_a = Vec2::new(rad.cos(), rad.sin());
                                mutated = true;
                            }
                            mutated |= sleek_toggle(ui, lang.pick("直线马达驱动", "Linear Motor"), &mut pr.motor_enabled, palette);
                            if pr.motor_enabled {
                                mutated |= sleek_slider(ui, lang.pick("驱动速率", "Motor Speed"), &mut pr.motor_speed, -15.0..=15.0, "m/s", 2, palette);
                            }
                        }
                        Constraint::Pulley(pu) => {
                            mutated |= sleek_slider(ui, lang.pick("绳总长 L", "Total Len"), &mut pu.total_length, 0.5..=40.0, "m", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("传动比 ratio", "Pulley Ratio"), &mut pu.ratio, 0.25..=4.0, "", 2, palette);
                            mutated |= scrub_pair(ui, "Ax", &mut pu.pulley_a.x, "Ay", &mut pu.pulley_a.y, 0.05, 2, None, palette);
                            ui.add_space(2.0);
                            mutated |= scrub_pair(ui, "Bx", &mut pu.pulley_b.x, "By", &mut pu.pulley_b.y, 0.05, 2, None, palette);
                            ui.add_space(3.0);
                            metric_cell(ui, palette, lang.pick("滑轮绳张力 T", "Rope Tension"), format!("{:.2} N", pu.tension), Some(palette.accent_secondary));
                        }
                        Constraint::Weld(w) => {
                            mutated |= sleek_slider(ui, lang.pick("断裂阈值 (0=不破)", "Break Force (0=inf)"), &mut w.break_force, 0.0..=500.0, "N", 0, palette);
                        }
                        Constraint::Gear(g) => {
                            mutated |= sleek_slider(ui, lang.pick("齿轮传动比", "Gear Ratio"), &mut g.ratio, -6.0..=6.0, "", 2, palette);
                        }
                    }
                }
                if delete_me {
                    world.remove_constraint(cid);
                    *selection = ClassicalSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            ClassicalSelection::None => {}
        }

        // ==================== 2. ENVIRONMENT & SOLVER ====================
        section_caption(ui, lang.pick("物理环境与求解器", "ENVIRONMENT & SOLVER"), palette);
        mutated |= sleek_slider(ui, lang.pick("重力 g_y", "Gravity g_y"), &mut world.gravity_y, -25.0..=25.0, "m/s²", 2, palette);
        mutated |= sleek_slider(ui, lang.pick("水平重力 g_x", "Gravity g_x"), &mut world.gravity_x, -25.0..=25.0, "m/s²", 2, palette);
        mutated |= sleek_slider(ui, lang.pick("空气阻尼", "Air Drag"), &mut world.linear_drag, 0.0..=2.0, "", 2, palette);
        mutated |= sleek_slider(ui, lang.pick("旋转参考系 Ω", "Frame Ω"), &mut world.frame_omega, -5.0..=5.0, "rad/s", 2, palette);
        mutated |= sleek_slider(ui, lang.pick("全局磁场 B_z", "Global B_z"), &mut world.magnetic_bz, -8.0..=8.0, "T", 2, palette);
        mutated |= scrub_pair(ui, "Ex", &mut world.electric_x, "Ey", &mut world.electric_y, 0.1, 2, Some(-25.0..=25.0), palette);
        ui.add_space(4.0);
        mutated |= sleek_toggle(ui, lang.pick("N 体万有引力", "N-Body Gravity"), &mut world.n_body_gravity, palette);
        if world.n_body_gravity {
            mutated |= sleek_slider(ui, lang.pick("引力常数 G", "Gravity G"), &mut world.g_const, 0.5..=40.0, "", 1, palette);
        }
        mutated |= sleek_toggle(ui, lang.pick("库仑静电力", "Coulomb Electrostatics"), &mut world.coulomb_enabled, palette);
        mutated |= sleek_toggle(ui, lang.pick("Lennard-Jones 分子势", "Lennard-Jones 12-6"), &mut world.lj_enabled, palette);
        if world.lj_enabled {
            mutated |= sleek_slider(ui, "LJ ε", &mut world.lj_epsilon, 0.1..=8.0, "", 2, palette);
            mutated |= sleek_slider(ui, "LJ σ", &mut world.lj_sigma, 0.15..=1.5, "m", 2, palette);
        }
        mutated |= sleek_toggle(ui, lang.pick("阿基米德静水浮力", "Archimedes Buoyancy"), &mut world.buoyancy_enabled, palette);
        if world.buoyancy_enabled {
            mutated |= sleek_slider(ui, lang.pick("液面高度 y", "Fluid Level y"), &mut world.fluid_level_y, -6.0..=10.0, "m", 2, palette);
            mutated |= sleek_slider(ui, lang.pick("流体密度 ρ", "Fluid Density"), &mut world.fluid_density, 1.0..=40.0, "", 1, palette);
            mutated |= sleek_slider(ui, lang.pick("流体阻尼", "Fluid Drag"), &mut world.fluid_drag, 0.0..=5.0, "", 2, palette);
        }
        mutated |= sleek_toggle(ui, lang.pick("自动 4 阶 Yoshida 辛积分", "Auto 4th-Order Yoshida"), &mut world.yoshida_enabled, palette);
        ui.add_space(3.0);
        sleek_slider_usize(ui, lang.pick("子步精度", "Substeps / Frame"), &mut world.substeps, 60..=480, "", palette);

        hairline_sep(ui, palette);

        // ==================== 3. LIVE CONSERVATION TELEMETRY ====================
        section_caption(ui, lang.pick("实时守恒遥测", "CONSERVATION TELEMETRY"), palette);
        let e = world.compute_energies();
        let m = world.compute_momentum();
        let de = (e.total - world.initial_energy).abs();

        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("动能 Ek", "Kinetic"), format!("{:.4} J", e.ek), Some(palette.accent));
            metric_cell(&mut cols[1], palette, lang.pick("势能 Ep+Es", "Potential"), format!("{:.4} J", e.ep + e.es), Some(palette.success));
        });
        ui.add_space(5.0);
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("总能量 E", "Total E"), format!("{:.4} J", e.total), Some(palette.accent_secondary));
            metric_cell(&mut cols[1], palette, lang.pick("热耗散 Q", "Thermal Q"), format!("{:.4} J", e.thermal), Some(palette.danger));
        });

        let th = world.compute_thermal_stats();
        if th.count >= 2 {
            ui.add_space(5.0);
            ui.columns(2, |cols| {
                metric_cell(&mut cols[0], palette, lang.pick("分子均动能", "Mean <Ek>"), format!("{:.3} J", th.mean_ek), Some(palette.accent));
                metric_cell(&mut cols[1], palette, lang.pick("方均根速率", "v_rms"), format!("{:.2} m/s", th.rms_speed), Some(palette.success));
            });
        }
        ui.add_space(6.0);

        let prec_dot = if de < 1e-5 {
            palette.success
        } else if de < 0.05 {
            if palette.chrome == ThemeChrome::ComicCel {
                Color32::from_rgb(180, 83, 9)
            } else {
                palette.accent_secondary
            }
        } else {
            palette.danger
        };
        let (de_fill, de_stroke, de_lbl_col) = match palette.chrome {
            ThemeChrome::Retro95 => (
                Color32::from_rgb(0, 24, 0),
                Stroke::NONE,
                Color32::from_rgb(110, 210, 130),
            ),
            ThemeChrome::NixieBrass => (
                Color32::from_rgb(11, 6, 4),
                Stroke::new(1.0_f32, palette.hairline_soft),
                palette.text_muted,
            ),
            ThemeChrome::ComicCel => (
                Color32::from_rgb(255, 214, 10),
                Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)),
                Color32::from_rgb(17, 17, 17),
            ),
            ThemeChrome::CrtScope | ThemeChrome::NervHex => (
                palette.surface,
                Stroke::new(0.8_f32, palette.hairline_soft),
                palette.text_muted,
            ),
            ThemeChrome::Modern | ThemeChrome::LiquidGlass => (
                palette.surface,
                Stroke::NONE,
                palette.text_muted,
            ),
        };
        let de_resp = Frame::none()
            .fill(de_fill)
            .stroke(de_stroke)
            .rounding(Rounding::same(palette.card_rounding))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(EguiVec2::new(6.0, 6.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 2.8, prec_dot);
                    ui.label(RichText::new(lang.pick("能量守恒偏差 ΔE", "Energy Drift ΔE")).size(10.8).color(de_lbl_col));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let val_c = if palette.chrome == ThemeChrome::Retro95 {
                            Color32::from_rgb(0, 255, 102)
                        } else if palette.chrome == ThemeChrome::ComicCel {
                            Color32::from_rgb(17, 17, 17)
                        } else {
                            prec_dot
                        };
                        ui.label(RichText::new(format!("{de:.2e} J")).monospace().strong().size(11.5).color(val_c));
                    });
                });
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!("P ({:+.2}, {:+.2})   Lz {:+.3}", m.px, m.py, m.lz))
                        .monospace()
                        .size(10.5)
                        .color(de_lbl_col),
                );
            });
        if palette.chrome == ThemeChrome::Retro95 {
            paint_win95_bevel(ui.painter(), de_resp.response.rect, false);
        }

        if *selection == ClassicalSelection::None {
            ui.add_space(8.0);
            ui.label(
                RichText::new(lang.pick("提示：Ctrl+D 复制 · Ctrl+Z 撤销 · G 网格吸附 · Ctrl+S 保存", "Tip: Ctrl+D Duplicate · Ctrl+Z Undo · G Snap · Ctrl+S Save"))
                    .size(10.5)
                    .color(palette.text_muted),
            );
        }
    });
    mutated
}

pub fn show_relativity_inspector(
    ui: &mut egui::Ui,
    world: &mut RelativisticWorld,
    selection: &mut RelSelection,
    palette: ThemePalette,
    lang: Lang,
) -> bool {
    let mut mutated = false;
    retro95_titlebar(ui, lang.pick("参数与守恒遥测", "Inspector & Telemetry"), palette);
    egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
        // ==================== 1. SELECTED RELATIVISTIC OBJECT ====================
        match *selection {
            RelSelection::Body(bid) => {
                let mut need_sync = false;
                let mut need_sync_all = false;
                let mut delete_me = false;
                let c_val = world.c;
                let g_val = world.g_const;
                let scale_a = world.scale_factor_a;
                if let Some(b) = world.get_body_mut_by_id(bid) {
                    let is_bh = b.role == "black_hole";
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut b.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除 (Del)", "Delete (Del)"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);

                    if b.role != "galaxy" {
                        ui.horizontal(|ui| {
                            if pill_button(ui, None, lang.pick("自由运动", "Movable"), !b.fixed, None, palette).clicked() {
                                b.fixed = false;
                                need_sync = true;
                                if is_bh {
                                    need_sync_all = true;
                                }
                                mutated = true;
                            }
                            if pill_button(ui, None, lang.pick("空间固定", "Fixed"), b.fixed, None, palette).clicked() {
                                b.fixed = true;
                                b.vx = 0.0;
                                b.vy = 0.0;
                                b.ux = 0.0;
                                b.uy = 0.0;
                                need_sync = true;
                                if is_bh {
                                    need_sync_all = true;
                                }
                                mutated = true;
                            }
                        });
                        ui.add_space(4.0);
                    }

                    if scrub_pair(ui, "X", &mut b.x, "Y", &mut b.y, 0.05, 3, None, palette) {
                        if b.role == "galaxy" && scale_a > 0.0 {
                            b.comoving_x = b.x / scale_a;
                            b.comoving_y = b.y / scale_a;
                        }
                        need_sync = true;
                        if is_bh {
                            need_sync_all = true;
                        }
                        mutated = true;
                    }
                    if !b.fixed && b.role != "galaxy" {
                        ui.add_space(3.0);
                        if scrub_pair(ui, "vx", &mut b.vx, "vy", &mut b.vy, 0.01, 4, Some(-0.999..=0.999), palette) {
                            need_sync = true;
                            mutated = true;
                        }
                    }
                    ui.add_space(4.0);
                    if sleek_slider(ui, lang.pick("静质量 m₀", "Rest Mass m₀"), &mut b.rest_mass, 0.05..=12.0, "", 2, palette) {
                        if is_bh {
                            b.r_s = (2.0 * g_val * b.rest_mass / (c_val * c_val)).max(0.1);
                            b.radius = b.r_s;
                            need_sync_all = true;
                        }
                        need_sync = true;
                        mutated = true;
                    }
                    if is_bh {
                        if sleek_slider(ui, "r_s = 2GM/c²", &mut b.r_s, 0.2..=12.0, "", 2, palette) {
                            b.radius = b.r_s;
                            b.rest_mass = (b.r_s * c_val * c_val / (2.0 * g_val)).max(0.05);
                            need_sync = true;
                            need_sync_all = true;
                            mutated = true;
                        }
                        if sleek_slider(ui, lang.pick("克尔自旋 a*", "Kerr Spin a*"), &mut b.spin_a, -0.995..=0.995, "", 3, palette) {
                            need_sync = true;
                            need_sync_all = true;
                            mutated = true;
                        }
                    }
                    if b.can_apply_force() {
                        ui.add_space(3.0);
                        mutated |= scrub_pair(ui, "Fx", &mut b.force_x, "Fy", &mut b.force_y, 0.05, 3, None, palette);
                        ui.add_space(3.0);
                        mutated |= sleek_slider(ui, lang.pick("固有加速度 α", "Proper Accel α"), &mut b.proper_accel, -5.0..=5.0, "", 2, palette);
                        if b.proper_accel.abs() > 1e-4 {
                            let mut pdeg = b.proper_accel_dir[1].atan2(b.proper_accel_dir[0]).to_degrees();
                            if sleek_slider(ui, lang.pick("推力方向角", "Thrust Angle"), &mut pdeg, -180.0..=180.0, "°", 1, palette) {
                                let rad = pdeg.to_radians();
                                b.proper_accel_dir = [rad.cos(), rad.sin()];
                                mutated = true;
                            }
                        }
                        mutated |= sleek_slider(ui, lang.pick("电荷 q", "Charge q"), &mut b.charge, -10.0..=10.0, "", 2, palette);

                        ui.add_space(3.0);
                        egui::CollapsingHeader::new(
                            RichText::new(lang.pick("高级相对论扩展 (碰撞/弹簧/彭罗斯)", "Advanced SR/GR Extras"))
                                .size(10.8)
                                .color(palette.text_secondary),
                        )
                        .id_salt(("rel_sr_extras", bid))
                        .default_open(b.collision_mode != "none" || b.spring_k > 0.0 || b.decay_tau0 > 0.0 || b.turnaround_dist > 0.0 || b.penrose_split_r > 0.0)
                        .show(ui, |ui| {
                            egui::ComboBox::from_id_salt(("rel_col_mode", bid))
                                .width(ui.available_width())
                                .selected_text(format!("{} · {}", lang.pick("碰撞", "Collision"), b.collision_mode))
                                .show_ui(ui, |ui| {
                                    for (k, zh, en) in [
                                        ("none", "无碰撞", "None"),
                                        ("elastic", "相对论弹性碰撞", "Relativistic Elastic"),
                                        ("inelastic", "质能融合碰撞", "Relativistic Inelastic"),
                                    ] {
                                        if ui.selectable_label(b.collision_mode == k, lang.pick(zh, en)).clicked() {
                                            b.collision_mode = k.to_string();
                                            mutated = true;
                                        }
                                    }
                                });
                            mutated |= sleek_slider(ui, lang.pick("弹簧系数 k", "Spring k"), &mut b.spring_k, 0.0..=5.0, "", 2, palette);
                            if b.spring_k > 0.0 {
                                mutated |= scrub_pair(ui, "Ax", &mut b.spring_ax, "Ay", &mut b.spring_ay, 0.05, 2, None, palette);
                            }
                            mutated |= sleek_slider(ui, lang.pick("固有寿命 τ₀", "Decay τ₀"), &mut b.decay_tau0, 0.0..=20.0, "", 2, palette);
                            mutated |= sleek_slider(ui, lang.pick("折返距离 D", "Turnaround D"), &mut b.turnaround_dist, 0.0..=30.0, "", 1, palette);
                            mutated |= sleek_slider(ui, lang.pick("彭罗斯分裂半径 r", "Penrose Split r"), &mut b.penrose_split_r, 0.0..=4.0, "", 2, palette);
                            mutated |= sleek_toggle(ui, lang.pick("牛顿对照参照物", "Newtonian Reference"), &mut b.newtonian_only, palette);
                        });
                    }

                    ui.add_space(5.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, "β = v/c", format!("{:.4} c", b.speed() / c_val), Some(Color32::from_rgb(56, 189, 248)));
                        metric_cell(&mut cols[1], palette, "Lorentz γ", format!("{:.4}", b.gamma), Some(palette.accent));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("固有时 τ", "Proper τ"), format!("{:.3}", b.proper_time), Some(palette.success));
                        metric_cell(&mut cols[1], palette, lang.pick("红移 z", "Redshift z"), format!("{:+.3}", b.redshift_z), Some(palette.accent_secondary));
                    });
                }
                if delete_me {
                    world.remove_body(bid);
                    *selection = RelSelection::None;
                    mutated = true;
                    return;
                }
                if need_sync_all {
                    world.sync_gr_state_from_cartesian(None);
                } else if need_sync {
                    world.sync_gr_state_from_cartesian(Some(bid));
                }
                hairline_sep(ui, palette);
            }
            RelSelection::Photon(pid) => {
                let mut delete_me = false;
                let mut need_sync = false;
                if let Some(ph) = world.get_photon_mut_by_id(pid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut ph.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    if scrub_pair(ui, "X", &mut ph.x, "Y", &mut ph.y, 0.05, 3, None, palette) {
                        need_sync = true;
                        mutated = true;
                    }
                    ui.add_space(3.0);
                    let mut deg = ph.ky.atan2(ph.kx).to_degrees();
                    if sleek_slider(ui, lang.pick("发射方向角 θ", "Direction θ"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                        let rad = deg.to_radians();
                        ph.kx = rad.cos();
                        ph.ky = rad.sin();
                        need_sync = true;
                        mutated = true;
                    }
                    if sleek_slider(ui, lang.pick("发射波长 λ₀", "Wavelength λ₀"), &mut ph.wavelength_nm, 380.0..=720.0, "nm", 0, palette) {
                        ph.obs_wavelength_nm = ph.wavelength_nm;
                        need_sync = true;
                        mutated = true;
                    }
                    mutated |= sleek_slider(ui, lang.pick("光子能量 E_γ", "Energy E_γ"), &mut ph.energy, 0.01..=5.0, "", 2, palette);
                    mutated |= sleek_slider(ui, lang.pick("康普顿预设散射角", "Compton Angle"), &mut ph.compton_scatter_deg, -180.0..=180.0, "°", 0, palette);
                    mutated |= sleek_toggle(ui, lang.pick("平直时空对照光线", "Flat-Space Reference"), &mut ph.flat_reference, palette);

                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, "λ₀ → λ", format!("{:.0}→{:.0}nm", ph.wavelength_nm, ph.obs_wavelength_nm), Some(palette.accent));
                        metric_cell(&mut cols[1], palette, "E_γ", format!("{:.5}", ph.energy), Some(palette.accent_secondary));
                    });
                }
                if delete_me {
                    world.remove_photon(pid);
                    *selection = RelSelection::None;
                    mutated = true;
                    return;
                }
                if need_sync {
                    world.sync_photon_gr_state(pid);
                }
                hairline_sep(ui, palette);
            }
            RelSelection::Field(fid) => {
                let mut delete_me = false;
                if let Some(fz) = world.fields.iter_mut().find(|f| f.id == fid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut fz.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, None, lang.pick("矩形场区", "Rect"), fz.shape != "circle", None, palette).clicked() {
                            fz.shape = "rect".into();
                            mutated = true;
                        }
                        if pill_button(ui, None, lang.pick("圆形场区", "Circle"), fz.shape == "circle", None, palette).clicked() {
                            fz.shape = "circle".into();
                            mutated = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut fz.x, "Y", &mut fz.y, 0.08, 2, None, palette);
                    ui.add_space(3.0);
                    if fz.shape == "circle" {
                        mutated |= sleek_slider(ui, lang.pick("半径 R", "Radius R"), &mut fz.radius, 0.5..=20.0, "", 2, palette);
                    } else {
                        mutated |= scrub_pair(ui, "W", &mut fz.width, "H", &mut fz.height, 0.1, 2, Some(0.5..=40.0), palette);
                        let mut deg = fz.angle.to_degrees();
                        if sleek_slider(ui, lang.pick("场区倾角", "Angle"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                            fz.angle = deg.to_radians();
                            mutated = true;
                        }
                    }
                    mutated |= sleek_slider(ui, "B_z", &mut fz.bz, -8.0..=8.0, "", 2, palette);
                    mutated |= sleek_slider(ui, "E_x", &mut fz.ex, -8.0..=8.0, "", 2, palette);
                    mutated |= sleek_slider(ui, "E_y", &mut fz.ey, -8.0..=8.0, "", 2, palette);
                }
                if delete_me {
                    world.remove_field(fid);
                    *selection = RelSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            RelSelection::Probe(pid) => {
                let mut delete_me = false;
                let pos = world.probes.iter().find(|p| p.id == pid).map(|p| (p.x, p.y));
                let rd = pos.map(|(x, y)| world.sample_rel_probe(x, y)).unwrap_or_default();
                if let Some(pr) = world.probes.iter_mut().find(|p| p.id == pid) {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut pr.name)
                                .desired_width(ui.available_width() - 32.0),
                        );
                        if resp.changed() {
                            mutated = true;
                        }
                        if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除", "Delete"), palette).clicked() {
                            delete_me = true;
                        }
                    });
                    ui.add_space(4.0);
                    mutated |= scrub_pair(ui, "X", &mut pr.x, "Y", &mut pr.y, 0.08, 2, None, palette);
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("钟速因子 α", "Lapse α"), format!("{:.4}", rd.lapse), Some(palette.accent));
                        metric_cell(&mut cols[1], palette, lang.pick("引力红移 z", "Redshift z"), if rd.inside_horizon { "∞".into() } else { format!("{:+.4}", rd.redshift_z) }, Some(palette.accent_secondary));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, "ω_ZAMO", format!("{:+.4}", rd.frame_drag_omega), Some(palette.success));
                        metric_cell(&mut cols[1], palette, "β_circ", format!("{:.4} c", rd.circ_beta), Some(Color32::from_rgb(56, 189, 248)));
                    });
                }
                if delete_me {
                    world.remove_probe(pid);
                    *selection = RelSelection::None;
                    mutated = true;
                    return;
                }
                hairline_sep(ui, palette);
            }
            RelSelection::None => {}
        }

        // ==================== 2. SPACETIME & COSMOLOGY CONTROLS ====================
        section_caption(ui, lang.pick("时空背景与物理机制", "SPACETIME & REGIME"), palette);

        let cur_mode_label = match world.physics_mode.as_str() {
            "auto" => lang.pick("自动识别 (推荐)", "Auto-Detect (Recommended)"),
            "sr_kinematics" => lang.pick("狭义相对论 (SR)", "Special Relativity (SR)"),
            "gr_schwarzschild" => lang.pick("史瓦西弯曲时空 (GR)", "Schwarzschild GR"),
            "gr_kerr" => lang.pick("克尔自旋黑洞 (Kerr)", "Kerr Spinning BH"),
            "gr_binary_gw" => lang.pick("双黑洞 2.5PN 引力波", "Binary BH 2.5PN GW"),
            "cosmology_flrw" => lang.pick("FLRW 宇宙学膨胀", "FLRW Cosmology"),
            other => other,
        };
        let mut mode_changed = false;
        egui::ComboBox::from_id_salt("rel_physics_mode_combo")
            .width(ui.available_width())
            .selected_text(cur_mode_label)
            .show_ui(ui, |ui| {
                for (k, zh, en) in [
                    ("auto", "自动识别 (推荐)", "Auto-Detect (Recommended)"),
                    ("sr_kinematics", "狭义相对论 (SR)", "Special Relativity (SR)"),
                    ("gr_schwarzschild", "史瓦西弯曲时空 (GR)", "Schwarzschild GR"),
                    ("gr_kerr", "克尔自旋黑洞 (Kerr)", "Kerr Spinning BH"),
                    ("gr_binary_gw", "双黑洞 2.5PN 引力波", "Binary BH 2.5PN GW"),
                    ("cosmology_flrw", "FLRW 宇宙学膨胀", "FLRW Cosmology"),
                ] {
                    if ui.selectable_label(world.physics_mode == k, lang.pick(zh, en)).clicked() {
                        world.physics_mode = k.to_string();
                        mode_changed = true;
                        mutated = true;
                    }
                }
            });
        if mode_changed {
            if world.effective_physics_mode() == "cosmology_flrw" {
                world.sync_cosmology(None);
            } else {
                world.sync_gr_state_from_cartesian(None);
            }
        }
        ui.add_space(4.0);

        sleek_slider(ui, lang.pick("时间流速倍率", "Time Scale"), &mut world.time_scale, 0.2..=120.0, "×", 1, palette);

        let mode = world.effective_physics_mode().to_string();
        if mode == "gr_binary_gw" {
            sleek_slider(ui, lang.pick("2.5PN 引力波倍率", "2.5PN GW Strength"), &mut world.gw_strength, 0.0..=5.0, "×", 2, palette);
        }
        if world.binary_pair_indices().is_some() {
            ui.add_space(4.0);
            if pill_button(
                ui,
                Some(Icon::CosmosOrbit),
                lang.pick("设为精确圆轨道双黑洞", "Set Circular Binary"),
                false,
                None,
                palette,
            )
            .clicked()
            {
                world.set_circular_binary();
                mutated = true;
            }
        }
        if mode == "sr_kinematics" {
            mutated |= sleek_slider(ui, "B_z", &mut world.magnetic_bz, -5.0..=5.0, "", 2, palette);
            mutated |= sleek_slider(ui, "E_x", &mut world.electric_x, -5.0..=5.0, "", 2, palette);
            mutated |= sleek_slider(ui, "E_y", &mut world.electric_y, -5.0..=5.0, "", 2, palette);
        }
        if mode == "cosmology_flrw" {
            let mut ch = false;
            ch |= sleek_slider(ui, lang.pick("初尺度因子 a₀", "Init Scale a₀"), &mut world.scale_factor_a, 0.1..=2.0, "", 2, palette);
            ch |= sleek_slider(ui, "Ω_m", &mut world.omega_m, 0.0..=3.0, "", 2, palette);
            ch |= sleek_slider(ui, "Ω_Λ", &mut world.omega_lambda, 0.0..=1.5, "", 2, palette);
            ch |= sleek_slider(ui, "H₀", &mut world.hubble_h0, 0.01..=0.4, "", 3, palette);
            if ch {
                world.sync_cosmology(None);
                mutated = true;
            }
        }

        hairline_sep(ui, palette);

        // ==================== 3. LIVE RELATIVISTIC INVARIANTS ====================
        section_caption(ui, lang.pick("相对论实时不变量", "RELATIVISTIC INVARIANTS"), palette);
        let tel = world.compute_rel_telemetry(match *selection {
            RelSelection::Body(id) => Some(id),
            _ => None,
        });
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("坐标时 t", "Coord t"), format!("{:.2} {}", world.time, world.time_unit), Some(Color32::from_rgb(56, 189, 248)));
            metric_cell(&mut cols[1], palette, lang.pick("总能量 E", "Total E"), format!("{:.5}", tel.total_e), Some(palette.accent));
        });
        ui.add_space(5.0);
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, "γ_max", format!("{:.4}", tel.max_gamma), Some(palette.accent_secondary));
            metric_cell(&mut cols[1], palette, "β_max", format!("{:.4} c", tel.max_beta), Some(palette.success));
        });

        if mode == "cosmology_flrw" {
            ui.add_space(5.0);
            ui.columns(2, |cols| {
                metric_cell(&mut cols[0], palette, "a(t)", format!("{:.4}", tel.scale_a), Some(Color32::from_rgb(56, 189, 248)));
                metric_cell(&mut cols[1], palette, "H / q", format!("{:+.3} / {:+.2}", tel.hubble_h, tel.decel_q), Some(palette.danger));
            });
        } else if mode == "gr_binary_gw" {
            ui.add_space(5.0);
            ui.columns(2, |cols| {
                metric_cell(&mut cols[0], palette, "h_+ strain", format!("{:+.4}", tel.gw_strain), Some(palette.accent));
                metric_cell(&mut cols[1], palette, "f_GW / e", format!("{:.4} / {:.2}", tel.gw_freq, tel.gw_ecc), Some(palette.accent_secondary));
            });
        }

        if *selection == RelSelection::None {
            ui.add_space(8.0);
            ui.label(
                RichText::new(lang.pick("提示：Ctrl+D 复制 · Ctrl+Z 撤销 · G 网格吸附 · Ctrl+S 保存", "Tip: Ctrl+D Duplicate · Ctrl+Z Undo · G Snap · Ctrl+S Save"))
                    .size(10.5)
                    .color(palette.text_muted),
            );
        }
    });
    mutated
}

pub fn show_quantum_inspector(
    ui: &mut egui::Ui,
    world: &mut QuantumWorld,
    selection: &mut QuantumSelection,
    viz_mode: &mut QuantumVizMode,
    show_current_field: &mut bool,
    measure_seed: &mut u64,
    running: bool,
    palette: ThemePalette,
    lang: Lang,
) -> bool {
    let mut mutated = false;
    retro95_titlebar(ui, lang.pick("量子力学波函数检查器", "Quantum Wavefunction Inspector"), palette);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        Frame::none()
            .inner_margin(Margin { left: 0.0, right: 10.0, top: 0.0, bottom: 2.0 })
            .show(ui, |ui| {
        // ==================== 0. SCENE OUTLINER (1-CLICK SELECT & DELETE ANY ELEMENT!) ====================
        let total_objs = world.packets.len() + world.potentials.len() + world.detectors.len() + world.probes.len();
        if total_objs > 0 || world.has_state {
            ui.horizontal(|ui| {
                section_caption(
                    ui,
                    &format!("{} ({total_objs})", lang.pick("场景元件清单", "SCENE OBJECTS")),
                    palette,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(
                        ui,
                        Icon::Trash,
                        22.0,
                        false,
                        lang.pick("清空全部量子元件与波函数", "Clear All Quantum Elements"),
                        palette,
                    )
                    .clicked()
                    {
                        world.clear();
                        *selection = QuantumSelection::None;
                        mutated = true;
                    }
                    if world.has_state
                        && pill_button(
                            ui,
                            None,
                            lang.pick("清波函数", "Clear ψ"),
                            false,
                            Some(palette.danger),
                            palette,
                        )
                        .on_hover_text(lang.pick("仅清空当前波函数 ψ(x,y)，保留所有势场和探测屏", "Clear live ψ(x,y) while keeping potentials & detectors"))
                        .clicked()
                    {
                        world.clear_wavefunction();
                        mutated = true;
                    }
                });
            });

            let mut del_target: Option<QuantumSelection> = None;
            let mut del_psi_only = false;

            let mut render_row = |ui: &mut egui::Ui, sel_item: QuantumSelection, tag: &str, tag_col: Color32, label: &str| {
                let is_sel = *selection == sel_item;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let w = (ui.available_width() - 26.0).max(110.0);
                    let (r, resp) = ui.allocate_exact_size(EguiVec2::new(w, 24.0), egui::Sense::click());
                    let fill = if is_sel {
                        Color32::from_rgba_unmultiplied(
                            palette.accent.r(),
                            palette.accent.g(),
                            palette.accent.b(),
                            if palette.dark { 42 } else { 28 },
                        )
                    } else if resp.hovered() {
                        palette.surface_hover
                    } else {
                        palette.surface
                    };
                    let p = ui.painter();
                    p.rect_filled(r, Rounding::same(palette.control_rounding), fill);
                    let tr = Rect::from_min_size(Pos2::new(r.min.x + 4.0, r.center().y - 7.5), EguiVec2::new(30.0, 15.0));
                    p.rect_filled(
                        tr,
                        Rounding::same(3.5),
                        Color32::from_rgba_unmultiplied(tag_col.r(), tag_col.g(), tag_col.b(), if palette.dark { 42 } else { 26 }),
                    );
                    p.text(tr.center(), egui::Align2::CENTER_CENTER, tag, egui::FontId::proportional(9.2), tag_col);
                    p.text(
                        Pos2::new(tr.max.x + 5.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(11.0),
                        if is_sel { palette.text } else { palette.text_secondary },
                    );
                    if resp.clicked() {
                        *selection = sel_item;
                    }
                    if icon_button(ui, Icon::Trash, 22.0, false, lang.pick("删除此元件", "Delete"), palette).clicked() {
                        del_target = Some(sel_item);
                    }
                });
            };

            let pkt_list: Vec<(u64, String)> = world.packets.iter().map(|p| (p.id, p.name.clone())).collect();
            let pot_list: Vec<(u64, String)> = world.potentials.iter().map(|p| (p.id, p.name.clone())).collect();
            let det_list: Vec<(u64, String)> = world.detectors.iter().map(|d| (d.id, d.name.clone())).collect();
            let prb_list: Vec<(u64, String)> = world.probes.iter().map(|p| (p.id, p.name.clone())).collect();

            for (id, name) in &pkt_list {
                render_row(ui, QuantumSelection::Packet(*id), lang.pick("波包", "PKT"), palette.accent, name);
            }
            for (id, name) in &pot_list {
                render_row(ui, QuantumSelection::Potential(*id), lang.pick("势场", "POT"), palette.accent_secondary, name);
            }
            for (id, name) in &det_list {
                render_row(ui, QuantumSelection::Detector(*id), lang.pick("屏", "DET"), Color32::from_rgb(45, 212, 191), name);
            }
            for (id, name) in &prb_list {
                render_row(ui, QuantumSelection::Probe(*id), lang.pick("探针", "PRB"), Color32::from_rgb(250, 204, 21), name);
            }
            if world.has_state && world.packets.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(lang.pick("• 本征态 / 残留波函数 ψ(x,y)", "• Live Eigenstate / ψ(x,y)")).size(10.8).color(palette.text_secondary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Trash, 22.0, false, lang.pick("清空波函数 ψ", "Clear ψ"), palette).clicked() {
                            del_psi_only = true;
                        }
                    });
                });
            }

            if del_psi_only {
                world.clear_wavefunction();
                mutated = true;
            }
            if let Some(target) = del_target {
                match target {
                    QuantumSelection::Packet(id) => world.remove_packet(id),
                    QuantumSelection::Potential(id) => world.remove_potential(id),
                    QuantumSelection::Detector(id) => world.remove_detector(id),
                    QuantumSelection::Probe(id) => world.remove_probe(id),
                    QuantumSelection::None => {}
                }
                if *selection == target {
                    *selection = QuantumSelection::None;
                }
                mutated = true;
            }
            hairline_sep(ui, palette);
        }

        // ==================== 1. SELECTED QUANTUM ELEMENT ====================
        match *selection {
            QuantumSelection::Packet(id) => {
                if let Some(idx) = world.packets.iter().position(|p| p.id == id) {
                    ui.horizontal(|ui| {
                        section_caption(ui, lang.pick("量子波包源", "WAVE PACKET SOURCE"), palette);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除波包", "Delete Packet"), palette).clicked() {
                                world.remove_packet(id);
                                *selection = QuantumSelection::None;
                                mutated = true;
                            }
                        });
                    });
                    if *selection == QuantumSelection::None {
                        return;
                    }

                    let mut rebuilt = false;
                    {
                        let pk = &mut world.packets[idx];
                        ui.text_edit_singleline(&mut pk.name);
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if pill_button(ui, None, lang.pick("高斯波包", "Gaussian"), pk.kind == "gaussian", None, palette).clicked() {
                                pk.kind = "gaussian".to_string();
                                rebuilt = true;
                            }
                            if pill_button(ui, None, lang.pick("厄米本征态", "Hermite"), pk.kind == "hermite", Some(palette.accent_secondary), palette).clicked() {
                                pk.kind = "hermite".to_string();
                                rebuilt = true;
                            }
                        });
                        ui.add_space(4.0);
                        let half = world.half_extent - 0.5;
                        rebuilt |= sleek_slider(ui, "X₀", &mut pk.x, -half..=half, "", 2, palette);
                        rebuilt |= sleek_slider(ui, "Y₀", &mut pk.y, -half..=half, "", 2, palette);
                        rebuilt |= sleek_slider(ui, "波矢 k_x", &mut pk.kx, -14.0..=14.0, "", 2, palette);
                        rebuilt |= sleek_slider(ui, "波矢 k_y", &mut pk.ky, -14.0..=14.0, "", 2, palette);
                        let kmag = pk.kx.hypot(pk.ky);
                        if kmag > 0.05 {
                            let lam = std::f64::consts::TAU / kmag;
                            let e_k = 0.5 * (world.hbar * kmag).powi(2) / world.mass.max(1e-6);
                            ui.label(
                                RichText::new(format!("λ_dB = {lam:.2}  ·  E_k ≈ {e_k:.2}"))
                                    .monospace()
                                    .size(10.5)
                                    .color(palette.accent),
                            );
                        }
                        if pk.kind == "hermite" {
                            rebuilt |= sleek_slider_usize(ui, lang.pick("量子数 n_x", "Mode n_x"), &mut pk.nx, 0..=6, "", palette);
                            rebuilt |= sleek_slider_usize(ui, lang.pick("量子数 n_y", "Mode n_y"), &mut pk.ny, 0..=6, "", palette);
                            rebuilt |= sleek_slider(ui, "参考频率 ω", &mut pk.omega_ref, 0.2..=3.0, "", 2, palette);
                        } else {
                            rebuilt |= sleek_slider(ui, "波包宽 σ_x", &mut pk.sigma_x, 0.35..=4.0, "", 2, palette);
                            rebuilt |= sleek_slider(ui, "波包宽 σ_y", &mut pk.sigma_y, 0.35..=4.0, "", 2, palette);
                        }
                        rebuilt |= sleek_slider(ui, lang.pick("相对振幅 A", "Amplitude A"), &mut pk.amplitude, 0.1..=3.0, "", 2, palette);
                        rebuilt |= sleek_slider(ui, lang.pick("初相位 φ", "Phase φ"), &mut pk.phase_deg, -180.0..=180.0, "°", 0, palette);
                        // Spin-1/2 Bloch Sphere state selector
                        rebuilt |= sleek_slider(ui, lang.pick("自旋极角 θ", "Spin θ"), &mut pk.spin_theta_deg, 0.0..=180.0, "°", 0, palette);
                        rebuilt |= sleek_slider(ui, lang.pick("自旋方位角 φ_s", "Spin φ"), &mut pk.spin_phi_deg, -180.0..=180.0, "°", 0, palette);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            if pill_button(ui, None, "|↑>", pk.spin_theta_deg < 5.0, None, palette).clicked() {
                                pk.spin_theta_deg = 0.0;
                                rebuilt = true;
                            }
                            if pill_button(ui, None, "|→> (↑+↓)", (pk.spin_theta_deg - 90.0).abs() < 5.0, Some(palette.accent_secondary), palette).clicked() {
                                pk.spin_theta_deg = 90.0;
                                pk.spin_phi_deg = 0.0;
                                rebuilt = true;
                            }
                            if pill_button(ui, None, "|↓>", pk.spin_theta_deg > 175.0, Some(palette.danger), palette).clicked() {
                                pk.spin_theta_deg = 180.0;
                                rebuilt = true;
                            }
                        });
                        rebuilt |= sleek_toggle(ui, lang.pick("启用波包源", "Enabled"), &mut pk.enabled, palette);
                    }
                    if rebuilt {
                        if !running {
                            world.rebuild_from_sources();
                        }
                        mutated = true;
                    }
                    hairline_sep(ui, palette);
                } else {
                    *selection = QuantumSelection::None;
                }
            }
            QuantumSelection::Potential(id) => {
                if let Some(idx) = world.potentials.iter().position(|p| p.id == id) {
                    ui.horizontal(|ui| {
                        section_caption(ui, lang.pick("势能结构 V(x,y)", "POTENTIAL LANDSCAPE"), palette);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除势能", "Delete Potential"), palette).clicked() {
                                world.remove_potential(id);
                                *selection = QuantumSelection::None;
                                mutated = true;
                            }
                        });
                    });
                    if *selection == QuantumSelection::None {
                        return;
                    }

                    let mut ch = false;
                    {
                        let pot = &mut world.potentials[idx];
                        ui.text_edit_singleline(&mut pot.name);
                        ui.add_space(4.0);
                        let kind_label = match pot.kind.as_str() {
                            "barrier" => lang.pick("矩形势垒 / 势阱", "Rectangular Barrier"),
                            "slit_wall" => lang.pick("多缝衍射挡板", "Multi-Slit Aperture"),
                            "harmonic_well" => lang.pick("二维谐振子势阱", "2D Harmonic Well"),
                            "double_well" => lang.pick("对称双势阱 (隧穿分裂)", "Symmetric Double Well"),
                            "ab_solenoid" => lang.pick("AB 磁通螺线管", "Aharonov-Bohm Solenoid"),
                            "stern_gerlach" => lang.pick("施特恩-格拉赫梯度磁体", "Stern-Gerlach Magnet"),
                            "coulomb" => lang.pick("库仑原子核势", "Coulomb Atom Well"),
                            "circular_well" => lang.pick("圆形量子点阱", "Circular Quantum Dot"),
                            "linear_slope" => lang.pick("匀强力场斜坡", "Linear Slope Field"),
                            "lattice" => lang.pick("二维周期晶格", "Periodic Lattice"),
                            other => other,
                        };
                        egui::ComboBox::from_id_salt("q_pot_kind_combo")
                            .width(ui.available_width())
                            .selected_text(kind_label)
                            .show_ui(ui, |ui| {
                                for (k, zh, en) in [
                                    ("barrier", "矩形势垒 / 势阱", "Rectangular Barrier"),
                                    ("slit_wall", "多缝衍射挡板", "Multi-Slit Aperture"),
                                    ("harmonic_well", "二维谐振子势阱", "2D Harmonic Well"),
                                    ("double_well", "对称双势阱 (隧穿分裂)", "Symmetric Double Well"),
                                    ("ab_solenoid", "AB 磁通螺线管", "Aharonov-Bohm Solenoid"),
                                    ("stern_gerlach", "施特恩-格拉赫梯度磁体", "Stern-Gerlach Magnet"),
                                    ("coulomb", "库仑原子核势", "Coulomb Atom Well"),
                                    ("circular_well", "圆形量子点阱", "Circular Quantum Dot"),
                                    ("linear_slope", "匀强力场斜坡", "Linear Slope Field"),
                                    ("lattice", "二维周期晶格", "Periodic Lattice"),
                                ] {
                                    if ui.selectable_label(pot.kind == k, lang.pick(zh, en)).clicked() {
                                        pot.kind = k.to_string();
                                        ch = true;
                                    }
                                }
                            });
                        ui.add_space(4.0);
                        let half = world.half_extent - 0.5;
                        ch |= sleek_slider(ui, "X", &mut pot.x, -half..=half, "", 2, palette);
                        ch |= sleek_slider(ui, "Y", &mut pot.y, -half..=half, "", 2, palette);

                        match pot.kind.as_str() {
                            "barrier" => {
                                ch |= sleek_slider(ui, lang.pick("势垒高度 V₀", "Height V₀"), &mut pot.strength, -60.0..=120.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("厚度 W", "Width W"), &mut pot.width, 0.25..=12.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("长度 H", "Height H"), &mut pot.height, 0.5..=24.0, "", 2, palette);
                                let mut deg = pot.angle.to_degrees();
                                if sleek_slider(ui, lang.pick("倾角 θ", "Angle θ"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                                    pot.angle = deg.to_radians();
                                    ch = true;
                                }
                            }
                            "slit_wall" => {
                                ch |= sleek_slider(ui, lang.pick("挡板势高 V₀", "Wall V₀"), &mut pot.strength, 10.0..=160.0, "", 1, palette);
                                ch |= sleek_slider_usize(ui, lang.pick("狭缝数量 N", "Slit Count N"), &mut pot.slit_count, 1..=5, "", palette);
                                ch |= sleek_slider(ui, lang.pick("缝宽 a", "Slit Width a"), &mut pot.slit_width, 0.25..=3.5, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("缝间距 d", "Slit Sep d"), &mut pot.slit_sep, 0.8..=8.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("壁厚 W", "Wall W"), &mut pot.width, 0.25..=3.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("挡板长 H", "Wall H"), &mut pot.height, 4.0..=24.0, "", 1, palette);
                            }
                            "harmonic_well" => {
                                ch |= sleek_slider(ui, "ω_x", &mut pot.strength, 0.1..=3.5, "", 2, palette);
                                ch |= sleek_slider(ui, "ω_y", &mut pot.strength_y, 0.0..=3.5, "", 2, palette);
                            }
                            "double_well" => {
                                ch |= sleek_slider(ui, lang.pick("中央势垒 V₀", "Barrier V₀"), &mut pot.strength, 0.5..=25.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("双阱间距 2a", "Well Sep 2a"), &mut pot.slit_sep, 1.2..=8.0, "", 2, palette);
                                ch |= sleek_slider(ui, "纵向约束 ω_y", &mut pot.strength_y, 0.2..=3.0, "", 2, palette);
                            }
                            "ab_solenoid" => {
                                ch |= sleek_slider(ui, lang.pick("磁通量 Φ/Φ₀", "Flux Φ/Φ₀"), &mut pot.strength, -2.0..=2.0, " Φ₀", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("核心半径 r₀", "Core r₀"), &mut pot.radius, 0.35..=2.5, "", 2, palette);
                            }
                            "stern_gerlach" => {
                                ch |= sleek_slider(ui, lang.pick("磁场梯度 ∂Bz/∂y", "Gradient ∂Bz/∂y"), &mut pot.strength, -8.0..=8.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("偏置场 B₀", "Bias B₀"), &mut pot.strength_y, -5.0..=5.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("磁体宽 W", "Magnet W"), &mut pot.width, 1.0..=20.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("磁体高 H", "Magnet H"), &mut pot.height, 2.0..=22.0, "", 1, palette);
                            }
                            "coulomb" => {
                                ch |= sleek_slider(ui, lang.pick("核电荷耦合 Z", "Coupling Z"), &mut pot.strength, -60.0..=60.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("软化半径 a", "Soft Core a"), &mut pot.softness, 0.25..=2.5, "", 2, palette);
                            }
                            "circular_well" => {
                                ch |= sleek_slider(ui, lang.pick("势深 / 势高 V₀", "Depth V₀"), &mut pot.strength, -60.0..=100.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("半径 R", "Radius R"), &mut pot.radius, 0.4..=10.0, "", 2, palette);
                            }
                            "linear_slope" => {
                                ch |= sleek_slider(ui, "匀强力 F_x", &mut pot.strength, -10.0..=10.0, "", 2, palette);
                                ch |= sleek_slider(ui, "匀强力 F_y", &mut pot.strength_y, -10.0..=10.0, "", 2, palette);
                            }
                            "lattice" => {
                                ch |= sleek_slider(ui, lang.pick("晶格势强 V₀", "Lattice V₀"), &mut pot.strength, -40.0..=80.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("晶格常数 a", "Period a"), &mut pot.slit_sep, 0.8..=5.0, "", 2, palette);
                                ch |= sleek_slider(ui, lang.pick("区域宽 W", "Width W"), &mut pot.width, 2.0..=22.0, "", 1, palette);
                                ch |= sleek_slider(ui, lang.pick("区域高 H", "Height H"), &mut pot.height, 2.0..=22.0, "", 1, palette);
                            }
                            _ => {}
                        }
                        ch |= sleek_toggle(ui, lang.pick("启用势场", "Enabled"), &mut pot.enabled, palette);
                    }
                    if ch {
                        world.rebuild_potential_grid();
                        if world.has_state {
                            world.refresh_telemetry();
                        }
                        mutated = true;
                    }
                    hairline_sep(ui, palette);
                } else {
                    *selection = QuantumSelection::None;
                }
            }
            QuantumSelection::Detector(id) => {
                if let Some(idx) = world.detectors.iter().position(|d| d.id == id) {
                    ui.horizontal(|ui| {
                        section_caption(ui, lang.pick("干涉探测屏", "DETECTOR SCREEN"), palette);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除探测屏", "Delete Detector"), palette).clicked() {
                                world.remove_detector(id);
                                *selection = QuantumSelection::None;
                                mutated = true;
                            }
                        });
                    });
                    if *selection == QuantumSelection::None {
                        return;
                    }
                    let mut ch = false;
                    let flux;
                    let peak;
                    {
                        let det = &mut world.detectors[idx];
                        ui.text_edit_singleline(&mut det.name);
                        ui.add_space(4.0);
                        let half = world.half_extent - 0.5;
                        ch |= sleek_slider(ui, "X", &mut det.x, -half..=half, "", 2, palette);
                        ch |= sleek_slider(ui, "Y", &mut det.y, -half..=half, "", 2, palette);
                        ch |= sleek_slider(ui, lang.pick("屏长 L", "Length L"), &mut det.length, 2.0..=22.0, "", 1, palette);
                        let mut deg = det.angle.to_degrees();
                        if sleek_slider(ui, lang.pick("倾角 θ", "Angle θ"), &mut deg, -180.0..=180.0, "°", 1, palette) {
                            det.angle = deg.to_radians();
                            ch = true;
                        }
                        if sleek_slider_usize(ui, lang.pick("采样通道", "Bins"), &mut det.bins, 16..=128, "", palette) {
                            det.reset_runtime();
                            ch = true;
                        }
                        if pill_button(ui, Some(Icon::Reset), lang.pick("清空累积条纹", "Clear Fringes"), false, None, palette).clicked() {
                            det.reset_runtime();
                        }
                        flux = det.total_flux;
                        peak = det.peak_val;
                    }
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("累积通量 Φ", "Total Flux"), format!("{flux:.4}"), Some(palette.accent));
                        metric_cell(&mut cols[1], palette, lang.pick("条纹峰值", "Peak Fringe"), format!("{peak:.4}"), Some(palette.success));
                    });
                    if ch {
                        mutated = true;
                    }
                    hairline_sep(ui, palette);
                } else {
                    *selection = QuantumSelection::None;
                }
            }
            QuantumSelection::Probe(id) => {
                if let Some(idx) = world.probes.iter().position(|p| p.id == id) {
                    ui.horizontal(|ui| {
                        section_caption(ui, lang.pick("概率与概率流探针", "QUANTUM PROBE"), palette);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, 24.0, false, lang.pick("删除探针", "Delete Probe"), palette).clicked() {
                                world.remove_probe(id);
                                *selection = QuantumSelection::None;
                                mutated = true;
                            }
                        });
                    });
                    if *selection == QuantumSelection::None {
                        return;
                    }
                    let mut ch = false;
                    {
                        let pr = &mut world.probes[idx];
                        ui.text_edit_singleline(&mut pr.name);
                        ui.add_space(4.0);
                        let half = world.half_extent - 0.5;
                        ch |= sleek_slider(ui, "X", &mut pr.x, -half..=half, "", 2, palette);
                        ch |= sleek_slider(ui, "Y", &mut pr.y, -half..=half, "", 2, palette);
                        ch |= sleek_slider(ui, lang.pick("积分半径 R", "Radius R"), &mut pr.radius, 0.3..=6.0, "", 2, palette);
                    }
                    let pr_snap = world.probes[idx].clone();
                    let rd = world.sample_probe(&pr_snap);
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("区域概率 P_Ω", "Prob P_Ω"), format!("{:.2}%", rd.prob_in_region * 100.0), Some(palette.accent));
                        metric_cell(&mut cols[1], palette, "|ψ|²", format!("{:.4}", rd.density_center), Some(palette.accent_secondary));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |cols| {
                        metric_cell(&mut cols[0], palette, lang.pick("概率流 |J|", "Current |J|"), format!("{:.3}", rd.jx.hypot(rd.jy)), Some(palette.success));
                        metric_cell(&mut cols[1], palette, "V(x,y)", format!("{:+.2}", rd.potential_v), Some(Color32::from_rgb(56, 189, 248)));
                    });
                    if ch {
                        mutated = true;
                    }
                    hairline_sep(ui, palette);
                } else {
                    *selection = QuantumSelection::None;
                }
            }
            QuantumSelection::None => {}
        }

        // ==================== 2. QUANTUM OPERATIONS (MULTI-EIGENSTATE & BORN MEASUREMENT) ====================
        section_caption(ui, lang.pick("虚时正交求本征态 |n> 与测量坍缩", "EIGENSTATES |n> & MEASUREMENT"), palette);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for lvl in 0..=5usize {
                let lbl = format!("|{lvl}>");
                let ic = if lvl == 0 { Some(Icon::GroundState) } else { None };
                if pill_button(ui, ic, &lbl, false, Some(palette.accent), palette)
                    .on_hover_text(lang.pick(
                        "格拉姆-施密特正交虚时演化，精确求当前势场 V(x,y) 的第 n 激发本征态",
                        "Gram-Schmidt imaginary-time evolution for exact eigenstate |n> of V(x,y)",
                    ))
                    .clicked()
                {
                    world.solve_eigenstate(lvl, 100, 0.045);
                }
            }
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            if pill_button(
                &mut cols[0],
                Some(Icon::MeasureCollapse),
                lang.pick("测量坍缩 (Born)", "Measure (Born)"),
                false,
                Some(palette.danger),
                palette,
            )
            .on_hover_text(lang.pick(
                "严格按波恩规则 P(x,y)=|ψ|² 抽样粒子位置与自旋并投影坍缩波函数",
                "Sample position & spin via Born rule P(x,y)=|ψ|² and collapse ψ",
            ))
            .clicked()
            {
                *measure_seed = measure_seed.wrapping_add(1);
                let _ = world.measure_collapse(*measure_seed, 0.55);
            }
            if pill_button(
                &mut cols[1],
                Some(Icon::Reset),
                lang.pick("重由波包合成", "Rebuild ψ₀"),
                false,
                None,
                palette,
            )
            .clicked()
            {
                world.rebuild_from_sources();
            }
        });
        if !world.eigen_energies.is_empty() {
            ui.add_space(3.0);
            let spec: String = world
                .eigen_energies
                .iter()
                .enumerate()
                .map(|(i, e)| format!("E{i}={e:.4}"))
                .collect::<Vec<_>>()
                .join(" · ");
            ui.label(RichText::new(spec).monospace().size(10.0).color(palette.success));
        }

        hairline_sep(ui, palette);

        // ==================== 3. VISUALIZATION & TDSE SOLVER SETTINGS ====================
        section_caption(ui, lang.pick("波函数渲染 (5种模式) 与求解器", "SHADER (5 MODES) & SOLVER"), palette);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if pill_button(ui, None, lang.pick("相位", "Phase"), *viz_mode == QuantumVizMode::PhaseDomain, None, palette).clicked() {
                *viz_mode = QuantumVizMode::PhaseDomain;
            }
            if pill_button(ui, None, "|ψ|²", *viz_mode == QuantumVizMode::Probability, None, palette).clicked() {
                *viz_mode = QuantumVizMode::Probability;
            }
            if pill_button(ui, None, "Re ψ", *viz_mode == QuantumVizMode::RealWave, None, palette).clicked() {
                *viz_mode = QuantumVizMode::RealWave;
            }
            if pill_button(ui, None, lang.pick("动量 k", "k-Space"), *viz_mode == QuantumVizMode::MomentumSpace, Some(palette.accent_secondary), palette).clicked() {
                *viz_mode = QuantumVizMode::MomentumSpace;
            }
            if pill_button(ui, None, lang.pick("自旋", "Spin"), *viz_mode == QuantumVizMode::SpinPolarization, Some(Color32::from_rgb(244, 114, 182)), palette).clicked() {
                *viz_mode = QuantumVizMode::SpinPolarization;
            }
        });
        ui.add_space(3.0);
        sleek_toggle(
            ui,
            lang.pick("叠加概率流矢量场 J(x,y)", "Overlay Probability Current J(x,y)"),
            show_current_field,
            palette,
        );
        ui.add_space(3.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for (bk, zh, en) in [
                (BoundaryKind::Absorbing, "吸收 PML", "PML"),
                (BoundaryKind::Periodic, "周期", "Periodic"),
                (BoundaryKind::HardWall, "硬壁势阱", "HardWall"),
            ] {
                if pill_button(ui, None, lang.pick(zh, en), world.boundary == bk, Some(palette.accent_secondary), palette).clicked() {
                    world.boundary = bk;
                    world.rebuild_potential_grid();
                    mutated = true;
                }
            }
        });
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label(RichText::new(lang.pick("FFT 网格", "FFT Grid")).size(11.0).color(palette.text_muted));
            for &gn in &[64usize, 128, 256] {
                if pill_button(ui, None, &format!("{gn}²"), world.grid_n == gn, None, palette).clicked() {
                    world.resize_grid(gn);
                    mutated = true;
                }
            }
        });
        ui.add_space(4.0);

        let mut phys_ch = false;
        phys_ch |= sleek_slider(ui, "约化普朗克 ħ", &mut world.hbar, 0.2..=3.0, "", 2, palette);
        phys_ch |= sleek_slider(ui, lang.pick("粒子质量 m", "Mass m"), &mut world.mass, 0.2..=5.0, "", 2, palette);
        sleek_slider(ui, lang.pick("时间流速", "Time Scale"), &mut world.time_scale, 0.1..=4.0, "×", 2, palette);
        sleek_slider_usize(ui, lang.pick("每帧子步", "Substeps"), &mut world.substeps, 1..=16, "", palette);
        if phys_ch {
            world.rebuild_potential_grid();
            if !running && world.time < 1e-4 {
                world.rebuild_from_sources();
            } else if world.has_state {
                world.refresh_telemetry();
            }
            mutated = true;
        }

        hairline_sep(ui, palette);

        // ==================== 3b. MAGNETIC GAUGE, SPIN-1/2, BEC & AC DRIVING ====================
        section_caption(ui, lang.pick("外磁场 · 自旋-1/2 · BEC · AC 驱动", "MAGNETIC · SPIN-1/2 · BEC · AC"), palette);
        let mut ext_ch = false;
        ext_ch |= sleek_slider(ui, lang.pick("匀强磁场 B_z (朗道)", "Magnetic B_z"), &mut world.magnetic_bz, -4.0..=4.0, "", 2, palette);
        ext_ch |= sleek_slider(ui, lang.pick("粒子电荷 q", "Charge q"), &mut world.charge, -2.0..=2.0, "", 1, palette);
        ext_ch |= sleek_slider(ui, lang.pick("BEC 非线性 g|ψ|²", "BEC g|ψ|²"), &mut world.g_nonlinear, -15.0..=20.0, "", 1, palette);
        ext_ch |= sleek_slider(ui, lang.pick("AC 驱动力 F_x", "AC Drive F_x"), &mut world.ac_drive_fx, -6.0..=6.0, "", 2, palette);
        if world.ac_drive_fx.abs() > 1e-4 {
            ext_ch |= sleek_slider(ui, lang.pick("AC 驱动频率 ω", "AC Freq ω"), &mut world.ac_drive_omega, 0.2..=6.0, "", 2, palette);
        }
        ext_ch |= sleek_toggle(ui, lang.pick("启用泡利自旋-1/2 (Larmor/SG)", "Pauli Spin-1/2 (SU2)"), &mut world.spin_enabled, palette);
        if world.is_spin_active() {
            ext_ch |= sleek_slider(ui, "玻尔磁矩 μ_B", &mut world.mu_b, 0.1..=3.0, "", 2, palette);
            ext_ch |= sleek_slider(ui, "塞曼场 B_x", &mut world.zeeman_bx, -4.0..=4.0, "", 2, palette);
            ext_ch |= sleek_slider(ui, "塞曼场 B_z", &mut world.zeeman_bz, -4.0..=4.0, "", 2, palette);
        }
        if ext_ch {
            if world.has_state {
                world.refresh_telemetry();
            }
            mutated = true;
        }

        hairline_sep(ui, palette);

        // ==================== 4. LIVE QUANTUM OBSERVABLES & HEISENBERG ====================
        section_caption(ui, lang.pick("量子实时期望值与海森堡极限", "OBSERVABLES & HEISENBERG"), palette);
        let tel = world.telemetry;
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("概率模 ||ψ||²", "Norm ||ψ||²"), format!("{:.5}", tel.norm), Some(palette.success));
            metric_cell(&mut cols[1], palette, lang.pick("总能 <H>", "Energy <H>"), format!("{:.4}", tel.total_e), Some(palette.accent));
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("动能 <T>", "Kinetic <T>"), format!("{:.4}", tel.kinetic_e), Some(Color32::from_rgb(56, 189, 248)));
            metric_cell(&mut cols[1], palette, lang.pick("势能 <V>", "Potential <V>"), format!("{:+.4}", tel.potential_e), Some(palette.accent_secondary));
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, lang.pick("左侧 P(x<0)", "Left R"), format!("{:.1}%", tel.prob_left * 100.0), Some(palette.text_secondary));
            metric_cell(&mut cols[1], palette, lang.pick("右侧 P(x>0)", "Right T"), format!("{:.1}%", tel.prob_right * 100.0), Some(palette.accent));
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            metric_cell(&mut cols[0], palette, "Δx · Δpx", format!("{:.4} (≥{:.2})", tel.heisenberg_x, 0.5 * world.hbar), Some(palette.accent_secondary));
            metric_cell(&mut cols[1], palette, "Δy · Δpy", format!("{:.4} (≥{:.2})", tel.heisenberg_y, 0.5 * world.hbar), Some(palette.accent_secondary));
        });
        if world.is_spin_active() {
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                metric_cell(&mut cols[0], palette, "P_↑ / P_↓", format!("{:.1}% / {:.1}%", tel.prob_up * 100.0, tel.prob_down * 100.0), Some(Color32::from_rgb(56, 189, 248)));
                metric_cell(&mut cols[1], palette, "<Sx,Sy,Sz>", format!("{:+.2},{:+.2},{:+.2}", tel.spin_sx, tel.spin_sy, tel.spin_sz), Some(Color32::from_rgb(244, 114, 182)));
            });
        }
        if world.g_nonlinear.abs() > 1e-4 {
            ui.add_space(4.0);
            metric_cell(ui, palette, lang.pick("BEC 非线性势能 E_nl", "BEC Nonlinear E_nl"), format!("{:+.5}", tel.nonlinear_e), Some(palette.accent));
        }

        if *selection == QuantumSelection::None {
            ui.add_space(6.0);
            ui.label(
                RichText::new(lang.pick(
                    "提示：右键元件快速删除 · Delete/Backspace 删除选中 · 右键空白返回选择工具 · Ctrl+S 保存",
                    "Tip: Right-click object to delete · Delete/Backspace removes selected · Right-click blank -> Select",
                ))
                .size(10.3)
                .color(palette.text_muted),
            );
        }
        });
    });
    mutated
}
