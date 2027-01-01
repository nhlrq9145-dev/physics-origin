//! Persistent User Application Preferences (`%APPDATA%\Physics Origin RS\settings.json`).
//! Ensures selected theme (A/F/G/I/K/M/T1~T6), language, and grid-snap persist across restarts.

use crate::i18n::Lang;
use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_theme_code")]
    pub theme_code: String,
    #[serde(default = "default_lang_code")]
    pub lang_code: String,
    #[serde(default)]
    pub snap_to_grid: bool,
    #[serde(default = "default_snap_step")]
    pub snap_step: f64,
}

fn default_theme_code() -> String {
    "A".to_string()
}
fn default_lang_code() -> String {
    "zh".to_string()
}
fn default_snap_step() -> f64 {
    0.5
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_code: default_theme_code(),
            lang_code: default_lang_code(),
            snap_to_grid: false,
            snap_step: default_snap_step(),
        }
    }
}

impl AppSettings {
    pub fn default_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return PathBuf::from(appdata)
                    .join("Physics Origin RS")
                    .join("settings.json");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home)
                    .join(".physics-origin-rs")
                    .join("settings.json");
            }
        }
        PathBuf::from("settings.json")
    }

    pub fn load_default() -> Self {
        Self::load_from(&Self::default_path())
    }

    pub fn load_from(path: &Path) -> Self {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<Self>(&raw) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save_default(&self) {
        let _ = self.save_to(&Self::default_path());
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
            }
        }
        let raw = serde_json::to_string_pretty(self)
            .map_err(|e| format!("serialize settings failed: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, raw).map_err(|e| format!("write temp settings failed: {e}"))?;
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("commit settings failed: {e}")
        })
    }

    pub fn theme_kind(&self) -> ThemeKind {
        ThemeKind::from_cli(&self.theme_code).unwrap_or(ThemeKind::PureCarbon)
    }

    pub fn set_theme_kind(&mut self, kind: ThemeKind) {
        self.theme_code = kind.meta().code.to_string();
    }

    pub fn lang(&self) -> Lang {
        if self.lang_code.eq_ignore_ascii_case("en") {
            Lang::EnUs
        } else {
            Lang::ZhCn
        }
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang_code = match lang {
            Lang::ZhCn => "zh".to_string(),
            Lang::EnUs => "en".to_string(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ALL_THEMES;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn settings_persist_all_12_themes_lang_and_snap() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("phso_settings_test_{ts}.json"));

        for meta in ALL_THEMES {
            let mut s = AppSettings::default();
            s.set_theme_kind(meta.kind);
            s.set_lang(Lang::EnUs);
            s.snap_to_grid = true;
            s.snap_step = 0.25;
            s.save_to(&path).expect("save settings");

            let loaded = AppSettings::load_from(&path);
            assert_eq!(loaded.theme_kind(), meta.kind, "Theme {} did not round-trip", meta.code);
            assert_eq!(loaded.lang(), Lang::EnUs);
            assert!(loaded.snap_to_grid);
            assert!((loaded.snap_step - 0.25).abs() < 1e-12);
        }

        let _ = std::fs::remove_file(&path);
    }
}
