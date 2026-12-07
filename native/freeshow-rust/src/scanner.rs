use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use napi::bindgen_prelude::*;
use napi_derive::napi;
use rayon::prelude::*;
use serde_json::Value;

use crate::search::{index_shows_sync, ShowIndexEntry};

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

#[napi(object)]
#[derive(Clone, Debug)]
pub struct ScannedMediaTreeNode {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: f64,
    pub modified_ms: f64,
    pub created_ms: f64,
    pub extension: String,
    pub files: Option<Vec<String>>,
    pub no_media: Option<bool>,
    pub depth: u32,
}

fn extract_show_lyrics(show_obj: &Value) -> String {
    let mut out = String::new();
    if let Some(slides) = show_obj.get("slides").and_then(|v| v.as_object()) {
        for slide in slides.values() {
            if let Some(items) = slide.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(lines) = item.get("lines").and_then(|v| v.as_array()) {
                        for line in lines {
                            if let Some(texts) = line.get("text").and_then(|v| v.as_array()) {
                                for t in texts {
                                    if let Some(val) = t.get("value").and_then(|v| v.as_str()) {
                                        let trimmed = val.trim();
                                        if !trimmed.is_empty() {
                                            if !out.is_empty() {
                                                out.push(' ');
                                            }
                                            out.push_str(trimmed);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn parse_show_for_index(file_path: &Path) -> Option<ShowIndexEntry> {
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
    let quick_access = show_obj.get("quickAccess");
    let number = quick_access
        .and_then(|qa| qa.get("number"))
        .and_then(|v| v.as_str().map(String::from).or_else(|| v.as_i64().map(|n| n.to_string())));
    let ccli = quick_access
        .and_then(|qa| qa.get("metadata"))
        .and_then(|m| m.get("CCLI"))
        .and_then(|v| v.as_str().map(String::from).or_else(|| v.as_i64().map(|n| n.to_string())));
    let lyrics_raw = extract_show_lyrics(show_obj);
    let lyrics = if lyrics_raw.is_empty() { None } else { Some(lyrics_raw) };

    Some(ShowIndexEntry {
        id,
        name,
        category,
        number,
        ccli,
        lyrics,
    })
}

pub fn index_shows_from_folder_sync(folder_path: &Path) -> std::result::Result<u32, String> {
    let read_dir = fs::read_dir(folder_path).map_err(|e| format!("Failed to read shows folder: {e}"))?;
    let paths: Vec<PathBuf> = read_dir
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|ext| ext.to_str()) == Some("show"))
        .collect();

    let entries: Vec<ShowIndexEntry> = paths.par_iter().filter_map(|p| parse_show_for_index(p)).collect();
    Ok(index_shows_sync(entries))
}

fn system_time_to_ms(res: std::io::Result<std::time::SystemTime>) -> f64 {
    res.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

fn scan_dir_recursive(
    folder_path: &Path,
    current_depth: u32,
    max_depth: u32,
    capture_folder_content: bool,
    media_exts: &HashSet<String>,
    out: &mut Vec<ScannedMediaTreeNode>,
) {
    let exceeded_depth = current_depth > max_depth;
    let folder_str = folder_path.to_string_lossy().to_string();
    let folder_name = folder_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&folder_str)
        .to_string();

    if capture_folder_content && current_depth >= 2 && exceeded_depth {
        out.push(ScannedMediaTreeNode {
            path: folder_str,
            name: folder_name,
            is_dir: true,
            size: 0.0,
            modified_ms: 0.0,
            created_ms: 0.0,
            extension: String::new(),
            files: Some(Vec::new()),
            no_media: None,
            depth: current_depth,
        });
        return;
    }

    let Ok(read_dir) = fs::read_dir(folder_path) else {
        return;
    };

    let child_paths: Vec<PathBuf> = read_dir.filter_map(|e| e.ok().map(|entry| entry.path())).collect();
    let file_paths_str: Vec<String> = child_paths.iter().map(|p| p.to_string_lossy().to_string()).collect();

    // Parallel stat across children in this folder
    let stat_entries: Vec<(PathBuf, fs::Metadata)> = child_paths
        .par_iter()
        .filter_map(|p| fs::metadata(p).ok().map(|m| (p.clone(), m)))
        .collect();

    let mut no_media = false;
    if capture_folder_content {
        let has_media_or_dir = stat_entries.iter().any(|(p, meta)| {
            if meta.is_dir() {
                return true;
            }
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| media_exts.contains(&e.to_ascii_lowercase()))
                .unwrap_or(false)
        });
        no_media = !has_media_or_dir;
    }

    let stop_here = if capture_folder_content && current_depth < 2 {
        false
    } else {
        exceeded_depth
    };

    if stop_here {
        out.push(ScannedMediaTreeNode {
            path: folder_str,
            name: folder_name,
            is_dir: true,
            size: 0.0,
            modified_ms: 0.0,
            created_ms: 0.0,
            extension: String::new(),
            files: Some(file_paths_str),
            no_media: if no_media { Some(true) } else { None },
            depth: current_depth,
        });
        return;
    }

    let filter_to_first_four = capture_folder_content && exceeded_depth;
    let mut media_seen = 0usize;

    let mut subdirs: Vec<PathBuf> = Vec::new();
    for (child_path, meta) in stat_entries {
        if meta.is_dir() {
            if !filter_to_first_four {
                subdirs.push(child_path);
            }
            continue;
        }

        let ext = child_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        if filter_to_first_four {
            if !media_exts.contains(&ext) || media_seen >= 4 {
                continue;
            }
            media_seen += 1;
        }

        let name = child_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();

        out.push(ScannedMediaTreeNode {
            path: child_path.to_string_lossy().to_string(),
            name,
            is_dir: false,
            size: meta.len() as f64,
            modified_ms: system_time_to_ms(meta.modified()),
            created_ms: system_time_to_ms(meta.created()),
            extension: ext,
            files: None,
            no_media: None,
            depth: current_depth,
        });
    }

    // Parallel recurse across immediate subdirectories
    if !subdirs.is_empty() {
        let nested: Vec<Vec<ScannedMediaTreeNode>> = subdirs
            .par_iter()
            .map(|sub| {
                let mut local = Vec::new();
                scan_dir_recursive(sub, current_depth + 1, max_depth, capture_folder_content, media_exts, &mut local);
                local
            })
            .collect();
        for batch in nested {
            out.extend(batch);
        }
    }

    out.push(ScannedMediaTreeNode {
        path: folder_str,
        name: folder_name,
        is_dir: true,
        size: 0.0,
        modified_ms: 0.0,
        created_ms: 0.0,
        extension: String::new(),
        files: Some(file_paths_str),
        no_media: if no_media { Some(true) } else { None },
        depth: current_depth,
    });
}

pub fn scan_media_tree_sync(
    root_paths: Vec<String>,
    max_depth: u32,
    capture_folder_content: bool,
    media_extensions: Vec<String>,
) -> Vec<ScannedMediaTreeNode> {
    let media_exts: HashSet<String> = media_extensions.into_iter().map(|e| e.to_ascii_lowercase()).collect();

    let batches: Vec<Vec<ScannedMediaTreeNode>> = root_paths
        .par_iter()
        .map(|root| {
            let mut local = Vec::new();
            let path = PathBuf::from(root);
            if fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false) {
                scan_dir_recursive(&path, 0, max_depth, capture_folder_content, &media_exts, &mut local);
            }
            local
        })
        .collect();

    let mut all = Vec::new();
    for b in batches {
        all.extend(b);
    }
    all
}

pub struct IndexShowsFromFolderTask {
    folder_path: PathBuf,
}

impl Task for IndexShowsFromFolderTask {
    type Output = u32;
    type JsValue = u32;

    fn compute(&mut self) -> Result<Self::Output> {
        index_shows_from_folder_sync(&self.folder_path).map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct ScanMediaTreeTask {
    root_paths: Vec<String>,
    max_depth: u32,
    capture_folder_content: bool,
    media_extensions: Vec<String>,
}

impl Task for ScanMediaTreeTask {
    type Output = Vec<ScannedMediaTreeNode>;
    type JsValue = Vec<ScannedMediaTreeNode>;

    fn compute(&mut self) -> Result<Self::Output> {
        let roots = std::mem::take(&mut self.root_paths);
        let exts = std::mem::take(&mut self.media_extensions);
        Ok(scan_media_tree_sync(roots, self.max_depth, self.capture_folder_content, exts))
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
pub fn index_shows_from_folder(folder_path: String) -> AsyncTask<IndexShowsFromFolderTask> {
    AsyncTask::new(IndexShowsFromFolderTask {
        folder_path: PathBuf::from(folder_path),
    })
}

#[napi]
pub fn scan_media_folder(folder_path: String) -> AsyncTask<ScanMediaTask> {
    AsyncTask::new(ScanMediaTask {
        folder_path: PathBuf::from(folder_path),
    })
}

#[napi]
pub fn scan_media_tree(
    root_paths: Vec<String>,
    max_depth: u32,
    capture_folder_content: bool,
    media_extensions: Vec<String>,
) -> AsyncTask<ScanMediaTreeTask> {
    AsyncTask::new(ScanMediaTreeTask {
        root_paths,
        max_depth,
        capture_folder_content,
        media_extensions,
    })
}
