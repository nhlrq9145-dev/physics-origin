//! Physics Origin RS v3.0.0 — Native Windows WebGPU Entrypoint & CLI Smoke-Test Harness.

#![cfg_attr(all(not(debug_assertions), not(test)), windows_subsystem = "windows")]

mod app;
mod classical_view;
mod gpu_renderer;
mod i18n;
mod icons;
mod inspector;
mod model_store;
mod oscilloscope;
mod quantum_view;
mod relativity_view;
mod settings;
mod theme;
mod widgets;

use app::{PhysicsOriginApp, Realm, SmokeConfig};
use eframe::egui;
use gpu_renderer::GpuFieldResources;
use std::path::PathBuf;
use theme::ThemeKind;

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../../../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn parse_smoke_args() -> Option<SmokeConfig> {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "--smoke-test") {
        return None;
    }
    let mut realm = Realm::Classical;
    let mut scene_path: Option<PathBuf> = None;
    let mut models_dir: Option<PathBuf> = None;
    let mut steps = 0usize;
    let mut capture_path: Option<PathBuf> = None;
    let mut theme_override: Option<ThemeKind> = None;
    let mut open_models = false;
    let mut open_more = false;
    let mut qm_current_field = false;
    let mut qm_scope_slice = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--realm" if i + 1 < args.len() => {
                if args[i + 1].eq_ignore_ascii_case("relativity") {
                    realm = Realm::Relativity;
                } else if args[i + 1].eq_ignore_ascii_case("quantum") {
                    realm = Realm::Quantum;
                }
                i += 2;
            }
            "--scene" if i + 1 < args.len() => {
                scene_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--models-dir" if i + 1 < args.len() => {
                models_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--steps" if i + 1 < args.len() => {
                if let Ok(s) = args[i + 1].parse::<usize>() {
                    steps = s;
                }
                i += 2;
            }
            "--capture" if i + 1 < args.len() => {
                capture_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--theme" if i + 1 < args.len() => {
                theme_override = ThemeKind::from_cli(&args[i + 1]);
                i += 2;
            }
            "--open-models" => {
                open_models = true;
                i += 1;
            }
            "--open-more" => {
                open_more = true;
                i += 1;
            }
            "--current-field" => {
                qm_current_field = true;
                i += 1;
            }
            "--scope-slice" => {
                qm_scope_slice = true;
                i += 1;
            }
            _ => i += 1,
        }
    }

    Some(SmokeConfig {
        realm,
        scene_path,
        models_dir,
        steps,
        capture_path,
        theme_override,
        open_models,
        open_more,
        qm_current_field,
        qm_scope_slice,
    })
}

fn main() -> eframe::Result<()> {
    let smoke = parse_smoke_args();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Physics Origin RS v3.0.0 — High-Precision Real-Time WebGPU Physics Studio")
        .with_inner_size([1440.0, 860.0])
        .with_min_inner_size([1024.0, 640.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let is_smoke = smoke.is_some();
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport,
        persist_window: !is_smoke,
        centered: true,
        window_builder: Some(Box::new(move |mut vb| {
            // Guard against Windows minimized-exit persisting (0,0) -> 64x64 tiny window!
            let bad_size = vb
                .inner_size
                .map(|s| s.x < 1024.0 || s.y < 640.0)
                .unwrap_or(true);
            if is_smoke || bad_size {
                vb = vb.with_inner_size([1440.0, 860.0]);
            }
            if is_smoke {
                vb = vb.with_position([80.0, 40.0]);
            }
            vb
        })),
        ..Default::default()
    };

    eframe::run_native(
        "Physics Origin RS",
        options,
        Box::new(move |cc| {
            if let Some(ref rs) = cc.wgpu_render_state {
                GpuFieldResources::init(rs);
            }
            Ok(Box::new(PhysicsOriginApp::new(cc, smoke)))
        }),
    )
}
