use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use napi::bindgen_prelude::*;
use napi_derive::napi;
use rayon::prelude::*;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[napi(object)]
#[derive(Clone, Debug)]
pub struct AtomicFileWrite {
    pub path: String,
    pub content: String,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct AtomicWriteResult {
    pub path: String,
    pub ok: bool,
    pub error: Option<String>,
}

fn write_single_file_atomic(target: &Path, content: &str) -> std::result::Result<(), String> {
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create parent dir: {e}"))?;
        }
    }

    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file.tmp");
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = target.with_file_name(format!(".{}.{}.{}.tmp", file_name, std::process::id(), seq));

    if let Err(err) = fs::write(&tmp_path, content.as_bytes()) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to write temp file: {err}"));
    }

    if let Err(first_err) = fs::rename(&tmp_path, target) {
        // On Windows, fs::rename can fail if destination exists and is momentarily locked;
        // fallback to removing target and retrying rename once before cleaning up tmp.
        if target.exists() {
            let _ = fs::remove_file(target);
            if fs::rename(&tmp_path, target).is_ok() {
                return Ok(());
            }
        }
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to finalize atomic rename: {first_err}"));
    }

    Ok(())
}

pub fn write_files_atomic_sync(entries: Vec<AtomicFileWrite>) -> Vec<AtomicWriteResult> {
    entries
        .into_par_iter()
        .map(|entry| {
            let target = PathBuf::from(&entry.path);
            match write_single_file_atomic(&target, &entry.content) {
                Ok(()) => AtomicWriteResult {
                    path: entry.path,
                    ok: true,
                    error: None,
                },
                Err(err) => AtomicWriteResult {
                    path: entry.path,
                    ok: false,
                    error: Some(err),
                },
            }
        })
        .collect()
}

pub struct WriteFilesAtomicTask {
    entries: Vec<AtomicFileWrite>,
}

impl Task for WriteFilesAtomicTask {
    type Output = Vec<AtomicWriteResult>;
    type JsValue = Vec<AtomicWriteResult>;

    fn compute(&mut self) -> Result<Self::Output> {
        let entries = std::mem::take(&mut self.entries);
        Ok(write_files_atomic_sync(entries))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

#[napi]
pub fn write_files_atomic(entries: Vec<AtomicFileWrite>) -> AsyncTask<WriteFilesAtomicTask> {
    AsyncTask::new(WriteFilesAtomicTask { entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn writes_and_overwrites_multiple_files_atomically() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("freeshow_atomic_save_{nanos}"));
        fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("song_one.show");
        let p2 = dir.join("song_two.show");
        fs::write(&p1, "old-content").unwrap();

        let results = write_files_atomic_sync(vec![
            AtomicFileWrite {
                path: p1.to_string_lossy().to_string(),
                content: r#"["s1",{"name":"Song One"}]"#.to_string(),
            },
            AtomicFileWrite {
                path: p2.to_string_lossy().to_string(),
                content: r#"["s2",{"name":"Song Two"}]"#.to_string(),
            },
        ]);

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.ok));
        assert_eq!(fs::read_to_string(&p1).unwrap(), r#"["s1",{"name":"Song One"}]"#);
        assert_eq!(fs::read_to_string(&p2).unwrap(), r#"["s2",{"name":"Song Two"}]"#);

        // No stray .tmp files left behind
        let leftover_tmp = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().ends_with(".tmp"));
        assert!(!leftover_tmp);

        let _ = fs::remove_dir_all(&dir);
    }
}
