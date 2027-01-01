//! Persistent Local User Model Library (`%APPDATA%\Physics Origin RS\models\`).
//! Stores zero built-in presets — every entry is created, saved, renamed, switched, or deleted by the user.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedRealm {
    Classical,
    Relativity,
    Quantum,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedModelMeta {
    pub id: String,
    pub name: String,
    pub realm: SavedRealm,
    pub object_count: usize,
    pub updated_unix: u64,
    pub filename: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct LibraryIndexFile {
    version: u32,
    models: Vec<SavedModelMeta>,
}

pub struct ModelLibrary {
    dir: PathBuf,
    entries: Vec<SavedModelMeta>,
    seq: u64,
}

impl ModelLibrary {
    /// Open the user's persistent model library at `%APPDATA%\Physics Origin RS\models\`
    /// (falling back to `./user_models/` if APPDATA is unavailable).
    pub fn open_default() -> Self {
        let dir = default_models_dir();
        Self::open_in_dir(dir)
    }

    pub fn open_in_dir(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let mut lib = Self {
            dir,
            entries: Vec::new(),
            seq: 0,
        };
        lib.reload();
        lib
    }

    pub fn entries(&self) -> &[SavedModelMeta] {
        &self.entries
    }

    pub fn find(&self, id: &str) -> Option<&SavedModelMeta> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn reload(&mut self) {
        let idx_path = self.index_path();
        if let Ok(raw) = std::fs::read_to_string(&idx_path) {
            if let Ok(parsed) = serde_json::from_str::<LibraryIndexFile>(&raw) {
                self.entries = parsed
                    .models
                    .into_iter()
                    .filter(|m| self.dir.join(&m.filename).is_file())
                    .collect();
                self.sort_entries();
                return;
            }
        }
        self.entries.clear();
    }

    /// Save a brand-new user model into the library and persist both `<id>.phso` and `index.json`.
    pub fn save_new(
        &mut self,
        name: &str,
        realm: SavedRealm,
        json: &str,
        object_count: usize,
    ) -> Result<SavedModelMeta, String> {
        let clean_name = sanitize_display_name(name);
        if clean_name.is_empty() {
            return Err("Model name cannot be empty".to_string());
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| format!("create dir failed: {e}"))?;

        let now_ms = now_millis();
        self.seq = self.seq.wrapping_add(1);
        let id = format!("usr_{now_ms}_{}", self.seq);
        let filename = format!("{id}.phso");
        let file_path = self.dir.join(&filename);
        write_atomic(&file_path, json)?;

        let meta = SavedModelMeta {
            id,
            name: clean_name,
            realm,
            object_count,
            updated_unix: now_ms / 1000,
            filename,
        };
        self.entries.push(meta.clone());
        self.sort_entries();
        self.persist_index()?;
        Ok(meta)
    }

    /// Overwrite an existing saved model's `.phso` contents (and optionally its name/realm/count).
    pub fn overwrite(
        &mut self,
        id: &str,
        new_name: Option<&str>,
        realm: SavedRealm,
        json: &str,
        object_count: usize,
    ) -> Result<SavedModelMeta, String> {
        let Some(pos) = self.entries.iter().position(|e| e.id == id) else {
            let fallback = new_name.unwrap_or("未命名模型");
            return self.save_new(fallback, realm, json, object_count);
        };

        std::fs::create_dir_all(&self.dir).map_err(|e| format!("create dir failed: {e}"))?;
        let filename = self.entries[pos].filename.clone();
        let file_path = self.dir.join(&filename);
        write_atomic(&file_path, json)?;

        if let Some(n) = new_name {
            let clean = sanitize_display_name(n);
            if !clean.is_empty() {
                self.entries[pos].name = clean;
            }
        }
        self.entries[pos].realm = realm;
        self.entries[pos].object_count = object_count;
        self.entries[pos].updated_unix = now_millis() / 1000;
        let updated = self.entries[pos].clone();
        self.sort_entries();
        self.persist_index()?;
        Ok(updated)
    }

    pub fn load_json(&self, id: &str) -> Result<String, String> {
        let meta = self
            .find(id)
            .ok_or_else(|| format!("Saved model '{id}' not found"))?;
        let path = self.dir.join(&meta.filename);
        std::fs::read_to_string(&path).map_err(|e| format!("read model failed: {e}"))
    }

    pub fn rename(&mut self, id: &str, new_name: &str) -> Result<(), String> {
        let clean = sanitize_display_name(new_name);
        if clean.is_empty() {
            return Err("Model name cannot be empty".to_string());
        }
        let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) else {
            return Err(format!("Saved model '{id}' not found"));
        };
        entry.name = clean;
        entry.updated_unix = now_millis() / 1000;
        self.sort_entries();
        self.persist_index()
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let Some(pos) = self.entries.iter().position(|e| e.id == id) else {
            return Ok(());
        };
        let removed = self.entries.remove(pos);
        let file_path = self.dir.join(&removed.filename);
        let _ = std::fs::remove_file(&file_path);
        self.persist_index()
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join("index.json")
    }

    fn sort_entries(&mut self) {
        self.entries
            .sort_by(|a, b| b.updated_unix.cmp(&a.updated_unix).then_with(|| a.name.cmp(&b.name)));
    }

    fn persist_index(&self) -> Result<(), String> {
        let idx = LibraryIndexFile {
            version: 1,
            models: self.entries.clone(),
        };
        let raw = serde_json::to_string_pretty(&idx)
            .map_err(|e| format!("serialize library index failed: {e}"))?;
        write_atomic(&self.index_path(), &raw)
    }
}

fn default_models_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata)
                .join("Physics Origin RS")
                .join("models");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".physics-origin-rs")
                .join("models");
        }
    }
    PathBuf::from("user_models")
}

fn sanitize_display_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(64)
        .collect::<String>()
        .trim()
        .to_string()
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, content).map_err(|e| format!("write temp failed: {e}"))?;
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("commit file failed: {e}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_library_full_crud_persistence_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("phso_model_store_test_{}", now_millis()));
        let _ = std::fs::remove_dir_all(&tmp);

        {
            let mut lib = ModelLibrary::open_in_dir(tmp.clone());
            assert!(lib.entries().is_empty(), "Fresh library must have zero built-in models");

            let m1 = lib
                .save_new("我的双摆模型", SavedRealm::Classical, r#"{"app":"Physics Origin","bodies":[]}"#, 3)
                .expect("save classical");
            let m2 = lib
                .save_new("自建克尔黑洞", SavedRealm::Relativity, r#"{"app":"Physics Origin","realm":"relativity"}"#, 2)
                .expect("save relativity");
            let m3 = lib
                .save_new("自建量子双缝干涉", SavedRealm::Quantum, r#"{"app":"Physics Origin","realm":"quantum"}"#, 3)
                .expect("save quantum");

            assert_eq!(lib.entries().len(), 3);
            assert!(lib.load_json(&m1.id).unwrap().contains("Physics Origin"));
            assert!(lib.load_json(&m2.id).unwrap().contains("relativity"));
            assert!(lib.load_json(&m3.id).unwrap().contains("quantum"));

            lib.rename(&m1.id, "改进版拉格朗日双摆").unwrap();
            assert_eq!(lib.find(&m1.id).unwrap().name, "改进版拉格朗日双摆");

            lib.overwrite(&m1.id, None, SavedRealm::Classical, r#"{"app":"Physics Origin","v":2}"#, 5)
                .unwrap();
            assert!(lib.load_json(&m1.id).unwrap().contains(r#""v":2"#));
            assert_eq!(lib.find(&m1.id).unwrap().object_count, 5);
        }

        // Reopen from disk to prove persistence across restarts
        {
            let mut lib2 = ModelLibrary::open_in_dir(tmp.clone());
            assert_eq!(lib2.entries().len(), 3);
            let target_id = lib2
                .entries()
                .iter()
                .find(|e| e.name == "改进版拉格朗日双摆")
                .expect("persisted renamed model")
                .id
                .clone();
            assert_eq!(lib2.find(&target_id).unwrap().object_count, 5);

            lib2.delete(&target_id).unwrap();
            assert_eq!(lib2.entries().len(), 2);
            assert!(lib2.find(&target_id).is_none());
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
