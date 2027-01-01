//! Physics Origin RS v3.0.0 — Full-Bleed Blank-Sandbox Studio + Persistent User Custom Model Library
//! + Persistent Theme/Language/Snap Settings + Undo/Redo/Duplicate + Complete Lab Apparatus & Sensors.

use crate::classical_view::{ClassicalSelection, ClassicalTool, ClassicalViewState};
use crate::i18n::Lang;
use crate::icons::{paint_icon, Icon};
use crate::inspector::{show_classical_inspector, show_quantum_inspector, show_relativity_inspector};
use crate::model_store::{ModelLibrary, SavedRealm};
use crate::oscilloscope::OscilloscopeState;
use crate::quantum_view::{QuantumSelection, QuantumTool, QuantumViewState};
use crate::relativity_view::{RelSelection, RelTool, RelativityViewState};
use crate::settings::AppSettings;
use crate::theme::{
    install_windows_cjk_fonts, paint_win95_bevel, ThemeCategory, ThemeChrome, ThemeKind,
    ThemePalette, ALL_THEMES,
};
use crate::widgets::{
    hairline_sep, icon_button, pill_button, retro95_titlebar, section_caption, show_island,
    sleek_timeline_scrubber, sleek_toggle, vertical_hairline,
};
use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Key, Margin, Order, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Vec2 as EguiVec2,
};
use physics_core::PhysicsWorld;
use quantum_core::QuantumWorld;
use relativity_core::RelativisticWorld;
use std::path::PathBuf;

const MAX_UNDO_STEPS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Realm {
    Classical,
    Relativity,
    Quantum,
}

impl From<Realm> for SavedRealm {
    fn from(r: Realm) -> Self {
        match r {
            Realm::Classical => SavedRealm::Classical,
            Realm::Relativity => SavedRealm::Relativity,
            Realm::Quantum => SavedRealm::Quantum,
        }
    }
}

impl From<SavedRealm> for Realm {
    fn from(r: SavedRealm) -> Self {
        match r {
            SavedRealm::Classical => Realm::Classical,
            SavedRealm::Relativity => Realm::Relativity,
            SavedRealm::Quantum => Realm::Quantum,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFilter {
    All,
    Classical,
    Relativity,
    Quantum,
}

#[derive(Debug, Clone)]
pub struct SmokeConfig {
    pub realm: Realm,
    pub scene_path: Option<PathBuf>,
    pub models_dir: Option<PathBuf>,
    pub steps: usize,
    pub capture_path: Option<PathBuf>,
    pub theme_override: Option<ThemeKind>,
    pub open_models: bool,
    pub open_more: bool,
    pub qm_current_field: bool,
    pub qm_scope_slice: bool,
}

#[derive(Default)]
struct WorkspaceMeta {
    model_id: Option<String>,
    model_name: String,
    dirty: bool,
}

struct UndoHistory {
    snapshots: Vec<String>,
    cursor: usize,
}

impl UndoHistory {
    fn new(initial: String) -> Self {
        Self {
            snapshots: vec![initial],
            cursor: 0,
        }
    }

    fn reset(&mut self, initial: String) {
        self.snapshots.clear();
        self.snapshots.push(initial);
        self.cursor = 0;
    }

    fn push(&mut self, snap: String) {
        if self.snapshots.get(self.cursor).map(|s| s == &snap).unwrap_or(false) {
            return;
        }
        self.snapshots.truncate(self.cursor + 1);
        self.snapshots.push(snap);
        if self.snapshots.len() > MAX_UNDO_STEPS {
            self.snapshots.remove(0);
        }
        self.cursor = self.snapshots.len() - 1;
    }

    fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    fn can_redo(&self) -> bool {
        self.cursor + 1 < self.snapshots.len()
    }

    fn undo(&mut self) -> Option<&str> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        self.snapshots.get(self.cursor).map(|s| s.as_str())
    }

    fn redo(&mut self) -> Option<&str> {
        if self.cursor + 1 >= self.snapshots.len() {
            return None;
        }
        self.cursor += 1;
        self.snapshots.get(self.cursor).map(|s| s.as_str())
    }
}

pub struct PhysicsOriginApp {
    pub realm: Realm,
    pub lang: Lang,
    pub theme: ThemeKind,
    pub settings: AppSettings,

    pub library: ModelLibrary,

    pub classical_world: PhysicsWorld,
    pub classical_view: ClassicalViewState,
    classical_meta: WorkspaceMeta,
    classical_undo: UndoHistory,

    pub rel_world: RelativisticWorld,
    pub rel_view: RelativityViewState,
    rel_meta: WorkspaceMeta,
    rel_undo: UndoHistory,

    pub quantum_world: QuantumWorld,
    pub quantum_view: QuantumViewState,
    quantum_meta: WorkspaceMeta,
    quantum_undo: UndoHistory,

    pub scope: OscilloscopeState,
    pub inspector_open: bool,
    pub model_picker_open: bool,
    pub model_search: String,
    pub model_filter: ModelFilter,
    pub layers_popover_open: bool,
    pub theme_picker_open: bool,
    pub more_tools_open: bool,

    // Save / Save-As modal & inline Rename state
    pub save_dialog_open: bool,
    pub save_dialog_as_new: bool,
    pub save_name_buf: String,
    pub save_focus_requested: bool,
    pub rename_target_id: Option<String>,
    pub rename_buf: String,

    pub running: bool,
    pub speed_mult: f64,
    pub need_autofit: bool,
    pub status_msg: String,

    pub smoke: Option<SmokeConfig>,
    pub smoke_frame: usize,
    pub screenshot_requested: bool,
}

fn dock_divider(ui: &mut egui::Ui, palette: ThemePalette) {
    ui.add_space(2.0);
    let (r, _) = ui.allocate_exact_size(EguiVec2::new(26.0, 1.0), Sense::hover());
    ui.painter().rect_filled(r, Rounding::ZERO, palette.hairline_soft);
    ui.add_space(2.0);
}

fn truncate_to_width(painter: &egui::Painter, s: &str, font: &FontId, max_w: f32) -> String {
    if painter.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x <= max_w {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let mut cand = out.clone();
        cand.push(ch);
        cand.push('…');
        if painter.layout_no_wrap(cand, font.clone(), Color32::WHITE).size().x > max_w {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

fn init_blank_classical(world: &mut PhysicsWorld) {
    world.clear();
    world.capture_authored_state();
}

fn init_blank_relativity(world: &mut RelativisticWorld) {
    world.clear();
    world.physics_mode = "auto".to_string();
    world.time_scale = 4.0;
    world.substeps = 36;
    world.capture_authored_state();
}

fn init_blank_quantum(world: &mut QuantumWorld) {
    world.clear();
    world.capture_authored_state();
}

fn is_extra_classical_tool(tool: ClassicalTool) -> bool {
    matches!(
        tool,
        ClassicalTool::Polygon
            | ClassicalTool::Pulley
            | ClassicalTool::Weld
            | ClassicalTool::Gear
            | ClassicalTool::WindField
            | ClassicalTool::CentralField
            | ClassicalTool::Emitter
            | ClassicalTool::GasGrid
            | ClassicalTool::Absorber
            | ClassicalTool::Photogate
            | ClassicalTool::Probe
    )
}

fn is_extra_quantum_tool(tool: QuantumTool) -> bool {
    matches!(
        tool,
        QuantumTool::CoulombWell
            | QuantumTool::CircularWell
            | QuantumTool::LinearSlope
            | QuantumTool::Lattice
    )
}

impl PhysicsOriginApp {
    pub fn new(cc: &eframe::CreationContext<'_>, smoke: Option<SmokeConfig>) -> Self {
        install_windows_cjk_fonts(&cc.egui_ctx);

        // Load persisted settings (theme, language, grid snap) — fixes theme reset on restart!
        let settings = if smoke.is_some() {
            AppSettings::default()
        } else {
            AppSettings::load_default()
        };

        let library = match smoke.as_ref().and_then(|s| s.models_dir.clone()) {
            Some(dir) => ModelLibrary::open_in_dir(dir),
            None => ModelLibrary::open_default(),
        };

        let mut classical_world = PhysicsWorld::new();
        init_blank_classical(&mut classical_world);

        let mut rel_world = RelativisticWorld::new();
        init_blank_relativity(&mut rel_world);

        let mut quantum_world = QuantumWorld::new();
        init_blank_quantum(&mut quantum_world);

        let mut realm = smoke.as_ref().map(|s| s.realm).unwrap_or(Realm::Classical);
        let mut classical_meta = WorkspaceMeta::default();
        let mut rel_meta = WorkspaceMeta::default();
        let mut quantum_meta = WorkspaceMeta::default();

        if let Some(ref sc) = smoke {
            if let Some(ref path) = sc.scene_path {
                if let Ok(raw) = std::fs::read_to_string(path) {
                    let stem = path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if raw.contains("\"realm\": \"quantum\"")
                        || raw.contains("\"realm\":\"quantum\"")
                    {
                        if quantum_world.from_json_str(&raw, true).is_ok() {
                            realm = Realm::Quantum;
                            quantum_meta.model_name = stem;
                        }
                    } else if raw.contains("\"realm\": \"relativity\"")
                        || raw.contains("\"realm\":\"relativity\"")
                    {
                        if rel_world.from_json_str(&raw).is_ok() {
                            rel_world.capture_authored_state();
                            realm = Realm::Relativity;
                            rel_meta.model_name = stem;
                        }
                    } else if classical_world.from_json_str(&raw, true).is_ok() {
                        realm = Realm::Classical;
                        classical_meta.model_name = stem;
                    }
                }
            }
            if sc.steps > 0 {
                match realm {
                    Realm::Classical => {
                        for _ in 0..sc.steps {
                            classical_world.step(1.0 / 60.0);
                        }
                    }
                    Realm::Relativity => {
                        for _ in 0..sc.steps {
                            rel_world.step(1.0 / 60.0);
                        }
                    }
                    Realm::Quantum => {
                        for _ in 0..sc.steps {
                            quantum_world.step(1.0 / 60.0);
                        }
                    }
                }
            }
        }

        let theme = smoke
            .as_ref()
            .and_then(|s| s.theme_override)
            .unwrap_or_else(|| settings.theme_kind());
        let lang = settings.lang();
        theme.apply_to_egui(&cc.egui_ctx);

        let cl_snap = classical_world.to_authored_json_string().unwrap_or_default();
        let rel_snap = rel_world.to_authored_json_string().unwrap_or_default();
        let qm_snap = quantum_world.to_authored_json_string().unwrap_or_default();
        let open_models = smoke.as_ref().map(|s| s.open_models).unwrap_or(false);
        let open_more = smoke.as_ref().map(|s| s.open_more).unwrap_or(false);

        let mut quantum_view = QuantumViewState::default();
        if quantum_world.is_spin_active() {
            quantum_view.viz_mode = crate::quantum_view::QuantumVizMode::SpinPolarization;
        }
        if smoke.as_ref().map(|s| s.qm_current_field).unwrap_or(false) {
            quantum_view.show_current_field = true;
        }
        let mut scope = OscilloscopeState::default();
        if smoke.as_ref().map(|s| s.qm_scope_slice).unwrap_or(false) {
            scope.tab = crate::oscilloscope::ScopeTab::CrossSection;
        }

        Self {
            realm,
            lang,
            theme,
            settings,
            library,
            classical_world,
            classical_view: ClassicalViewState::default(),
            classical_meta,
            classical_undo: UndoHistory::new(cl_snap),
            rel_world,
            rel_view: RelativityViewState::default(),
            rel_meta,
            rel_undo: UndoHistory::new(rel_snap),
            quantum_world,
            quantum_view,
            quantum_meta,
            quantum_undo: UndoHistory::new(qm_snap),
            scope,
            inspector_open: true,
            model_picker_open: open_models,
            model_search: String::new(),
            model_filter: ModelFilter::All,
            layers_popover_open: false,
            theme_picker_open: false,
            more_tools_open: open_more,
            save_dialog_open: false,
            save_dialog_as_new: false,
            save_name_buf: String::new(),
            save_focus_requested: false,
            rename_target_id: None,
            rename_buf: String::new(),
            running: false,
            speed_mult: 1.0,
            need_autofit: true,
            status_msg: String::new(),
            smoke,
            smoke_frame: 0,
            screenshot_requested: false,
        }
    }

    fn persist_settings(&self) {
        if self.smoke.is_none() {
            self.settings.save_default();
        }
    }

    fn set_theme(&mut self, next: ThemeKind, ctx: &egui::Context) {
        if self.theme != next {
            self.theme = next;
            self.theme.apply_to_egui(ctx);
        }
        self.settings.set_theme_kind(next);
        self.persist_settings();
    }

    fn toggle_lang(&mut self) {
        self.lang = self.lang.toggle();
        self.settings.set_lang(self.lang);
        self.persist_settings();
    }

    fn toggle_snap(&mut self) {
        self.settings.snap_to_grid = !self.settings.snap_to_grid;
        self.persist_settings();
        self.status_msg = if self.settings.snap_to_grid {
            self.lang
                .pick("网格吸附已开启 (按住 Shift 临时关闭)", "Grid Snap ON (Hold Shift to bypass)")
                .to_string()
        } else {
            self.lang.pick("网格吸附已关闭", "Grid Snap OFF").to_string()
        };
    }

    fn current_meta(&self) -> &WorkspaceMeta {
        match self.realm {
            Realm::Classical => &self.classical_meta,
            Realm::Relativity => &self.rel_meta,
            Realm::Quantum => &self.quantum_meta,
        }
    }

    fn current_meta_mut(&mut self) -> &mut WorkspaceMeta {
        match self.realm {
            Realm::Classical => &mut self.classical_meta,
            Realm::Relativity => &mut self.rel_meta,
            Realm::Quantum => &mut self.quantum_meta,
        }
    }

    fn current_object_count(&self) -> usize {
        match self.realm {
            Realm::Classical => {
                self.classical_world.bodies.len()
                    + self.classical_world.constraints.len()
                    + self.classical_world.fields.len()
                    + self.classical_world.ray_sources.len()
                    + self.classical_world.emitters.len()
                    + self.classical_world.absorbers.len()
                    + self.classical_world.photogates.len()
                    + self.classical_world.probes.len()
            }
            Realm::Relativity => {
                self.rel_world.bodies.len()
                    + self.rel_world.photons.len()
                    + self.rel_world.fields.len()
                    + self.rel_world.probes.len()
            }
            Realm::Quantum => {
                self.quantum_world.packets.len()
                    + self.quantum_world.potentials.len()
                    + self.quantum_world.detectors.len()
                    + self.quantum_world.probes.len()
            }
        }
    }

    fn record_mutation(&mut self, realm: Realm) {
        match realm {
            Realm::Classical => {
                self.classical_meta.dirty = true;
                if !self.running {
                    self.classical_world.capture_authored_state();
                    if let Ok(snap) = self.classical_world.to_authored_json_string() {
                        self.classical_undo.push(snap);
                    }
                }
            }
            Realm::Relativity => {
                self.rel_meta.dirty = true;
                if !self.running {
                    self.rel_world.capture_authored_state();
                    if let Ok(snap) = self.rel_world.to_authored_json_string() {
                        self.rel_undo.push(snap);
                    }
                }
            }
            Realm::Quantum => {
                self.quantum_meta.dirty = true;
                // Sync structure to authored_snapshot without wiping live eigenstates/evolution,
                // so Reset (R) never resurrects deleted objects!
                self.quantum_world.sync_authored_structure();
                if let Ok(snap) = self.quantum_world.to_json_string() {
                    self.quantum_undo.push(snap);
                }
            }
        }
    }

    fn perform_undo(&mut self) {
        self.running = false;
        match self.realm {
            Realm::Classical => {
                if let Some(snap) = self.classical_undo.undo().map(|s| s.to_string()) {
                    if self.classical_world.from_json_str(&snap, true).is_ok() {
                        self.classical_view.selection = ClassicalSelection::None;
                        self.classical_meta.dirty = true;
                        self.status_msg = self.lang.pick("已撤销 (Ctrl+Z)", "Undone (Ctrl+Z)").to_string();
                    }
                }
            }
            Realm::Relativity => {
                if let Some(snap) = self.rel_undo.undo().map(|s| s.to_string()) {
                    if self.rel_world.from_json_str(&snap).is_ok() {
                        self.rel_world.capture_authored_state();
                        self.rel_view.selection = RelSelection::None;
                        self.rel_meta.dirty = true;
                        self.status_msg = self.lang.pick("已撤销 (Ctrl+Z)", "Undone (Ctrl+Z)").to_string();
                    }
                }
            }
            Realm::Quantum => {
                if let Some(snap) = self.quantum_undo.undo().map(|s| s.to_string()) {
                    if self.quantum_world.from_json_str(&snap, true).is_ok() {
                        self.quantum_view.selection = QuantumSelection::None;
                        self.quantum_meta.dirty = true;
                        self.status_msg = self.lang.pick("已撤销 (Ctrl+Z)", "Undone (Ctrl+Z)").to_string();
                    }
                }
            }
        }
    }

    fn perform_redo(&mut self) {
        self.running = false;
        match self.realm {
            Realm::Classical => {
                if let Some(snap) = self.classical_undo.redo().map(|s| s.to_string()) {
                    if self.classical_world.from_json_str(&snap, true).is_ok() {
                        self.classical_view.selection = ClassicalSelection::None;
                        self.classical_meta.dirty = true;
                        self.status_msg = self.lang.pick("已重做 (Ctrl+Y)", "Redone (Ctrl+Y)").to_string();
                    }
                }
            }
            Realm::Relativity => {
                if let Some(snap) = self.rel_undo.redo().map(|s| s.to_string()) {
                    if self.rel_world.from_json_str(&snap).is_ok() {
                        self.rel_world.capture_authored_state();
                        self.rel_view.selection = RelSelection::None;
                        self.rel_meta.dirty = true;
                        self.status_msg = self.lang.pick("已重做 (Ctrl+Y)", "Redone (Ctrl+Y)").to_string();
                    }
                }
            }
            Realm::Quantum => {
                if let Some(snap) = self.quantum_undo.redo().map(|s| s.to_string()) {
                    if self.quantum_world.from_json_str(&snap, true).is_ok() {
                        self.quantum_view.selection = QuantumSelection::None;
                        self.quantum_meta.dirty = true;
                        self.status_msg = self.lang.pick("已重做 (Ctrl+Y)", "Redone (Ctrl+Y)").to_string();
                    }
                }
            }
        }
    }

    fn duplicate_selected(&mut self) {
        let mut duplicated = false;
        match self.realm {
            Realm::Classical => match self.classical_view.selection {
                ClassicalSelection::Body(id) => {
                    if let Some(mut b) = self.classical_world.get_body_by_id(id).cloned() {
                        b.id = 0;
                        b.x += 0.9;
                        b.y += 0.4;
                        b.name = format!("{} (副本)", b.name);
                        let nid = self.classical_world.add_body(b);
                        self.classical_view.selection = ClassicalSelection::Body(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Field(id) => {
                    if let Some(mut f) = self.classical_world.fields.iter().find(|x| x.id == id).cloned() {
                        f.id = 0;
                        f.x += 1.0;
                        f.y += 0.5;
                        f.name = format!("{} (副本)", f.name);
                        let nid = self.classical_world.add_field(f);
                        self.classical_view.selection = ClassicalSelection::Field(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::RaySource(id) => {
                    if let Some(mut r) = self.classical_world.ray_sources.iter().find(|x| x.id == id).cloned() {
                        r.id = 0;
                        r.x += 0.6;
                        r.y += 0.6;
                        let nid = self.classical_world.add_ray_source(r);
                        self.classical_view.selection = ClassicalSelection::RaySource(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Emitter(id) => {
                    if let Some(mut e) = self.classical_world.emitters.iter().find(|x| x.id == id).cloned() {
                        e.id = 0;
                        e.x += 0.8;
                        e.y += 0.5;
                        let nid = self.classical_world.add_emitter(e);
                        self.classical_view.selection = ClassicalSelection::Emitter(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Absorber(id) => {
                    if let Some(mut a) = self.classical_world.absorbers.iter().find(|x| x.id == id).cloned() {
                        a.id = 0;
                        a.x += 0.8;
                        a.y += 0.5;
                        let nid = self.classical_world.add_absorber(a);
                        self.classical_view.selection = ClassicalSelection::Absorber(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Photogate(id) => {
                    if let Some(mut p) = self.classical_world.photogates.iter().find(|x| x.id == id).cloned() {
                        p.id = 0;
                        p.x += 1.2;
                        let nid = self.classical_world.add_photogate(p);
                        self.classical_view.selection = ClassicalSelection::Photogate(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Probe(id) => {
                    if let Some(mut p) = self.classical_world.probes.iter().find(|x| x.id == id).cloned() {
                        p.id = 0;
                        p.x += 0.8;
                        p.y += 0.5;
                        let nid = self.classical_world.add_probe(p);
                        self.classical_view.selection = ClassicalSelection::Probe(nid);
                        duplicated = true;
                    }
                }
                ClassicalSelection::Constraint(_) | ClassicalSelection::None => {}
            },
            Realm::Relativity => match self.rel_view.selection {
                RelSelection::Body(id) => {
                    if let Some(mut b) = self.rel_world.get_body_by_id(id).cloned() {
                        b.id = 0;
                        b.x += 1.5;
                        b.y += 0.8;
                        b.name = format!("{} (副本)", b.name);
                        let nid = self.rel_world.add_body(b);
                        self.rel_view.selection = RelSelection::Body(nid);
                        duplicated = true;
                    }
                }
                RelSelection::Photon(id) => {
                    if let Some(mut ph) = self.rel_world.get_photon_by_id(id).cloned() {
                        ph.id = 0;
                        ph.y += 1.0;
                        let nid = self.rel_world.add_photon(ph);
                        self.rel_view.selection = RelSelection::Photon(nid);
                        duplicated = true;
                    }
                }
                RelSelection::Field(id) => {
                    if let Some(mut f) = self.rel_world.fields.iter().find(|x| x.id == id).cloned() {
                        f.id = 0;
                        f.x += 1.5;
                        f.y += 0.8;
                        let nid = self.rel_world.add_field(f);
                        self.rel_view.selection = RelSelection::Field(nid);
                        duplicated = true;
                    }
                }
                RelSelection::Probe(id) => {
                    if let Some(mut p) = self.rel_world.probes.iter().find(|x| x.id == id).cloned() {
                        p.id = 0;
                        p.x += 1.2;
                        p.y += 0.6;
                        let nid = self.rel_world.add_probe(p);
                        self.rel_view.selection = RelSelection::Probe(nid);
                        duplicated = true;
                    }
                }
                RelSelection::None => {}
            },
            Realm::Quantum => match self.quantum_view.selection {
                QuantumSelection::Packet(id) => {
                    if let Some(mut pk) = self.quantum_world.packets.iter().find(|x| x.id == id).cloned() {
                        pk.id = 0;
                        pk.x += 1.2;
                        pk.y += 0.8;
                        pk.name = format!("{} (副本)", pk.name);
                        let nid = self.quantum_world.add_packet(pk);
                        self.quantum_view.selection = QuantumSelection::Packet(nid);
                        duplicated = true;
                    }
                }
                QuantumSelection::Potential(id) => {
                    if let Some(mut pot) = self.quantum_world.potentials.iter().find(|x| x.id == id).cloned() {
                        pot.id = 0;
                        pot.x += 1.2;
                        pot.y += 0.8;
                        pot.name = format!("{} (副本)", pot.name);
                        let nid = self.quantum_world.add_potential(pot);
                        self.quantum_view.selection = QuantumSelection::Potential(nid);
                        duplicated = true;
                    }
                }
                QuantumSelection::Detector(id) => {
                    if let Some(mut det) = self.quantum_world.detectors.iter().find(|x| x.id == id).cloned() {
                        det.id = 0;
                        det.x += 1.0;
                        det.name = format!("{} (副本)", det.name);
                        let nid = self.quantum_world.add_detector(det);
                        self.quantum_view.selection = QuantumSelection::Detector(nid);
                        duplicated = true;
                    }
                }
                QuantumSelection::Probe(id) => {
                    if let Some(mut pr) = self.quantum_world.probes.iter().find(|x| x.id == id).cloned() {
                        pr.id = 0;
                        pr.x += 1.2;
                        pr.y += 0.8;
                        let nid = self.quantum_world.add_probe(pr);
                        self.quantum_view.selection = QuantumSelection::Probe(nid);
                        duplicated = true;
                    }
                }
                QuantumSelection::None => {}
            },
        }
        if duplicated {
            self.record_mutation(self.realm);
            self.status_msg = self.lang.pick("已复制对象 (Ctrl+D)", "Duplicated (Ctrl+D)").to_string();
        }
    }

    fn switch_realm(&mut self, target: Realm) {
        if self.realm == target {
            return;
        }
        self.realm = target;
        self.running = false;
        self.model_picker_open = false;
        self.layers_popover_open = false;
        self.more_tools_open = false;
        self.save_dialog_open = false;
        self.rename_target_id = None;
        self.need_autofit = true;
    }

    fn new_blank_canvas(&mut self) {
        self.running = false;
        match self.realm {
            Realm::Classical => {
                init_blank_classical(&mut self.classical_world);
                self.classical_view.selection = ClassicalSelection::None;
                self.classical_view.joint_first_pick = None;
                self.classical_meta = WorkspaceMeta::default();
                if let Ok(s) = self.classical_world.to_authored_json_string() {
                    self.classical_undo.reset(s);
                }
            }
            Realm::Relativity => {
                init_blank_relativity(&mut self.rel_world);
                self.rel_view.selection = RelSelection::None;
                self.rel_meta = WorkspaceMeta::default();
                if let Ok(s) = self.rel_world.to_authored_json_string() {
                    self.rel_undo.reset(s);
                }
            }
            Realm::Quantum => {
                init_blank_quantum(&mut self.quantum_world);
                self.quantum_view.selection = QuantumSelection::None;
                self.quantum_meta = WorkspaceMeta::default();
                if let Ok(s) = self.quantum_world.to_authored_json_string() {
                    self.quantum_undo.reset(s);
                }
            }
        }
        self.model_picker_open = false;
        self.save_dialog_open = false;
        self.more_tools_open = false;
        self.need_autofit = true;
        self.status_msg = self
            .lang
            .pick("已新建空白画布", "Created new blank canvas")
            .to_string();
    }

    fn open_save_dialog(&mut self, as_new: bool) {
        self.save_dialog_open = true;
        self.save_dialog_as_new = as_new;
        self.save_focus_requested = true;
        self.model_picker_open = false;
        self.layers_popover_open = false;
        self.theme_picker_open = false;
        self.more_tools_open = false;

        let cur_name = self.current_meta().model_name.clone();
        if !cur_name.is_empty() && as_new {
            self.save_name_buf = format!("{cur_name} (2)");
        } else if !cur_name.is_empty() {
            self.save_name_buf = cur_name;
        } else {
            let next_n = self.library.entries().len() + 1;
            self.save_name_buf = match self.realm {
                Realm::Classical => format!(
                    "{} {}",
                    self.lang.pick("我的经典模型", "My Classical Model"),
                    next_n
                ),
                Realm::Relativity => format!(
                    "{} {}",
                    self.lang.pick("我的相对论模型", "My Relativity Model"),
                    next_n
                ),
                Realm::Quantum => format!(
                    "{} {}",
                    self.lang.pick("我的量子力学模型", "My Quantum Model"),
                    next_n
                ),
            };
        }
    }

    fn trigger_quick_save(&mut self) {
        let existing_id = self.current_meta().model_id.clone();
        let existing_name = self.current_meta().model_name.clone();
        if let Some(id) = existing_id {
            if self.library.find(&id).is_some() {
                self.save_current_to_library(&existing_name, false);
                return;
            }
        }
        self.open_save_dialog(false);
    }

    fn save_current_to_library(&mut self, name: &str, force_new: bool) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            self.status_msg = self
                .lang
                .pick("请输入模型名称", "Please enter a model name")
                .to_string();
            return;
        }
        let json_res = match self.realm {
            Realm::Classical => self.classical_world.to_authored_json_string(),
            Realm::Relativity => self.rel_world.to_authored_json_string(),
            Realm::Quantum => self.quantum_world.to_authored_json_string(),
        };
        let Ok(json) = json_res else {
            self.status_msg = self
                .lang
                .pick("模型序列化失败", "Failed to serialize model")
                .to_string();
            return;
        };
        let obj_count = self.current_object_count();
        let saved_realm: SavedRealm = self.realm.into();
        let existing_id = if force_new {
            None
        } else {
            self.current_meta().model_id.clone()
        };

        let result = match existing_id {
            Some(ref id) if self.library.find(id).is_some() => {
                self.library
                    .overwrite(id, Some(trimmed), saved_realm, &json, obj_count)
            }
            _ => self.library.save_new(trimmed, saved_realm, &json, obj_count),
        };

        match result {
            Ok(meta) => {
                let m = self.current_meta_mut();
                m.model_id = Some(meta.id);
                m.model_name = meta.name.clone();
                m.dirty = false;
                self.save_dialog_open = false;
                self.status_msg = format!(
                    "{}: {}",
                    self.lang.pick("已保存到我的模型库", "Saved to My Models"),
                    meta.name
                );
            }
            Err(e) => {
                self.status_msg = format!("{}: {e}", self.lang.pick("保存失败", "Save failed"));
            }
        }
    }

    fn load_saved_model(&mut self, id: &str) {
        let Some(meta) = self.library.find(id).cloned() else {
            return;
        };
        let Ok(raw) = self.library.load_json(id) else {
            self.status_msg = self
                .lang
                .pick("读取已保存模型失败", "Failed to read saved model")
                .to_string();
            return;
        };

        self.running = false;
        let ok = match meta.realm {
            SavedRealm::Classical => {
                if self.classical_world.from_json_str(&raw, true).is_ok() {
                    self.realm = Realm::Classical;
                    self.classical_view.selection = ClassicalSelection::None;
                    self.classical_view.joint_first_pick = None;
                    self.classical_meta = WorkspaceMeta {
                        model_id: Some(meta.id.clone()),
                        model_name: meta.name.clone(),
                        dirty: false,
                    };
                    if let Ok(s) = self.classical_world.to_authored_json_string() {
                        self.classical_undo.reset(s);
                    }
                    true
                } else {
                    false
                }
            }
            SavedRealm::Relativity => {
                if self.rel_world.from_json_str(&raw).is_ok() {
                    self.rel_world.capture_authored_state();
                    self.realm = Realm::Relativity;
                    self.rel_view.selection = RelSelection::None;
                    self.rel_meta = WorkspaceMeta {
                        model_id: Some(meta.id.clone()),
                        model_name: meta.name.clone(),
                        dirty: false,
                    };
                    if let Ok(s) = self.rel_world.to_authored_json_string() {
                        self.rel_undo.reset(s);
                    }
                    true
                } else {
                    false
                }
            }
            SavedRealm::Quantum => {
                if self.quantum_world.from_json_str(&raw, true).is_ok() {
                    self.realm = Realm::Quantum;
                    self.quantum_view.selection = QuantumSelection::None;
                    self.quantum_meta = WorkspaceMeta {
                        model_id: Some(meta.id.clone()),
                        model_name: meta.name.clone(),
                        dirty: false,
                    };
                    if let Ok(s) = self.quantum_world.to_authored_json_string() {
                        self.quantum_undo.reset(s);
                    }
                    true
                } else {
                    false
                }
            }
        };

        if ok {
            self.model_picker_open = false;
            self.save_dialog_open = false;
            self.rename_target_id = None;
            self.more_tools_open = false;
            self.need_autofit = true;
            self.status_msg = format!(
                "{}: {}",
                self.lang.pick("已切换到模型", "Switched to"),
                meta.name
            );
        } else {
            self.status_msg = self
                .lang
                .pick("模型文件解析失败", "Failed to parse model file")
                .to_string();
        }
    }

    fn delete_saved_model(&mut self, id: &str) {
        let name = self
            .library
            .find(id)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        if self.library.delete(id).is_ok() {
            if self.classical_meta.model_id.as_deref() == Some(id) {
                self.classical_meta.model_id = None;
                self.classical_meta.dirty = true;
            }
            if self.rel_meta.model_id.as_deref() == Some(id) {
                self.rel_meta.model_id = None;
                self.rel_meta.dirty = true;
            }
            if self.quantum_meta.model_id.as_deref() == Some(id) {
                self.quantum_meta.model_id = None;
                self.quantum_meta.dirty = true;
            }
            if self.rename_target_id.as_deref() == Some(id) {
                self.rename_target_id = None;
            }
            self.status_msg = format!("{}: {name}", self.lang.pick("已删除模型", "Deleted"));
        }
    }

    fn open_phso_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Physics Origin Scene", &["phso", "json"])
            .pick_file()
        {
            if let Ok(raw) = std::fs::read_to_string(&path) {
                let stem = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if raw.contains("\"realm\": \"quantum\"")
                    || raw.contains("\"realm\":\"quantum\"")
                {
                    if self.quantum_world.from_json_str(&raw, true).is_ok() {
                        self.realm = Realm::Quantum;
                        self.quantum_view.selection = QuantumSelection::None;
                        self.quantum_meta = WorkspaceMeta {
                            model_id: None,
                            model_name: stem.clone(),
                            dirty: true,
                        };
                        if let Ok(s) = self.quantum_world.to_authored_json_string() {
                            self.quantum_undo.reset(s);
                        }
                        self.running = false;
                        self.need_autofit = true;
                        self.status_msg = format!(
                            "{} {} ({})",
                            self.lang.pick("已导入", "Imported"),
                            stem,
                            self.lang.pick("按 Ctrl+S 可存入模型库", "Ctrl+S to save in library")
                        );
                    }
                } else if raw.contains("\"realm\": \"relativity\"")
                    || raw.contains("\"realm\":\"relativity\"")
                {
                    if self.rel_world.from_json_str(&raw).is_ok() {
                        self.rel_world.capture_authored_state();
                        self.realm = Realm::Relativity;
                        self.rel_view.selection = RelSelection::None;
                        self.rel_meta = WorkspaceMeta {
                            model_id: None,
                            model_name: stem.clone(),
                            dirty: true,
                        };
                        if let Ok(s) = self.rel_world.to_authored_json_string() {
                            self.rel_undo.reset(s);
                        }
                        self.running = false;
                        self.need_autofit = true;
                        self.status_msg = format!(
                            "{} {} ({})",
                            self.lang.pick("已导入", "Imported"),
                            stem,
                            self.lang.pick("按 Ctrl+S 可存入模型库", "Ctrl+S to save in library")
                        );
                    }
                } else if self.classical_world.from_json_str(&raw, true).is_ok() {
                    self.realm = Realm::Classical;
                    self.classical_view.selection = ClassicalSelection::None;
                    self.classical_view.joint_first_pick = None;
                    self.classical_meta = WorkspaceMeta {
                        model_id: None,
                        model_name: stem.clone(),
                        dirty: true,
                    };
                    if let Ok(s) = self.classical_world.to_authored_json_string() {
                        self.classical_undo.reset(s);
                    }
                    self.running = false;
                    self.need_autofit = true;
                    self.status_msg = format!(
                        "{} {} ({})",
                        self.lang.pick("已导入", "Imported"),
                        stem,
                        self.lang.pick("按 Ctrl+S 可存入模型库", "Ctrl+S to save in library")
                    );
                }
            }
        }
    }

    fn export_phso_dialog(&mut self) {
        let default_name = {
            let n = self.current_meta().model_name.trim();
            if n.is_empty() {
                "my_model.phso".to_string()
            } else {
                format!("{n}.phso")
            }
        };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Physics Origin Scene", &["phso"])
            .set_file_name(&default_name)
            .save_file()
        {
            let res = match self.realm {
                Realm::Classical => self.classical_world.to_authored_json_string(),
                Realm::Relativity => self.rel_world.to_authored_json_string(),
                Realm::Quantum => self.quantum_world.to_authored_json_string(),
            };
            if let Ok(json) = res {
                let _ = std::fs::write(&path, json);
                self.status_msg = format!(
                    "{} {}",
                    self.lang.pick("已导出", "Exported"),
                    path.file_name().unwrap_or_default().to_string_lossy()
                );
            }
        }
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.model_picker_open = false;
            self.layers_popover_open = false;
            self.theme_picker_open = false;
            self.more_tools_open = false;
            self.save_dialog_open = false;
            self.rename_target_id = None;
            self.classical_view.joint_first_pick = None;
            self.quantum_view.context_menu = None;
            self.quantum_view.tool = QuantumTool::Select;
        }
        if ctx.wants_keyboard_input() || self.smoke.is_some() {
            return;
        }
        let (ctrl_s, ctrl_z, ctrl_y, ctrl_d) = ctx.input(|i| {
            let cmd = i.modifiers.command;
            let shift = i.modifiers.shift;
            (
                cmd && i.key_pressed(Key::S),
                cmd && !shift && i.key_pressed(Key::Z),
                cmd && (i.key_pressed(Key::Y) || (shift && i.key_pressed(Key::Z))),
                cmd && i.key_pressed(Key::D),
            )
        });
        if ctrl_s {
            self.trigger_quick_save();
            return;
        }
        if ctrl_z {
            self.perform_undo();
            return;
        }
        if ctrl_y {
            self.perform_redo();
            return;
        }
        if ctrl_d {
            self.duplicate_selected();
            return;
        }

        let mut deleted = false;
        let mut toggle_snap = false;
        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                self.running = !self.running;
            }
            if i.key_pressed(Key::R) {
                self.running = false;
                match self.realm {
                    Realm::Classical => self.classical_world.restore_authored_state(),
                    Realm::Relativity => self.rel_world.restore_authored_state(),
                    Realm::Quantum => self.quantum_world.restore_authored_state(),
                }
            }
            if i.key_pressed(Key::H) {
                self.need_autofit = true;
            }
            if i.key_pressed(Key::G) {
                toggle_snap = true;
            }
            if i.key_pressed(Key::V) {
                match self.realm {
                    Realm::Classical => {
                        self.classical_view.tool = ClassicalTool::Select;
                        self.classical_view.joint_first_pick = None;
                    }
                    Realm::Relativity => self.rel_view.tool = RelTool::Select,
                    Realm::Quantum => self.quantum_view.tool = QuantumTool::Select,
                }
            }
            if i.key_pressed(Key::I) {
                match self.realm {
                    Realm::Classical => self.classical_view.tool = ClassicalTool::Velocity,
                    Realm::Relativity => self.rel_view.tool = RelTool::Velocity,
                    Realm::Quantum => self.quantum_view.tool = QuantumTool::Momentum,
                }
            }
            if i.key_pressed(Key::F) {
                match self.realm {
                    Realm::Classical => self.classical_view.tool = ClassicalTool::Force,
                    Realm::Relativity => self.rel_view.tool = RelTool::Force,
                    Realm::Quantum => {}
                }
            }
            if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                match self.realm {
                    Realm::Classical => match self.classical_view.selection {
                        ClassicalSelection::Body(id) => {
                            self.classical_world.remove_body(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Field(id) => {
                            self.classical_world.remove_field(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::RaySource(id) => {
                            self.classical_world.remove_ray_source(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Constraint(id) => {
                            self.classical_world.remove_constraint(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Emitter(id) => {
                            self.classical_world.remove_emitter(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Absorber(id) => {
                            self.classical_world.remove_absorber(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Photogate(id) => {
                            self.classical_world.remove_photogate(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::Probe(id) => {
                            self.classical_world.remove_probe(id);
                            self.classical_view.selection = ClassicalSelection::None;
                            deleted = true;
                        }
                        ClassicalSelection::None => {}
                    },
                    Realm::Relativity => match self.rel_view.selection {
                        RelSelection::Body(id) => {
                            self.rel_world.remove_body(id);
                            self.rel_view.selection = RelSelection::None;
                            deleted = true;
                        }
                        RelSelection::Photon(id) => {
                            self.rel_world.remove_photon(id);
                            self.rel_view.selection = RelSelection::None;
                            deleted = true;
                        }
                        RelSelection::Field(id) => {
                            self.rel_world.remove_field(id);
                            self.rel_view.selection = RelSelection::None;
                            deleted = true;
                        }
                        RelSelection::Probe(id) => {
                            self.rel_world.remove_probe(id);
                            self.rel_view.selection = RelSelection::None;
                            deleted = true;
                        }
                        RelSelection::None => {}
                    },
                    Realm::Quantum => match self.quantum_view.selection {
                        QuantumSelection::Packet(id) => {
                            self.quantum_world.remove_packet(id);
                            self.quantum_view.selection = QuantumSelection::None;
                            deleted = true;
                        }
                        QuantumSelection::Potential(id) => {
                            self.quantum_world.remove_potential(id);
                            self.quantum_view.selection = QuantumSelection::None;
                            deleted = true;
                        }
                        QuantumSelection::Detector(id) => {
                            self.quantum_world.remove_detector(id);
                            self.quantum_view.selection = QuantumSelection::None;
                            deleted = true;
                        }
                        QuantumSelection::Probe(id) => {
                            self.quantum_world.remove_probe(id);
                            self.quantum_view.selection = QuantumSelection::None;
                            deleted = true;
                        }
                        QuantumSelection::None => {}
                    },
                }
            }
        });
        if toggle_snap {
            self.toggle_snap();
        }
        if deleted {
            self.record_mutation(self.realm);
        }
    }

    fn handle_smoke_capture(&mut self, ctx: &egui::Context) {
        let Some(ref sc) = self.smoke else {
            return;
        };
        let Some(ref out_path) = sc.capture_path else {
            if self.smoke_frame >= 4 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            self.smoke_frame += 1;
            ctx.request_repaint();
            return;
        };

        let captured = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(img) = captured {
            let w = img.size[0] as u32;
            let h = img.size[1] as u32;
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for p in &img.pixels {
                rgba.extend_from_slice(&p.to_srgba_unmultiplied());
            }
            if let Some(parent) = out_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Some(buf) = image::RgbaImage::from_raw(w, h, rgba) {
                let _ = buf.save(out_path);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        self.smoke_frame += 1;
        if self.smoke_frame == 4 && !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        ctx.request_repaint();
    }

    fn render_top_left_bar(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        egui::Area::new(egui::Id::new("floating_top_left"))
            .anchor(Align2::LEFT_TOP, [14.0, 12.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(10.0, 5.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(17.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::Atom, palette.accent);
                        let brand_title = match palette.chrome {
                            ThemeChrome::CrtScope => "PHSO-CRT",
                            ThemeChrome::Retro95 => "Physics Origin 95",
                            ThemeChrome::NervHex => "MAGI // PHSO",
                            _ => "Physics Origin",
                        };
                        ui.label(
                            RichText::new(brand_title)
                                .strong()
                                .size(13.0)
                                .color(palette.text),
                        );

                        vertical_hairline(ui, 24.0, palette);

                        let is_cl = self.realm == Realm::Classical;
                        let is_rel = self.realm == Realm::Relativity;
                        let is_qm = self.realm == Realm::Quantum;
                        let qm_tint = if palette.dark {
                            Color32::from_rgb(45, 212, 191)
                        } else {
                            Color32::from_rgb(13, 148, 136)
                        };
                        if pill_button(
                            ui,
                            Some(Icon::ClassicalGear),
                            self.lang.pick("经典力学", "Classical"),
                            is_cl,
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            self.switch_realm(Realm::Classical);
                        }
                        if pill_button(
                            ui,
                            Some(Icon::CosmosOrbit),
                            self.lang.pick("相对论", "Relativity"),
                            is_rel,
                            Some(palette.accent_secondary),
                            palette,
                        )
                        .clicked()
                        {
                            self.switch_realm(Realm::Relativity);
                        }
                        if pill_button(
                            ui,
                            Some(Icon::QuantumWave),
                            self.lang.pick("量子力学", "Quantum"),
                            is_qm,
                            Some(qm_tint),
                            palette,
                        )
                        .clicked()
                        {
                            self.switch_realm(Realm::Quantum);
                        }

                        vertical_hairline(ui, 24.0, palette);

                        let meta = self.current_meta();
                        let saved_total = self.library.entries().len();
                        let display_name = if meta.model_name.is_empty() {
                            if saved_total > 0 {
                                format!(
                                    "{} ({})",
                                    self.lang.pick("我的模型库 · 空白画布", "My Models · Blank"),
                                    saved_total
                                )
                            } else {
                                self.lang
                                    .pick("我的模型库 · 空白画布", "My Models · Blank")
                                    .to_string()
                            }
                        } else if meta.dirty {
                            format!("● {}", meta.model_name)
                        } else {
                            meta.model_name.clone()
                        };
                        let hover_full = format!(
                            "{} ({}: {})",
                            display_name,
                            self.lang.pick("已保存模型数", "Saved models"),
                            saved_total
                        );

                        let (rect, resp) =
                            ui.allocate_exact_size(EguiVec2::new(206.0, 28.0), Sense::click());
                        let hovered = resp.hovered();
                        let fill = if self.model_picker_open {
                            Color32::from_rgba_unmultiplied(
                                palette.accent.r(),
                                palette.accent.g(),
                                palette.accent.b(),
                                if palette.dark { 38 } else { 26 },
                            )
                        } else if hovered {
                            palette.surface_hover
                        } else if palette.chrome == ThemeChrome::Retro95 {
                            Color32::WHITE
                        } else {
                            palette.surface
                        };
                        let p = ui.painter();
                        let rnd = Rounding::same(palette.control_rounding);
                        p.rect_filled(rect, rnd, fill);
                        if palette.chrome == ThemeChrome::Retro95 {
                            paint_win95_bevel(p, rect, false);
                        } else if palette.chrome == ThemeChrome::ComicCel {
                            p.rect_stroke(
                                rect,
                                rnd,
                                Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)),
                            );
                        }
                        let font_m = if palette.mono_ui {
                            FontId::monospace(11.4)
                        } else {
                            FontId::proportional(12.0)
                        };
                        let right_reserve = if saved_total > 0 && !meta.model_name.is_empty() {
                            54.0
                        } else {
                            30.0
                        };
                        let fitted =
                            truncate_to_width(p, &display_name, &font_m, rect.width() - right_reserve);
                        p.text(
                            Pos2::new(rect.min.x + 10.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            fitted,
                            font_m,
                            palette.text,
                        );
                        if saved_total > 0 && !meta.model_name.is_empty() {
                            let badge_r = Rect::from_center_size(
                                Pos2::new(rect.max.x - 32.0, rect.center().y),
                                EguiVec2::new(22.0, 16.0),
                            );
                            p.rect_filled(
                                badge_r,
                                Rounding::same(8.0),
                                Color32::from_rgba_unmultiplied(
                                    palette.accent.r(),
                                    palette.accent.g(),
                                    palette.accent.b(),
                                    if palette.dark { 48 } else { 32 },
                                ),
                            );
                            p.text(
                                badge_r.center(),
                                Align2::CENTER_CENTER,
                                format!("{saved_total}"),
                                FontId::monospace(10.0),
                                palette.accent,
                            );
                        }
                        let chev = Rect::from_center_size(
                            Pos2::new(rect.max.x - 13.0, rect.center().y),
                            EguiVec2::splat(11.0),
                        );
                        paint_icon(p, chev, Icon::ChevronDown, palette.text_secondary);
                        if resp.on_hover_text(hover_full).clicked() {
                            self.model_picker_open = !self.model_picker_open;
                            if self.model_picker_open {
                                self.layers_popover_open = false;
                                self.theme_picker_open = false;
                                self.more_tools_open = false;
                                self.save_dialog_open = false;
                            }
                        }
                    });
                });
            });
    }

    fn render_model_picker_popover(
        &mut self,
        ctx: &egui::Context,
        palette: ThemePalette,
        viewport_h: f32,
    ) {
        if !self.model_picker_open {
            return;
        }
        let max_h = (viewport_h - 130.0).clamp(260.0, 560.0);
        let mut action_load: Option<String> = None;
        let mut action_delete: Option<String> = None;
        let mut action_rename_commit: Option<(String, String)> = None;
        let mut action_new_blank = false;
        let mut action_quick_save = false;
        let mut action_save_as = false;
        let mut action_import = false;
        let mut action_export = false;

        egui::Area::new(egui::Id::new("floating_model_library"))
            .anchor(Align2::LEFT_TOP, [14.0, 62.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(376.0);
                    ui.set_max_height(max_h);
                    retro95_titlebar(
                        ui,
                        self.lang.pick("我的自建模型库", "My Saved Models"),
                        palette,
                    );

                    ui.horizontal(|ui| {
                        let (sr, _) = ui.allocate_exact_size(EguiVec2::splat(14.0), Sense::hover());
                        paint_icon(ui.painter(), sr, Icon::Search, palette.text_muted);
                        let hint = self
                            .lang
                            .pick("搜索我保存的模型...", "Search my saved models...");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.model_search)
                                .hint_text(hint)
                                .desired_width(302.0),
                        );
                        if icon_button(
                            ui,
                            Icon::Close,
                            24.0,
                            false,
                            self.lang.pick("关闭 (Esc)", "Close (Esc)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.model_picker_open = false;
                        }
                    });
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if pill_button(
                            ui,
                            Some(Icon::Plus),
                            self.lang.pick("新建空白", "New Blank"),
                            false,
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            action_new_blank = true;
                        }
                        if pill_button(
                            ui,
                            Some(Icon::Save),
                            self.lang.pick("保存当前", "Save"),
                            self.current_meta().dirty,
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            action_quick_save = true;
                        }
                        if pill_button(
                            ui,
                            None,
                            self.lang.pick("另存为...", "Save As..."),
                            false,
                            Some(palette.accent_secondary),
                            palette,
                        )
                        .clicked()
                        {
                            action_save_as = true;
                        }
                    });
                    ui.add_space(5.0);

                    let all_cnt = self.library.entries().len();
                    let cl_cnt = self
                        .library
                        .entries()
                        .iter()
                        .filter(|e| e.realm == SavedRealm::Classical)
                        .count();
                    let rel_cnt = self
                        .library
                        .entries()
                        .iter()
                        .filter(|e| e.realm == SavedRealm::Relativity)
                        .count();
                    let qm_cnt = all_cnt.saturating_sub(cl_cnt + rel_cnt);
                    let qm_tint = if palette.dark {
                        Color32::from_rgb(45, 212, 191)
                    } else {
                        Color32::from_rgb(13, 148, 136)
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let all_lbl = format!("{} ({all_cnt})", self.lang.pick("全部", "All"));
                        let cl_lbl = format!("{} ({cl_cnt})", self.lang.pick("经典", "CL"));
                        let rel_lbl = format!("{} ({rel_cnt})", self.lang.pick("相对论", "REL"));
                        let qm_lbl = format!("{} ({qm_cnt})", self.lang.pick("量子", "QM"));
                        if pill_button(ui, None, &all_lbl, self.model_filter == ModelFilter::All, None, palette).clicked() {
                            self.model_filter = ModelFilter::All;
                        }
                        if pill_button(ui, None, &cl_lbl, self.model_filter == ModelFilter::Classical, None, palette).clicked() {
                            self.model_filter = ModelFilter::Classical;
                        }
                        if pill_button(ui, None, &rel_lbl, self.model_filter == ModelFilter::Relativity, Some(palette.accent_secondary), palette).clicked() {
                            self.model_filter = ModelFilter::Relativity;
                        }
                        if pill_button(ui, None, &qm_lbl, self.model_filter == ModelFilter::Quantum, Some(qm_tint), palette).clicked() {
                            self.model_filter = ModelFilter::Quantum;
                        }
                    });

                    hairline_sep(ui, palette);

                    let q = self.model_search.trim().to_ascii_lowercase();
                    let active_id = self.current_meta().model_id.clone();
                    let filtered: Vec<_> = self
                        .library
                        .entries()
                        .iter()
                        .filter(|e| {
                            let pass_realm = match self.model_filter {
                                ModelFilter::All => true,
                                ModelFilter::Classical => e.realm == SavedRealm::Classical,
                                ModelFilter::Relativity => e.realm == SavedRealm::Relativity,
                                ModelFilter::Quantum => e.realm == SavedRealm::Quantum,
                            };
                            pass_realm && (q.is_empty() || e.name.to_ascii_lowercase().contains(&q))
                        })
                        .cloned()
                        .collect();

                    egui::ScrollArea::vertical()
                        .max_height((max_h - 170.0).clamp(120.0, 340.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if filtered.is_empty() {
                                ui.add_space(18.0);
                                ui.vertical_centered(|ui| {
                                    let msg = if all_cnt == 0 {
                                        self.lang.pick(
                                            "还没有保存任何自建模型",
                                            "No saved custom models yet",
                                        )
                                    } else {
                                        self.lang.pick(
                                            "没有匹配的已保存模型",
                                            "No matching saved models",
                                        )
                                    };
                                    ui.label(RichText::new(msg).strong().size(12.2).color(palette.text_secondary));
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(self.lang.pick(
                                            "在画布搭建好物理模型后，点击「保存当前」或按 Ctrl+S 存入此处，即可随时一键切回来。",
                                            "Build any simulation on canvas, then press Ctrl+S or click Save to store it here for 1-click switching.",
                                        ))
                                        .size(11.0)
                                        .color(palette.text_muted),
                                    );
                                });
                                ui.add_space(16.0);
                            } else {
                                for entry in &filtered {
                                    let is_active = active_id.as_deref() == Some(entry.id.as_str())
                                        && Realm::from(entry.realm) == self.realm;
                                    let is_renaming =
                                        self.rename_target_id.as_deref() == Some(entry.id.as_str());

                                    if is_renaming {
                                        ui.horizontal(|ui| {
                                            let resp = ui.add(
                                                egui::TextEdit::singleline(&mut self.rename_buf)
                                                    .desired_width(274.0),
                                            );
                                            let enter = resp.lost_focus()
                                                && ui.input(|i| i.key_pressed(Key::Enter));
                                            if enter
                                                || icon_button(
                                                    ui,
                                                    Icon::Check,
                                                    24.0,
                                                    true,
                                                    self.lang.pick("确认重命名", "Confirm"),
                                                    palette,
                                                )
                                                .clicked()
                                            {
                                                action_rename_commit =
                                                    Some((entry.id.clone(), self.rename_buf.clone()));
                                            }
                                            if icon_button(
                                                ui,
                                                Icon::Close,
                                                24.0,
                                                false,
                                                self.lang.pick("取消", "Cancel"),
                                                palette,
                                            )
                                            .clicked()
                                            {
                                                self.rename_target_id = None;
                                            }
                                        });
                                        ui.add_space(3.0);
                                        continue;
                                    }

                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        let row_w = (ui.available_width() - 54.0).max(160.0);
                                        let (r, resp) = ui.allocate_exact_size(
                                            EguiVec2::new(row_w, 32.0),
                                            Sense::click(),
                                        );
                                        let fill = if is_active {
                                            Color32::from_rgba_unmultiplied(
                                                palette.accent.r(),
                                                palette.accent.g(),
                                                palette.accent.b(),
                                                if palette.dark { 42 } else { 28 },
                                            )
                                        } else if resp.hovered() {
                                            palette.surface_hover
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let p = ui.painter();
                                        p.rect_filled(r, Rounding::same(palette.control_rounding), fill);
                                        if is_active {
                                            p.rect_filled(
                                                Rect::from_min_size(
                                                    Pos2::new(r.min.x + 2.0, r.min.y + 6.0),
                                                    EguiVec2::new(3.0, r.height() - 12.0),
                                                ),
                                                Rounding::same(1.5),
                                                palette.accent,
                                            );
                                        }

                                        let (tag_txt, tag_col) = match entry.realm {
                                            SavedRealm::Classical => {
                                                (self.lang.pick("经典", "CL"), palette.accent)
                                            }
                                            SavedRealm::Relativity => {
                                                (self.lang.pick("相对论", "REL"), palette.accent_secondary)
                                            }
                                            SavedRealm::Quantum => (
                                                self.lang.pick("量子", "QM"),
                                                if palette.dark {
                                                    Color32::from_rgb(45, 212, 191)
                                                } else {
                                                    Color32::from_rgb(13, 148, 136)
                                                },
                                            ),
                                        };
                                        let tag_r = Rect::from_min_size(
                                            Pos2::new(r.min.x + 9.0, r.center().y - 8.5),
                                            EguiVec2::new(38.0, 17.0),
                                        );
                                        p.rect_filled(
                                            tag_r,
                                            Rounding::same(4.0),
                                            Color32::from_rgba_unmultiplied(
                                                tag_col.r(),
                                                tag_col.g(),
                                                tag_col.b(),
                                                if palette.dark { 36 } else { 24 },
                                            ),
                                        );
                                        p.text(
                                            tag_r.center(),
                                            Align2::CENTER_CENTER,
                                            tag_txt,
                                            FontId::proportional(9.8),
                                            tag_col,
                                        );

                                        let name_font = FontId::proportional(11.8);
                                        let fitted = truncate_to_width(
                                            p,
                                            &entry.name,
                                            &name_font,
                                            (row_w - 100.0).max(60.0),
                                        );
                                        p.text(
                                            Pos2::new(tag_r.max.x + 7.0, r.center().y),
                                            Align2::LEFT_CENTER,
                                            fitted,
                                            name_font,
                                            if is_active {
                                                palette.text
                                            } else {
                                                palette.text_secondary
                                            },
                                        );
                                        p.text(
                                            Pos2::new(r.max.x - 6.0, r.center().y),
                                            Align2::RIGHT_CENTER,
                                            format!(
                                                "{}{}",
                                                entry.object_count,
                                                self.lang.pick("项", " obj")
                                            ),
                                            FontId::monospace(10.0),
                                            palette.text_muted,
                                        );

                                        if resp
                                            .on_hover_text(format!(
                                                "{}: {}",
                                                self.lang.pick("点击切换到", "Click to switch to"),
                                                entry.name
                                            ))
                                            .clicked()
                                        {
                                            action_load = Some(entry.id.clone());
                                        }

                                        if icon_button(
                                            ui,
                                            Icon::Edit,
                                            24.0,
                                            false,
                                            self.lang.pick("重命名", "Rename"),
                                            palette,
                                        )
                                        .clicked()
                                        {
                                            self.rename_target_id = Some(entry.id.clone());
                                            self.rename_buf = entry.name.clone();
                                        }
                                        if icon_button(
                                            ui,
                                            Icon::Trash,
                                            24.0,
                                            false,
                                            self.lang.pick("删除模型", "Delete"),
                                            palette,
                                        )
                                        .clicked()
                                        {
                                            action_delete = Some(entry.id.clone());
                                        }
                                    });
                                    ui.add_space(2.0);
                                }
                            }
                        });

                    hairline_sep(ui, palette);
                    ui.horizontal(|ui| {
                        if pill_button(
                            ui,
                            Some(Icon::FolderOpen),
                            self.lang.pick("导入 .phso", "Import .phso"),
                            false,
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            action_import = true;
                        }
                        if pill_button(
                            ui,
                            Some(Icon::Export),
                            self.lang.pick("导出 .phso", "Export .phso"),
                            false,
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            action_export = true;
                        }
                    });
                });
            });

        if action_new_blank {
            self.new_blank_canvas();
        }
        if action_quick_save {
            self.trigger_quick_save();
        }
        if action_save_as {
            self.open_save_dialog(true);
        }
        if action_import {
            self.model_picker_open = false;
            self.open_phso_dialog();
        }
        if action_export {
            self.model_picker_open = false;
            self.export_phso_dialog();
        }
        if let Some((id, new_name)) = action_rename_commit {
            if self.library.rename(&id, &new_name).is_ok() {
                if self.classical_meta.model_id.as_deref() == Some(id.as_str()) {
                    self.classical_meta.model_name = new_name.trim().to_string();
                }
                if self.rel_meta.model_id.as_deref() == Some(id.as_str()) {
                    self.rel_meta.model_name = new_name.trim().to_string();
                }
                if self.quantum_meta.model_id.as_deref() == Some(id.as_str()) {
                    self.quantum_meta.model_name = new_name.trim().to_string();
                }
                self.rename_target_id = None;
                self.status_msg = format!(
                    "{}: {}",
                    self.lang.pick("已重命名为", "Renamed to"),
                    new_name.trim()
                );
            }
        }
        if let Some(id) = action_delete {
            self.delete_saved_model(&id);
        }
        if let Some(id) = action_load {
            self.load_saved_model(&id);
        }
    }

    fn render_save_modal(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        if !self.save_dialog_open {
            return;
        }
        let mut do_confirm = false;
        let mut do_cancel = false;
        egui::Area::new(egui::Id::new("floating_save_model_modal"))
            .anchor(Align2::CENTER_TOP, [0.0, 92.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(14.0, 12.0), |ui| {
                    ui.set_width(340.0);
                    let title = if self.save_dialog_as_new {
                        self.lang.pick("另存为新模型", "Save Model As")
                    } else {
                        self.lang.pick("保存到我的模型库", "Save to My Models")
                    };
                    retro95_titlebar(ui, title, palette);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(15.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::Save, palette.accent);
                        ui.label(RichText::new(title).strong().size(12.8).color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 22.0, false, "Esc", palette).clicked() {
                                do_cancel = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    let realm_str = match self.realm {
                        Realm::Classical => self.lang.pick("经典力学", "Classical"),
                        Realm::Relativity => self.lang.pick("相对论时空", "Relativity"),
                        Realm::Quantum => self.lang.pick("量子力学", "Quantum"),
                    };
                    ui.label(
                        RichText::new(format!(
                            "{}: {} · {} {}",
                            self.lang.pick("当前场景", "Scene"),
                            realm_str,
                            self.current_object_count(),
                            self.lang.pick("个物理对象", "objects")
                        ))
                        .size(11.0)
                        .color(palette.text_muted),
                    );
                    ui.add_space(6.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.save_name_buf)
                            .hint_text(self.lang.pick("输入自定义模型名称...", "Enter custom model name..."))
                            .desired_width(312.0),
                    );
                    if self.save_focus_requested {
                        resp.request_focus();
                        self.save_focus_requested = false;
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        do_confirm = true;
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if pill_button(
                                ui,
                                Some(Icon::Check),
                                self.lang.pick("保存", "Save"),
                                true,
                                None,
                                palette,
                            )
                            .clicked()
                            {
                                do_confirm = true;
                            }
                            if pill_button(
                                ui,
                                None,
                                self.lang.pick("取消", "Cancel"),
                                false,
                                None,
                                palette,
                            )
                            .clicked()
                            {
                                do_cancel = true;
                            }
                        });
                    });
                });
            });
        if do_cancel {
            self.save_dialog_open = false;
        } else if do_confirm {
            let name = self.save_name_buf.clone();
            let as_new = self.save_dialog_as_new;
            self.save_current_to_library(&name, as_new);
        }
    }

    fn render_top_right_bar(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        let can_undo = match self.realm {
            Realm::Classical => self.classical_undo.can_undo(),
            Realm::Relativity => self.rel_undo.can_undo(),
            Realm::Quantum => self.quantum_undo.can_undo(),
        };
        let can_redo = match self.realm {
            Realm::Classical => self.classical_undo.can_redo(),
            Realm::Relativity => self.rel_undo.can_redo(),
            Realm::Quantum => self.quantum_undo.can_redo(),
        };
        egui::Area::new(egui::Id::new("floating_top_right"))
            .anchor(Align2::RIGHT_TOP, [-14.0, 12.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(8.0, 5.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;

                        if icon_button(
                            ui,
                            Icon::Undo,
                            27.0,
                            false,
                            self.lang.pick("撤销 (Ctrl+Z)", "Undo (Ctrl+Z)"),
                            palette,
                        )
                        .clicked()
                            && can_undo
                        {
                            self.perform_undo();
                        }
                        if icon_button(
                            ui,
                            Icon::Redo,
                            27.0,
                            false,
                            self.lang.pick("重做 (Ctrl+Y)", "Redo (Ctrl+Y)"),
                            palette,
                        )
                        .clicked()
                            && can_redo
                        {
                            self.perform_redo();
                        }
                        if icon_button(
                            ui,
                            Icon::Copy,
                            27.0,
                            false,
                            self.lang.pick("复制选中对象 (Ctrl+D)", "Duplicate Selected (Ctrl+D)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.duplicate_selected();
                        }
                        if icon_button(
                            ui,
                            Icon::MagnetSnap,
                            27.0,
                            self.settings.snap_to_grid,
                            self.lang.pick("网格吸附 (G · 按住 Shift 临时跳过)", "Grid Snap (G · Shift bypass)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.toggle_snap();
                        }

                        vertical_hairline(ui, 22.0, palette);

                        if icon_button(
                            ui,
                            Icon::Plus,
                            27.0,
                            false,
                            self.lang.pick("新建空白画布", "New Empty Canvas"),
                            palette,
                        )
                        .clicked()
                        {
                            self.new_blank_canvas();
                        }
                        if icon_button(
                            ui,
                            Icon::Save,
                            27.0,
                            self.current_meta().dirty,
                            self.lang.pick("保存到我的模型库 (Ctrl+S)", "Save to My Models (Ctrl+S)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.trigger_quick_save();
                        }
                        if icon_button(
                            ui,
                            Icon::FolderOpen,
                            27.0,
                            false,
                            self.lang.pick("导入场景 (.phso)", "Import Scene (.phso)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.open_phso_dialog();
                        }
                        if icon_button(
                            ui,
                            Icon::Export,
                            27.0,
                            false,
                            self.lang.pick("导出场景 (.phso)", "Export Scene (.phso)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.export_phso_dialog();
                        }

                        vertical_hairline(ui, 22.0, palette);

                        if icon_button(
                            ui,
                            Icon::FitView,
                            27.0,
                            false,
                            self.lang.pick("居中自适应视角 (H)", "Fit View (H)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.need_autofit = true;
                        }
                        if icon_button(
                            ui,
                            Icon::ScopeChart,
                            27.0,
                            self.scope.visible,
                            self.lang.pick("实时示波器", "Oscilloscope"),
                            palette,
                        )
                        .clicked()
                        {
                            self.scope.visible = !self.scope.visible;
                        }
                        if icon_button(
                            ui,
                            Icon::PanelRight,
                            27.0,
                            self.inspector_open,
                            self.lang.pick("折叠 / 展开属性面板", "Toggle Inspector"),
                            palette,
                        )
                        .clicked()
                        {
                            self.inspector_open = !self.inspector_open;
                        }

                        vertical_hairline(ui, 22.0, palette);

                        let quick_icon = if palette.dark { Icon::ThemeLight } else { Icon::ThemeDark };
                        let quick_tip = if palette.dark {
                            self.lang.pick("快速切换浅色默认 (F · 瑞士纯白)", "Quick Switch to Default Light (Swiss White)")
                        } else {
                            self.lang.pick("快速切换深色默认 (A · 极简纯黑)", "Quick Switch to Default Dark (Pure Carbon)")
                        };
                        if icon_button(ui, quick_icon, 27.0, false, quick_tip, palette).clicked() {
                            let target = if palette.dark {
                                ThemeKind::SwissWhite
                            } else {
                                ThemeKind::PureCarbon
                            };
                            self.set_theme(target, ctx);
                        }

                        let cur_meta = self.theme.meta();
                        let theme_studio_tip = format!(
                            "{}: {} · {}",
                            self.lang.pick("主题风格设置 (12套)", "Theme Studio (12 Themes)"),
                            cur_meta.code,
                            self.lang.pick(cur_meta.zh_name, cur_meta.en_name),
                        );
                        if icon_button(
                            ui,
                            Icon::Palette,
                            27.0,
                            self.theme_picker_open,
                            &theme_studio_tip,
                            palette,
                        )
                        .clicked()
                        {
                            self.theme_picker_open = !self.theme_picker_open;
                            if self.theme_picker_open {
                                self.model_picker_open = false;
                                self.layers_popover_open = false;
                                self.more_tools_open = false;
                                self.save_dialog_open = false;
                            }
                        }

                        if pill_button(ui, None, self.lang.pick("EN", "中"), false, None, palette)
                            .on_hover_text(self.lang.pick("Switch to English", "切换为中文"))
                            .clicked()
                        {
                            self.toggle_lang();
                        }
                    });
                });
            });
    }

    fn render_theme_picker_popover(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        if !self.theme_picker_open {
            return;
        }
        let mut chosen: Option<ThemeKind> = None;
        egui::Area::new(egui::Id::new("floating_theme_studio"))
            .anchor(Align2::RIGHT_TOP, [-14.0, 64.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(342.0);
                    retro95_titlebar(ui, self.lang.pick("主题与视觉风格设置", "Theme Studio Settings"), palette);

                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(15.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::Palette, palette.accent);
                        ui.label(
                            RichText::new(self.lang.pick("主题风格设置 · 12 套 (自动记忆)", "Theme Studio · 12 Themes (Persisted)"))
                                .strong()
                                .size(12.3)
                                .color(palette.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 22.0, false, self.lang.pick("关闭 (Esc)", "Close (Esc)"), palette).clicked() {
                                self.theme_picker_open = false;
                            }
                        });
                    });
                    hairline_sep(ui, palette);

                    let groups: &[(ThemeCategory, &str, &str)] = &[
                        (ThemeCategory::Default, "默认双主题 (A / F)", "DEFAULT THEMES"),
                        (ThemeCategory::Curated, "精选配色 (G / I / K / M)", "CURATED PALETTES"),
                        (ThemeCategory::TotalConversion, "总改级特殊主题 (T1 ~ T6)", "TOTAL-CONVERSION THEMES"),
                    ];

                    for (g_idx, &(cat, zh, en)) in groups.iter().enumerate() {
                        if g_idx > 0 {
                            ui.add_space(6.0);
                        }
                        section_caption(ui, self.lang.pick(zh, en), palette);
                        let items: Vec<_> = ALL_THEMES.iter().filter(|m| m.category == cat).collect();
                        for pair in items.chunks(2) {
                            ui.columns(2, |cols| {
                                for (ci, meta) in pair.iter().enumerate() {
                                    let tp = meta.kind.palette();
                                    let active = self.theme == meta.kind;
                                    let ui_c = &mut cols[ci];
                                    let w = ui_c.available_width();
                                    let (r, resp) = ui_c.allocate_exact_size(EguiVec2::new(w, 34.0), Sense::click());
                                    let p = ui_c.painter();
                                    let rnd = Rounding::same(palette.card_rounding);
                                    let fill = if active {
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
                                    p.rect_filled(r, rnd, fill);
                                    if active {
                                        p.rect_stroke(r, rnd, Stroke::new(1.3_f32, palette.accent));
                                    } else if palette.chrome == ThemeChrome::ComicCel {
                                        p.rect_stroke(r, rnd, Stroke::new(1.5_f32, Color32::from_rgb(17, 17, 17)));
                                    }

                                    let sc = Pos2::new(r.min.x + 15.0, r.center().y);
                                    p.circle_filled(sc, 7.5, tp.bg_canvas);
                                    p.circle_stroke(sc, 7.5, Stroke::new(2.0_f32, tp.accent));
                                    p.circle_filled(sc, 2.6, tp.accent_secondary);

                                    let title = format!("{} {}", meta.code, self.lang.pick(meta.zh_name, meta.en_name));
                                    p.text(
                                        Pos2::new(r.min.x + 28.0, r.center().y),
                                        Align2::LEFT_CENTER,
                                        title,
                                        FontId::proportional(11.3),
                                        if active { palette.text } else { palette.text_secondary },
                                    );
                                    if resp.clicked() {
                                        chosen = Some(meta.kind);
                                    }
                                }
                            });
                            ui.add_space(3.0);
                        }
                    }
                });
            });
        if let Some(next) = chosen {
            self.set_theme(next, ctx);
        }
    }

    fn render_left_icon_dock(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        let btn_sz = 26.0;
        egui::Area::new(egui::Id::new("floating_left_dock"))
            .anchor(Align2::LEFT_TOP, [14.0, 64.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(6.0, 6.0), |ui| {
                    ui.set_width(30.0);
                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        match self.realm {
                            Realm::Classical => {
                                if icon_button(
                                    ui,
                                    Icon::Cursor,
                                    btn_sz,
                                    self.classical_view.tool == ClassicalTool::Select,
                                    self.lang.pick("选择 / 拖拽 (V)", "Select / Move (V)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.classical_view.tool = ClassicalTool::Select;
                                    self.classical_view.joint_first_pick = None;
                                }
                                dock_divider(ui, palette);

                                let body_tools: &[(ClassicalTool, Icon, &str, &str)] = &[
                                    (ClassicalTool::Box, Icon::Box, "矩形刚体", "Box Body"),
                                    (ClassicalTool::Circle, Icon::Circle, "圆球刚体", "Circle Body"),
                                    (ClassicalTool::Particle, Icon::Particle, "理想质点", "Point Particle"),
                                    (ClassicalTool::Wedge, Icon::Wedge, "斜面劈块", "Wedge Ramp"),
                                    (ClassicalTool::Arc, Icon::ArcTrack, "圆弧轨道", "Arc Track"),
                                    (ClassicalTool::Conveyor, Icon::Conveyor, "传送带", "Conveyor Belt"),
                                    (ClassicalTool::FieldZone, Icon::EmField, "电磁场区域", "EM Field Zone"),
                                    (ClassicalTool::RaySource, Icon::RayLight, "光学光源", "Optical Ray Source"),
                                ];
                                for &(t, ic, zh, en) in body_tools {
                                    if icon_button(ui, ic, btn_sz, self.classical_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.classical_view.tool = t;
                                        self.classical_view.joint_first_pick = None;
                                        self.more_tools_open = false;
                                    }
                                }
                                dock_divider(ui, palette);

                                let joint_tools: &[(ClassicalTool, Icon, &str, &str)] = &[
                                    (ClassicalTool::Pin, Icon::PinJoint, "铰链支座 (点1物固定/点2物铰接)", "Pin Joint"),
                                    (ClassicalTool::Rod, Icon::RigidRod, "双向刚杆 (两点点击)", "Rigid Rod"),
                                    (ClassicalTool::Rope, Icon::Rope, "单向轻绳 (两点点击)", "Ideal Rope"),
                                    (ClassicalTool::Spring, Icon::Spring, "胡克弹簧 (两点点击)", "Hooke Spring"),
                                    (ClassicalTool::Prismatic, Icon::Prismatic, "直线导轨", "Prismatic Guide"),
                                ];
                                for &(t, ic, zh, en) in joint_tools {
                                    if icon_button(ui, ic, btn_sz, self.classical_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.classical_view.tool = t;
                                        self.classical_view.joint_first_pick = None;
                                        self.more_tools_open = false;
                                    }
                                }
                                dock_divider(ui, palette);

                                // Expanded Lab Apparatus Flyout Button (Polygon/Prism, Pulley, Weld, Gear, Wind, Central Force, Emitter, GasGrid, Absorber, Photogate, Probe)
                                let extra_active =
                                    self.more_tools_open || is_extra_classical_tool(self.classical_view.tool);
                                if icon_button(
                                    ui,
                                    Icon::MoreGrid,
                                    btn_sz,
                                    extra_active,
                                    self.lang.pick(
                                        "扩展实验室元件库 (三棱镜/滑轮/焊接/齿轮/风场/中心场/发射器/气体/吸收板/光电门/探针)",
                                        "Lab Apparatus Flyout (Prism, Pulley, Weld, Gear, Wind, Central, Emitter, Gas, Absorber, Photogate, Probe)",
                                    ),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.more_tools_open = !self.more_tools_open;
                                    if self.more_tools_open {
                                        self.model_picker_open = false;
                                        self.layers_popover_open = false;
                                        self.theme_picker_open = false;
                                        self.save_dialog_open = false;
                                    }
                                }
                                dock_divider(ui, palette);

                                if icon_button(
                                    ui,
                                    Icon::VelocityVec,
                                    btn_sz,
                                    self.classical_view.tool == ClassicalTool::Velocity,
                                    self.lang.pick("拖拽初速度矢量 (I)", "Drag Velocity (I)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.classical_view.tool = ClassicalTool::Velocity;
                                    self.more_tools_open = false;
                                }
                                if icon_button(
                                    ui,
                                    Icon::ForceBolt,
                                    btn_sz,
                                    self.classical_view.tool == ClassicalTool::Force,
                                    self.lang.pick("拖拽施加外力 (F)", "Drag Force (F)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.classical_view.tool = ClassicalTool::Force;
                                    self.more_tools_open = false;
                                }
                            }
                            Realm::Relativity => {
                                if icon_button(
                                    ui,
                                    Icon::Cursor,
                                    btn_sz,
                                    self.rel_view.tool == RelTool::Select,
                                    self.lang.pick("选择 / 拖拽 (V)", "Select / Move (V)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.rel_view.tool = RelTool::Select;
                                }
                                dock_divider(ui, palette);

                                let rel_tools: &[(RelTool, Icon, &str, &str)] = &[
                                    (RelTool::BlackHole, Icon::BlackHole, "史瓦西黑洞", "Schwarzschild BH"),
                                    (RelTool::KerrBh, Icon::KerrSpin, "克尔自旋黑洞", "Kerr Spinning BH"),
                                    (RelTool::Star, Icon::StarProbe, "恒星探针", "Test Star"),
                                    (RelTool::Starship, Icon::Starship, "相对论星舰", "Starship"),
                                    (RelTool::Electron, Icon::Electron, "自由电子", "Free Electron"),
                                    (RelTool::Clock, Icon::Clock, "原子钟", "Atomic Clock"),
                                    (RelTool::Photon, Icon::Photon, "单光子", "Single Photon"),
                                    (RelTool::PhotonBeam, Icon::PhotonBeam, "平行光子束阵列 (7束 · 透镜/延迟)", "Parallel Photon Beam Array (7 rays)"),
                                    (RelTool::Galaxy, Icon::Galaxy, "共动星系", "Comoving Galaxy"),
                                    (RelTool::FieldZone, Icon::EmField, "相对论局部电磁场区 (质谱/回旋)", "Localized Relativistic EM Zone"),
                                    (RelTool::Probe, Icon::Probe, "时空度规/场强探针 (α/z/ω)", "Spacetime Metric & Field Probe"),
                                ];
                                for &(t, ic, zh, en) in rel_tools {
                                    if icon_button(ui, ic, btn_sz, self.rel_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.rel_view.tool = t;
                                    }
                                }
                                dock_divider(ui, palette);

                                if icon_button(
                                    ui,
                                    Icon::VelocityVec,
                                    btn_sz,
                                    self.rel_view.tool == RelTool::Velocity,
                                    self.lang.pick("初速度 (I · Shift 圆轨道吸附)", "Velocity (I · Shift Circular)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.rel_view.tool = RelTool::Velocity;
                                }
                                if icon_button(
                                    ui,
                                    Icon::ForceBolt,
                                    btn_sz,
                                    self.rel_view.tool == RelTool::Force,
                                    self.lang.pick("施加外力 (F)", "Applied Force (F)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.rel_view.tool = RelTool::Force;
                                }
                            }
                            Realm::Quantum => {
                                if icon_button(
                                    ui,
                                    Icon::Cursor,
                                    btn_sz,
                                    self.quantum_view.tool == QuantumTool::Select,
                                    self.lang.pick("选择 / 拖拽 (V)", "Select / Move (V)"),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.quantum_view.tool = QuantumTool::Select;
                                }
                                dock_divider(ui, palette);

                                let wave_tools: &[(QuantumTool, Icon, &str, &str)] = &[
                                    (QuantumTool::GaussianPacket, Icon::QuantumWave, "高斯波包 (Gaussian Wavepacket)", "Gaussian Wavepacket"),
                                    (QuantumTool::HermiteMode, Icon::HermiteMode, "厄米本征态 |nx,ny>", "Hermite Eigenmode"),
                                ];
                                for &(t, ic, zh, en) in wave_tools {
                                    if icon_button(ui, ic, btn_sz, self.quantum_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.quantum_view.tool = t;
                                    }
                                }
                                dock_divider(ui, palette);

                                let pot_tools: &[(QuantumTool, Icon, &str, &str)] = &[
                                    (QuantumTool::SlitWall, Icon::DoubleSlit, "双缝 / 多缝衍射挡板", "Double-Slit Wall"),
                                    (QuantumTool::Barrier, Icon::Barrier, "量子隧穿势垒", "Tunneling Barrier"),
                                    (QuantumTool::HarmonicWell, Icon::HarmonicWell, "二维谐振子势阱", "2D Harmonic Well"),
                                    (QuantumTool::DoubleWell, Icon::DoubleWell, "对称双势阱 (隧穿分裂)", "Double Well"),
                                    (QuantumTool::AbSolenoid, Icon::AbSolenoid, "AB 磁通螺线管 (阿哈罗诺夫-玻姆)", "Aharonov-Bohm Solenoid"),
                                    (QuantumTool::SternGerlach, Icon::SternGerlach, "施特恩-格拉赫梯度磁体 (自旋-1/2)", "Stern-Gerlach Magnet"),
                                ];
                                for &(t, ic, zh, en) in pot_tools {
                                    if icon_button(ui, ic, btn_sz, self.quantum_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.quantum_view.tool = t;
                                        self.more_tools_open = false;
                                    }
                                }
                                let q_extra_active =
                                    self.more_tools_open || is_extra_quantum_tool(self.quantum_view.tool);
                                if icon_button(
                                    ui,
                                    Icon::MoreGrid,
                                    btn_sz,
                                    q_extra_active,
                                    self.lang.pick(
                                        "更多量子势场 (库仑原子核 / 圆形量子点 / 匀强力场斜坡 / 周期晶格)",
                                        "More Quantum Potentials (Coulomb Atom, Quantum Dot, Linear Slope, Crystal Lattice)",
                                    ),
                                    palette,
                                )
                                .clicked()
                                {
                                    self.more_tools_open = !self.more_tools_open;
                                    if self.more_tools_open {
                                        self.model_picker_open = false;
                                        self.layers_popover_open = false;
                                        self.theme_picker_open = false;
                                        self.save_dialog_open = false;
                                    }
                                }
                                dock_divider(ui, palette);

                                let meas_tools: &[(QuantumTool, Icon, &str, &str)] = &[
                                    (QuantumTool::Detector, Icon::DetectorScreen, "干涉条纹探测屏", "Interference Detector"),
                                    (QuantumTool::Probe, Icon::Probe, "区域概率与概率流探针 (P_Ω / J)", "Probability & Current Probe"),
                                    (QuantumTool::Momentum, Icon::VelocityVec, "拖拽波包动量波矢 k (I)", "Drag Wavevector k (I)"),
                                ];
                                for &(t, ic, zh, en) in meas_tools {
                                    if icon_button(ui, ic, btn_sz, self.quantum_view.tool == t, self.lang.pick(zh, en), palette).clicked() {
                                        self.quantum_view.tool = t;
                                        self.more_tools_open = false;
                                    }
                                }
                            }
                        }

                        dock_divider(ui, palette);
                        if icon_button(
                            ui,
                            Icon::Layers,
                            btn_sz,
                            self.layers_popover_open,
                            self.lang.pick("显示图层设置", "Canvas Layers"),
                            palette,
                        )
                        .clicked()
                        {
                            self.layers_popover_open = !self.layers_popover_open;
                            // Quantum Extra Potentials Flyout Palette (Coulomb Atom, Quantum Dot, Linear Slope, Crystal Lattice)
        if self.realm == Realm::Quantum && self.more_tools_open {
            egui::Area::new(egui::Id::new("floating_quantum_more_tools"))
                .anchor(Align2::LEFT_TOP, [66.0, 260.0])
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                        ui.set_width(276.0);
                        retro95_titlebar(ui, self.lang.pick("更多量子势场", "More Quantum Potentials"), palette);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(self.lang.pick("原子核 / 量子点 / 晶格 / 斜坡势", "Atoms, Dots, Lattices & Slopes"))
                                    .strong()
                                    .size(12.0)
                                    .color(palette.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, 20.0, false, "Esc", palette).clicked() {
                                    self.more_tools_open = false;
                                }
                            });
                        });
                        hairline_sep(ui, palette);

                        let items: &[(QuantumTool, Icon, &str, &str)] = &[
                            (QuantumTool::CoulombWell, Icon::CoulombAtom, "库仑原子核势", "Coulomb Atom"),
                            (QuantumTool::CircularWell, Icon::Circle, "圆形量子点阱", "Quantum Dot"),
                            (QuantumTool::LinearSlope, Icon::WindField, "匀强外力斜坡", "Linear Slope"),
                            (QuantumTool::Lattice, Icon::GasGrid, "二维周期晶格", "Crystal Lattice"),
                        ];
                        for row in items.chunks(2) {
                            ui.columns(2, |cols| {
                                for (ci, &(tool, icon, zh, en)) in row.iter().enumerate() {
                                    if pill_button(
                                        &mut cols[ci],
                                        Some(icon),
                                        self.lang.pick(zh, en),
                                        self.quantum_view.tool == tool,
                                        None,
                                        palette,
                                    )
                                    .clicked()
                                    {
                                        self.quantum_view.tool = tool;
                                        self.more_tools_open = false;
                                    }
                                }
                            });
                            ui.add_space(3.0);
                        }
                    });
                });
        }

        if self.layers_popover_open {
                                self.model_picker_open = false;
                                self.theme_picker_open = false;
                                self.more_tools_open = false;
                                self.save_dialog_open = false;
                            }
                        }
                    });
                });
            });

        // Classical Lab Apparatus Flyout Palette
        if self.realm == Realm::Classical && self.more_tools_open {
            egui::Area::new(egui::Id::new("floating_classical_more_tools"))
                .anchor(Align2::LEFT_TOP, [66.0, 120.0])
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                        ui.set_width(284.0);
                        retro95_titlebar(ui, self.lang.pick("扩展实验室元件库", "Lab Apparatus Library"), palette);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(self.lang.pick("扩展物体 / 力场 / 约束 / 仪器", "Lab Apparatus & Fields"))
                                    .strong()
                                    .size(12.2)
                                    .color(palette.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, 20.0, false, "Esc", palette).clicked() {
                                    self.more_tools_open = false;
                                }
                            });
                        });
                        hairline_sep(ui, palette);

                        let groups: &[(&str, &str, &[(ClassicalTool, Icon, &str, &str)])] = &[
                            (
                                "几何与光学物体",
                                "GEOMETRY & OPTICS",
                                &[(ClassicalTool::Polygon, Icon::Polygon, "正多边形 / 三棱镜", "Polygon / Prism")],
                            ),
                            (
                                "高级运动学约束",
                                "ADVANCED JOINTS",
                                &[
                                    (ClassicalTool::Pulley, Icon::Pulley, "滑轮组 (2点)", "Pulley (2-click)"),
                                    (ClassicalTool::Weld, Icon::Weld, "刚性焊接", "Weld Joint"),
                                    (ClassicalTool::Gear, Icon::Gear, "齿轮传动 (2物)", "Gear (2 bodies)"),
                                ],
                            ),
                            (
                                "特殊力场与气流",
                                "SPECIAL FORCE FIELDS",
                                &[
                                    (ClassicalTool::WindField, Icon::WindField, "风洞 / 粘滞区", "Wind / Drag Field"),
                                    (ClassicalTool::CentralField, Icon::CentralField, "中心引力/势阱", "Central Force"),
                                ],
                            ),
                            (
                                "粒子源与探测仪器",
                                "EMITTERS & INSTRUMENTS",
                                &[
                                    (ClassicalTool::Emitter, Icon::Emitter, "粒子发射器", "Particle Emitter"),
                                    (ClassicalTool::GasGrid, Icon::GasGrid, "批量气体分子群", "12-Gas Lattice"),
                                    (ClassicalTool::Absorber, Icon::Absorber, "吸收探测板", "Absorber Sink"),
                                    (ClassicalTool::Photogate, Icon::Photogate, "光电门测速仪", "Photogate Timer"),
                                    (ClassicalTool::Probe, Icon::Probe, "实时场强探针", "Field Probe"),
                                ],
                            ),
                        ];

                        for (gi, &(gz, ge, items)) in groups.iter().enumerate() {
                            if gi > 0 {
                                ui.add_space(5.0);
                            }
                            section_caption(ui, self.lang.pick(gz, ge), palette);
                            for row in items.chunks(2) {
                                ui.columns(2, |cols| {
                                    for (ci, &(tool, icon, zh, en)) in row.iter().enumerate() {
                                        let active = self.classical_view.tool == tool;
                                        if pill_button(
                                            &mut cols[ci],
                                            Some(icon),
                                            self.lang.pick(zh, en),
                                            active,
                                            None,
                                            palette,
                                        )
                                        .clicked()
                                        {
                                            self.classical_view.tool = tool;
                                            self.classical_view.joint_first_pick = None;
                                            self.more_tools_open = false;
                                        }
                                    }
                                });
                                ui.add_space(3.0);
                            }
                        }
                    });
                });
        }

        // Quantum Extra Potentials Flyout Palette (Coulomb Atom, Quantum Dot, Linear Slope, Crystal Lattice)
        if self.realm == Realm::Quantum && self.more_tools_open {
            egui::Area::new(egui::Id::new("floating_quantum_more_tools"))
                .anchor(Align2::LEFT_TOP, [66.0, 260.0])
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                        ui.set_width(276.0);
                        retro95_titlebar(ui, self.lang.pick("更多量子势场", "More Quantum Potentials"), palette);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(self.lang.pick("原子核 / 量子点 / 晶格 / 斜坡势", "Atoms, Dots, Lattices & Slopes"))
                                    .strong()
                                    .size(12.0)
                                    .color(palette.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, 20.0, false, "Esc", palette).clicked() {
                                    self.more_tools_open = false;
                                }
                            });
                        });
                        hairline_sep(ui, palette);

                        let items: &[(QuantumTool, Icon, &str, &str)] = &[
                            (QuantumTool::CoulombWell, Icon::CoulombAtom, "库仑原子核势", "Coulomb Atom"),
                            (QuantumTool::CircularWell, Icon::Circle, "圆形量子点阱", "Quantum Dot"),
                            (QuantumTool::LinearSlope, Icon::WindField, "匀强外力斜坡", "Linear Slope"),
                            (QuantumTool::Lattice, Icon::GasGrid, "二维周期晶格", "Crystal Lattice"),
                        ];
                        for row in items.chunks(2) {
                            ui.columns(2, |cols| {
                                for (ci, &(tool, icon, zh, en)) in row.iter().enumerate() {
                                    if pill_button(
                                        &mut cols[ci],
                                        Some(icon),
                                        self.lang.pick(zh, en),
                                        self.quantum_view.tool == tool,
                                        None,
                                        palette,
                                    )
                                    .clicked()
                                    {
                                        self.quantum_view.tool = tool;
                                        self.more_tools_open = false;
                                    }
                                }
                            });
                            ui.add_space(3.0);
                        }
                    });
                });
        }

        if self.layers_popover_open {
            egui::Area::new(egui::Id::new("floating_layers_popover"))
                .anchor(Align2::LEFT_BOTTOM, [66.0, -72.0])
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                        ui.set_width(196.0);
                        ui.horizontal(|ui| {
                            section_caption(ui, self.lang.pick("画布显示图层", "CANVAS LAYERS"), palette);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, 20.0, false, self.lang.pick("关闭", "Close"), palette).clicked() {
                                    self.layers_popover_open = false;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        if sleek_toggle(
                            ui,
                            self.lang.pick("坐标网格吸附 (G)", "Snap to Grid (G)"),
                            &mut self.settings.snap_to_grid,
                            palette,
                        ) {
                            self.persist_settings();
                        }
                        match self.realm {
                            Realm::Classical => {
                                sleek_toggle(ui, self.lang.pick("工程坐标网格", "Coordinate Grid"), &mut self.classical_view.show_grid, palette);
                                sleek_toggle(ui, self.lang.pick("物体运动轨迹", "Motion Trails"), &mut self.classical_view.show_trails, palette);
                                sleek_toggle(ui, self.lang.pick("速度矢量箭", "Velocity Vectors"), &mut self.classical_view.show_velocity, palette);
                                sleek_toggle(ui, self.lang.pick("受力与张力标注", "Forces & Tensions"), &mut self.classical_view.show_forces, palette);
                                sleek_toggle(ui, self.lang.pick("质心标尺 (CoM)", "Center of Mass"), &mut self.classical_view.show_com, palette);
                            }
                            Realm::Relativity => {
                                sleek_toggle(ui, self.lang.pick("弯曲时空网格", "Spacetime Grid"), &mut self.rel_view.show_grid, palette);
                                sleek_toggle(ui, self.lang.pick("测地线轨迹", "Worldlines"), &mut self.rel_view.show_trails, palette);
                                sleek_toggle(ui, self.lang.pick("速度与外力箭", "Vectors"), &mut self.rel_view.show_vectors, palette);
                                sleek_toggle(ui, self.lang.pick("固有时读数", "Clock Readouts"), &mut self.rel_view.show_labels, palette);
                            }
                            Realm::Quantum => {
                                sleek_toggle(ui, self.lang.pick("量子坐标网格", "Quantum Grid"), &mut self.quantum_view.show_grid, palette);
                                sleek_toggle(ui, self.lang.pick("势能地形 V(x,y)", "Potential V(x,y)"), &mut self.quantum_view.show_potential, palette);
                                sleek_toggle(ui, self.lang.pick("元件轮廓与波矢", "Element Overlays"), &mut self.quantum_view.show_overlays, palette);
                                sleek_toggle(ui, self.lang.pick("埃伦费斯特质心 <x>", "Ehrenfest <x,y>"), &mut self.quantum_view.show_centroid, palette);
                                sleek_toggle(ui, self.lang.pick("概率流矢量场 J(x,y)", "Current Field J"), &mut self.quantum_view.show_current_field, palette);
                                sleek_toggle(ui, self.lang.pick("相位 / 自旋图例", "Color Legend"), &mut self.quantum_view.show_legend, palette);
                            }
                        }
                    });
                });
        }
    }

    fn render_right_inspector(&mut self, ctx: &egui::Context, palette: ThemePalette, viewport_h: f32) {
        if !self.inspector_open || self.theme_picker_open {
            return;
        }
        let max_h = (viewport_h - 134.0).max(240.0);
        let mut cl_mut = false;
        let mut rel_mut = false;
        let mut qm_mut = false;
        egui::Area::new(egui::Id::new("floating_right_inspector"))
            .anchor(Align2::RIGHT_TOP, [-14.0, 64.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(268.0);
                    ui.set_max_height(max_h);
                    match self.realm {
                        Realm::Classical => {
                            cl_mut = show_classical_inspector(
                                ui,
                                &mut self.classical_world,
                                &mut self.classical_view.selection,
                                palette,
                                self.lang,
                            );
                        }
                        Realm::Relativity => {
                            rel_mut = show_relativity_inspector(
                                ui,
                                &mut self.rel_world,
                                &mut self.rel_view.selection,
                                palette,
                                self.lang,
                            );
                        }
                        Realm::Quantum => {
                            qm_mut = show_quantum_inspector(
                                ui,
                                &mut self.quantum_world,
                                &mut self.quantum_view.selection,
                                &mut self.quantum_view.viz_mode,
                                &mut self.quantum_view.show_current_field,
                                &mut self.quantum_view.measure_seed,
                                self.running,
                                palette,
                                self.lang,
                            );
                        }
                    }
                });
            });
        if cl_mut {
            self.record_mutation(Realm::Classical);
        }
        if rel_mut {
            self.record_mutation(Realm::Relativity);
        }
        if qm_mut {
            self.record_mutation(Realm::Quantum);
        }
    }

    fn render_bottom_transport_dock(&mut self, ctx: &egui::Context, palette: ThemePalette) {
        egui::Area::new(egui::Id::new("floating_bottom_transport"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -14.0])
            .order(Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 6.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        if icon_button(
                            ui,
                            Icon::Reset,
                            28.0,
                            false,
                            self.lang.pick("重置到初始状态 (R)", "Reset (R)"),
                            palette,
                        )
                        .clicked()
                        {
                            self.running = false;
                            match self.realm {
                                Realm::Classical => self.classical_world.restore_authored_state(),
                                Realm::Relativity => self.rel_world.restore_authored_state(),
                                Realm::Quantum => self.quantum_world.restore_authored_state(),
                            }
                        }

                        let play_col = if self.running { palette.accent_secondary } else { palette.accent };
                        let (pr, presp) = ui.allocate_exact_size(EguiVec2::new(34.0, 28.0), Sense::click());
                        let prnd = Rounding::same(if palette.chrome == ThemeChrome::LiquidGlass {
                            14.0
                        } else {
                            palette.control_rounding
                        });
                        ui.painter().rect_filled(pr, prnd, play_col);
                        if palette.chrome == ThemeChrome::ComicCel {
                            ui.painter().rect_stroke(pr, prnd, Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)));
                        } else if palette.chrome == ThemeChrome::Retro95 {
                            paint_win95_bevel(ui.painter(), pr, true);
                        }
                        paint_icon(
                            ui.painter(),
                            pr.shrink2(EguiVec2::new(10.0, 7.0)),
                            if self.running { Icon::Pause } else { Icon::Play },
                            palette.play_fg,
                        );
                        if presp
                            .on_hover_text(if self.running {
                                self.lang.pick("暂停仿真 (Space)", "Pause (Space)")
                            } else {
                                self.lang.pick("运行仿真 (Space)", "Play (Space)")
                            })
                            .clicked()
                        {
                            self.running = !self.running;
                        }

                        if icon_button(
                            ui,
                            Icon::StepForward,
                            28.0,
                            false,
                            self.lang.pick("单步推进 1 帧", "Step 1 Frame"),
                            palette,
                        )
                        .clicked()
                        {
                            self.running = false;
                            let dt = (1.0 / 60.0) * self.speed_mult;
                            match self.realm {
                                Realm::Classical => self.classical_world.step(dt),
                                Realm::Relativity => self.rel_world.step(dt),
                                Realm::Quantum => self.quantum_world.step(dt),
                            }
                        }

                        vertical_hairline(ui, 22.0, palette);

                        for (spd, lbl) in [(0.5, "0.5×"), (1.0, "1×"), (2.0, "2×"), (4.0, "4×")] {
                            let active = (self.speed_mult - spd).abs() < 1e-3;
                            let (r, resp) = ui.allocate_exact_size(EguiVec2::new(30.0, 24.0), Sense::click());
                            let rnd = Rounding::same(palette.control_rounding);
                            let fill = if active {
                                if palette.chrome == ThemeChrome::ComicCel {
                                    palette.accent_secondary
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        palette.accent.r(),
                                        palette.accent.g(),
                                        palette.accent.b(),
                                        if palette.dark { 44 } else { 30 },
                                    )
                                }
                            } else if resp.hovered() {
                                palette.surface_hover
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().rect_filled(r, rnd, fill);
                            if active && palette.chrome == ThemeChrome::ComicCel {
                                ui.painter().rect_stroke(r, rnd, Stroke::new(1.5_f32, Color32::from_rgb(17, 17, 17)));
                            }
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                lbl,
                                FontId::monospace(10.5),
                                if active {
                                    if palette.chrome == ThemeChrome::ComicCel {
                                        Color32::from_rgb(17, 17, 17)
                                    } else {
                                        palette.accent
                                    }
                                } else {
                                    palette.text_secondary
                                },
                            );
                            if resp.clicked() {
                                self.speed_mult = spd;
                            }
                        }

                        vertical_hairline(ui, 22.0, palette);

                        match self.realm {
                            Realm::Classical => {
                                let max_i = self.classical_world.history.len().saturating_sub(1);
                                let mut cur_i = self.classical_world.history_index.min(max_i);
                                if max_i > 0 {
                                    if sleek_timeline_scrubber(ui, &mut cur_i, max_i, 128.0, palette) {
                                        self.running = false;
                                        self.classical_world.scrub_to_history_index(cur_i);
                                    }
                                    vertical_hairline(ui, 22.0, palette);
                                }
                                let dot_col = if self.running { palette.success } else { palette.text_muted };
                                let (dr, _) = ui.allocate_exact_size(EguiVec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dr.center(), 3.2, dot_col);
                                ui.label(
                                    RichText::new(format!(
                                        "{:.2}s · {:.1}kHz",
                                        self.classical_world.time,
                                        (self.classical_world.substeps * 60) as f64 / 1000.0,
                                    ))
                                    .monospace()
                                    .size(11.0)
                                    .color(palette.text_secondary),
                                );
                            }
                            Realm::Relativity => {
                                let max_i = self.rel_world.history.len().saturating_sub(1);
                                let mut cur_i = self.rel_world.history_index.max(0) as usize;
                                if max_i > 0 {
                                    if sleek_timeline_scrubber(ui, &mut cur_i, max_i, 128.0, palette) {
                                        self.running = false;
                                        self.rel_world.scrub_to_history_index(cur_i);
                                    }
                                    vertical_hairline(ui, 22.0, palette);
                                }
                                let dot_col = if self.running { palette.success } else { palette.text_muted };
                                let (dr, _) = ui.allocate_exact_size(EguiVec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dr.center(), 3.2, dot_col);
                                ui.label(
                                    RichText::new(format!(
                                        "{:.2} {} · DOPRI5",
                                        self.rel_world.time,
                                        self.rel_world.time_unit,
                                    ))
                                    .monospace()
                                    .size(11.0)
                                    .color(palette.text_secondary),
                                );
                            }
                            Realm::Quantum => {
                                let max_k = self.quantum_world.keyframes.len().saturating_sub(1);
                                let mut cur_k = self.quantum_world.keyframe_index.min(max_k);
                                if max_k > 0 {
                                    if sleek_timeline_scrubber(ui, &mut cur_k, max_k, 120.0, palette) {
                                        self.running = false;
                                        self.quantum_world.scrub_to_keyframe(cur_k);
                                    }
                                    vertical_hairline(ui, 22.0, palette);
                                }
                                let dot_col = if self.running { palette.success } else { palette.text_muted };
                                let (dr, _) = ui.allocate_exact_size(EguiVec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dr.center(), 3.2, dot_col);
                                ui.label(
                                    RichText::new(format!(
                                        "t={:.2} · FFT {}²",
                                        self.quantum_world.time,
                                        self.quantum_world.grid_n,
                                    ))
                                    .monospace()
                                    .size(11.0)
                                    .color(palette.text_secondary),
                                );
                            }
                        }
                    });
                });
            });
    }
}

impl eframe::App for PhysicsOriginApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let palette = self.theme.palette();
        let viewport_h = ctx.screen_rect().height();
        self.handle_hotkeys(ctx);

        if self.running {
            let dt = (1.0 / 60.0) * self.speed_mult;
            match self.realm {
                Realm::Classical => self.classical_world.step(dt),
                Realm::Relativity => self.rel_world.step(dt),
                Realm::Quantum => self.quantum_world.step(dt),
            }
            ctx.request_repaint();
        }

        // ==================== 1. FULL-BLEED 100% WEBGPU PHYSICS CANVAS ====================
        let mut canvas_cl_mut = false;
        let mut canvas_rel_mut = false;
        let mut canvas_qm_mut = false;
        let snap_on = self.settings.snap_to_grid;
        let snap_step = self.settings.snap_step;
        egui::CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                if self.need_autofit && rect.width() > 64.0 && rect.height() > 64.0 {
                    let right_pad = if self.inspector_open { 296.0 } else { 18.0 };
                    let vis_rect = Rect::from_min_max(
                        Pos2::new(rect.min.x + 68.0, rect.min.y + 62.0),
                        Pos2::new(
                            (rect.max.x - right_pad).max(rect.min.x + 140.0),
                            (rect.max.y - 68.0).max(rect.min.y + 140.0),
                        ),
                    );
                    match self.realm {
                        Realm::Classical => {
                            self.classical_view.auto_fit(&self.classical_world, vis_rect);
                            let dx = (vis_rect.center().x - rect.center().x) as f64;
                            let dy = (vis_rect.center().y - rect.center().y) as f64;
                            self.classical_view.cam_x -= dx / self.classical_view.scale;
                            self.classical_view.cam_y += dy / self.classical_view.scale;
                        }
                        Realm::Relativity => {
                            self.rel_view.auto_fit(&self.rel_world, vis_rect);
                            let dx = (vis_rect.center().x - rect.center().x) as f64;
                            let dy = (vis_rect.center().y - rect.center().y) as f64;
                            self.rel_view.cam_x -= dx / self.rel_view.scale;
                            self.rel_view.cam_y += dy / self.rel_view.scale;
                        }
                        Realm::Quantum => {
                            self.quantum_view.auto_fit(&self.quantum_world, vis_rect);
                            let dx = (vis_rect.center().x - rect.center().x) as f64;
                            let dy = (vis_rect.center().y - rect.center().y) as f64;
                            self.quantum_view.cam_x -= dx / self.quantum_view.scale;
                            self.quantum_view.cam_y += dy / self.quantum_view.scale;
                        }
                    }
                    self.need_autofit = false;
                }

                match self.realm {
                    Realm::Classical => {
                        canvas_cl_mut = self.classical_view.render_and_interact(
                            ui,
                            &mut self.classical_world,
                            palette,
                            self.lang,
                            self.running,
                            self.inspector_open,
                            snap_on,
                            snap_step,
                        );
                    }
                    Realm::Relativity => {
                        canvas_rel_mut = self.rel_view.render_and_interact(
                            ui,
                            &mut self.rel_world,
                            palette,
                            self.lang,
                            self.inspector_open,
                            snap_on,
                            snap_step,
                        );
                    }
                    Realm::Quantum => {
                        canvas_qm_mut = self.quantum_view.render_and_interact(
                            ui,
                            &mut self.quantum_world,
                            palette,
                            self.lang,
                            self.running,
                            self.inspector_open,
                            snap_on,
                            snap_step,
                        );
                    }
                }
            });
        if canvas_cl_mut {
            self.record_mutation(Realm::Classical);
        }
        if canvas_rel_mut {
            self.record_mutation(Realm::Relativity);
        }
        if canvas_qm_mut {
            self.record_mutation(Realm::Quantum);
        }

        // ==================== 2. FLOATING MULTI-CHROME STUDIO ISLANDS ====================
        self.render_top_left_bar(ctx, palette);
        self.render_top_right_bar(ctx, palette);
        self.render_left_icon_dock(ctx, palette);
        self.render_right_inspector(ctx, palette, viewport_h);
        self.render_bottom_transport_dock(ctx, palette);
        self.render_model_picker_popover(ctx, palette, viewport_h);
        self.render_save_modal(ctx, palette);
        self.render_theme_picker_popover(ctx, palette);

        match self.realm {
            Realm::Classical => self.scope.show_classical(
                ctx,
                &self.classical_world,
                self.inspector_open,
                palette,
                self.lang,
            ),
            Realm::Relativity => self.scope.show_relativity(
                ctx,
                &self.rel_world,
                self.inspector_open,
                palette,
                self.lang,
            ),
            Realm::Quantum => self.scope.show_quantum(
                ctx,
                &self.quantum_world,
                self.inspector_open,
                palette,
                self.lang,
            ),
        }

        if !self.status_msg.is_empty() {
            egui::Area::new(egui::Id::new("status_toast"))
                .anchor(Align2::CENTER_TOP, [0.0, 62.0])
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    show_island(ui, palette, None, Margin::symmetric(12.0, 5.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&self.status_msg).size(11.5).color(palette.text));
                            if icon_button(ui, Icon::Close, 18.0, false, "", palette).clicked() {
                                self.status_msg.clear();
                            }
                        });
                    });
                });
        }

        self.handle_smoke_capture(ctx);
    }
}
