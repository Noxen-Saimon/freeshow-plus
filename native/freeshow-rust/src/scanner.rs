use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use napi::bindgen_prelude::*;
use napi_derive::napi;
use rayon::prelude::*;
use serde_json::Value;

#[napi(object)]
#[derive(Clone, Debug)]
pub struct ScannedShowMeta {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub timestamps_json: String,
    pub quick_access_json: String,
    pub origin: Option<String>,
    pub is_private: bool,
    pub is_locked: bool,
    pub has_content: bool,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct ScannedMediaEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: f64,
    pub modified_ms: f64,
    pub extension: String,
}

fn show_has_content(show_obj: &Value) -> bool {
    let has_layout_slides = show_obj
        .get("layouts")
        .and_then(|v| v.as_object())
        .map(|layouts| {
            layouts.values().any(|l| {
                l.get("slides")
                    .and_then(|s| s.as_array())
                    .map(|arr| !arr.is_empty())
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);

    if has_layout_slides {
        return true;
    }

    if let Some(slides) = show_obj.get("slides").and_then(|v| v.as_object()) {
        for slide in slides.values() {
            if let Some(items) = slide.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(lines) = item.get("lines").and_then(|v| v.as_array()) {
                        for line in lines {
                            if let Some(texts) = line.get("text").and_then(|v| v.as_array()) {
                                for t in texts {
                                    if t.get("value")
                                        .and_then(|v| v.as_str())
                                        .map(|s| !s.trim().is_empty())
                                        .unwrap_or(false)
                                    {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    false
}

fn parse_single_show_file(file_path: &Path) -> Option<ScannedShowMeta> {
    let file_name = file_path.file_name()?.to_str()?;
    if !file_name.ends_with(".show") || file_name.len() <= 5 {
        return None;
    }

    let raw = fs::read_to_string(file_path).ok()?;
    let parsed: Value = serde_json::from_str(&raw).ok()?;
    let arr = parsed.as_array()?;
    if arr.len() < 2 {
        return None;
    }

    let id = arr[0].as_str()?.to_string();
    let show_obj = &arr[1];
    if !show_obj.is_object() {
        return None;
    }

    let name = file_name.trim_end_matches(".show").to_string();
    let category = show_obj.get("category").and_then(|v| v.as_str()).map(String::from);
    let timestamps_json = show_obj
        .get("timestamps")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "{}".to_string());
    let quick_access_json = show_obj
        .get("quickAccess")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "{}".to_string());
    let origin = show_obj.get("origin").and_then(|v| v.as_str()).map(String::from);
    let is_private = show_obj.get("private").and_then(|v| v.as_bool()).unwrap_or(false);
    let is_locked = show_obj.get("locked").and_then(|v| v.as_bool()).unwrap_or(false);
    let has_content = show_has_content(show_obj);

    Some(ScannedShowMeta {
        id,
        name,
        category,
        timestamps_json,
        quick_access_json,
        origin,
        is_private,
        is_locked,
        has_content,
    })
}

pub fn scan_shows_folder_sync(folder_path: &Path) -> std::result::Result<Vec<ScannedShowMeta>, String> {
    let read_dir = fs::read_dir(folder_path).map_err(|e| format!("Failed to read shows folder: {e}"))?;
    let paths: Vec<PathBuf> = read_dir
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|ext| ext.to_str()) == Some("show"))
        .collect();

    let results: Vec<ScannedShowMeta> = paths.par_iter().filter_map(|p| parse_single_show_file(p)).collect();
    Ok(results)
}

pub fn scan_media_folder_sync(folder_path: &Path) -> std::result::Result<Vec<ScannedMediaEntry>, String> {
    let read_dir = fs::read_dir(folder_path).map_err(|e| format!("Failed to read media folder: {e}"))?;
    let entries: Vec<PathBuf> = read_dir.filter_map(|entry| entry.ok().map(|e| e.path())).collect();

    let mut results: Vec<ScannedMediaEntry> = entries
        .par_iter()
        .filter_map(|path| {
            let meta = fs::metadata(path).ok()?;
            let name = path.file_name()?.to_str()?.to_string();
            let is_dir = meta.is_dir();
            let extension = if is_dir {
                String::new()
            } else {
                path.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default()
            };
            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as f64)
                .unwrap_or(0.0);

            Some(ScannedMediaEntry {
                name,
                path: path.to_string_lossy().to_string(),
                is_dir,
                size: meta.len() as f64,
                modified_ms,
                extension,
            })
        })
        .collect();

    results.sort_unstable_by_key(|a| a.name.to_lowercase());
    Ok(results)
}

pub struct ScanShowsTask {
    folder_path: PathBuf,
}

impl Task for ScanShowsTask {
    type Output = Vec<ScannedShowMeta>;
    type JsValue = Vec<ScannedShowMeta>;

    fn compute(&mut self) -> Result<Self::Output> {
        scan_shows_folder_sync(&self.folder_path).map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct ScanMediaTask {
    folder_path: PathBuf,
}

impl Task for ScanMediaTask {
    type Output = Vec<ScannedMediaEntry>;
    type JsValue = Vec<ScannedMediaEntry>;

    fn compute(&mut self) -> Result<Self::Output> {
        scan_media_folder_sync(&self.folder_path).map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

#[napi]
pub fn scan_shows_folder(folder_path: String) -> AsyncTask<ScanShowsTask> {
    AsyncTask::new(ScanShowsTask {
        folder_path: PathBuf::from(folder_path),
    })
}

#[napi]
pub fn scan_media_folder(folder_path: String) -> AsyncTask<ScanMediaTask> {
    AsyncTask::new(ScanMediaTask {
        folder_path: PathBuf::from(folder_path),
    })
}
