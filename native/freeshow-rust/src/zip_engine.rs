use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use napi::bindgen_prelude::*;
use napi_derive::napi;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[napi(object)]
pub struct RustZipInputEntry {
    pub name: String,
    pub file_path: Option<String>,
    pub content: Option<Buffer>,
}

#[napi(object)]
pub struct RustZipExtractedEntry {
    pub name: String,
    pub extension: String,
    pub text_content: Option<String>,
    pub buffer_content: Option<Buffer>,
    pub written_path: Option<String>,
}

struct OwnedZipEntry {
    name: String,
    file_path: Option<PathBuf>,
    content: Option<Vec<u8>>,
}

pub struct ExtractedEntryInternal {
    name: String,
    extension: String,
    text_content: Option<String>,
    buffer_content: Option<Vec<u8>>,
    written_path: Option<String>,
}

const STRING_CONVERT_LIMIT: usize = 50 * 1024 * 1024;

pub fn sanitize_zip_path(name: &str) -> String {
    let normalized = name.replace('\\', "/");
    let stripped = if normalized.len() >= 2 && normalized.as_bytes()[1] == b':' && normalized.as_bytes()[0].is_ascii_alphabetic() {
        &normalized[2..]
    } else {
        normalized.trim_start_matches('/')
    };

    stripped
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != "." && *seg != "..")
        .collect::<Vec<_>>()
        .join("/")
}

fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default()
}

fn compress_entries_sync(entries: &[OwnedZipEntry], output_path: &Path) -> std::result::Result<(), String> {
    let write_res: std::result::Result<(), String> = (|| {
        let file = File::create(output_path).map_err(|e| format!("Failed to create zip output file: {e}"))?;
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        for entry in entries {
            if let Some(src_path) = &entry.file_path {
                let mut src = File::open(src_path).map_err(|e| format!("Failed to open zip entry file {}: {e}", src_path.display()))?;
                writer
                    .start_file(&entry.name, options)
                    .map_err(|e| format!("Failed to start zip file entry {}: {e}", entry.name))?;
                io::copy(&mut src, &mut writer).map_err(|e| format!("Failed to copy zip file entry {}: {e}", entry.name))?;
            } else if let Some(bytes) = &entry.content {
                writer
                    .start_file(&entry.name, options)
                    .map_err(|e| format!("Failed to start zip buffer entry {}: {e}", entry.name))?;
                writer
                    .write_all(bytes)
                    .map_err(|e| format!("Failed to write zip buffer entry {}: {e}", entry.name))?;
            }
        }
        writer.finish().map_err(|e| format!("Failed to finalize zip archive: {e}"))?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(output_path);
        return Err(err);
    }

    Ok(())
}

fn decompress_zip_sync(
    zip_path: &Path,
    output_map: &HashMap<String, String>,
    as_buffer: bool,
) -> std::result::Result<Vec<ExtractedEntryInternal>, String> {
    let file = File::open(zip_path).map_err(|e| format!("Failed to open zip file: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Failed to read zip archive: {e}"))?;
    let mut results = Vec::with_capacity(archive.len());

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| {
            let msg = e.to_string();
            if msg.to_lowercase().contains("password") || msg.to_lowercase().contains("encrypt") {
                format!("Entry is encrypted: {msg}")
            } else {
                format!("Failed to read zip entry #{i}: {msg}")
            }
        })?;

        if entry.is_dir() {
            continue;
        }

        let safe_name = sanitize_zip_path(entry.name());
        if safe_name.is_empty() {
            continue;
        }
        let ext = extension_of(&safe_name);

        if let Some(dest_str) = output_map.get(&safe_name) {
            let dest_path = Path::new(dest_str);
            if let Some(parent) = dest_path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Failed to create extract dir: {e}"))?;
            }
            let mut out_file = File::create(dest_path).map_err(|e| format!("Failed to create extracted file: {e}"))?;
            io::copy(&mut entry, &mut out_file).map_err(|e| format!("Failed to extract zip entry {safe_name}: {e}"))?;
            results.push(ExtractedEntryInternal {
                name: safe_name,
                extension: ext,
                text_content: None,
                buffer_content: None,
                written_path: Some(dest_str.clone()),
            });
            continue;
        }

        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed to read zip entry {safe_name}: {e}"))?;

        let should_be_string = ext != "pro" && (!as_buffer || ext == "json");
        if should_be_string {
            if buf.len() > STRING_CONVERT_LIMIT {
                continue;
            }
            let text = String::from_utf8_lossy(&buf).into_owned();
            results.push(ExtractedEntryInternal {
                name: safe_name,
                extension: ext,
                text_content: Some(text),
                buffer_content: None,
                written_path: None,
            });
        } else {
            results.push(ExtractedEntryInternal {
                name: safe_name,
                extension: ext,
                text_content: None,
                buffer_content: Some(buf),
                written_path: None,
            });
        }
    }

    Ok(results)
}

pub struct ZipCompressTask {
    entries: Vec<OwnedZipEntry>,
    output_path: PathBuf,
}

impl Task for ZipCompressTask {
    type Output = bool;
    type JsValue = bool;

    fn compute(&mut self) -> Result<Self::Output> {
        compress_entries_sync(&self.entries, &self.output_path)
            .map(|_| true)
            .map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct ZipDecompressTask {
    zip_path: PathBuf,
    output_map: HashMap<String, String>,
    as_buffer: bool,
}

impl Task for ZipDecompressTask {
    type Output = Vec<ExtractedEntryInternal>;
    type JsValue = Vec<RustZipExtractedEntry>;

    fn compute(&mut self) -> Result<Self::Output> {
        decompress_zip_sync(&self.zip_path, &self.output_map, self.as_buffer)
            .map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output
            .into_iter()
            .map(|e| RustZipExtractedEntry {
                name: e.name,
                extension: e.extension,
                text_content: e.text_content,
                buffer_content: e.buffer_content.map(Into::into),
                written_path: e.written_path,
            })
            .collect())
    }
}

#[napi]
pub fn compress_zip_entries(entries: Vec<RustZipInputEntry>, output_path: String) -> AsyncTask<ZipCompressTask> {
    let owned = entries
        .into_iter()
        .map(|e| OwnedZipEntry {
            name: e.name,
            file_path: e.file_path.map(PathBuf::from),
            content: e.content.map(|b| b.to_vec()),
        })
        .collect();

    AsyncTask::new(ZipCompressTask {
        entries: owned,
        output_path: PathBuf::from(output_path),
    })
}

#[napi]
pub fn decompress_zip_file(
    zip_path: String,
    output_map: Option<HashMap<String, String>>,
    as_buffer: Option<bool>,
) -> AsyncTask<ZipDecompressTask> {
    AsyncTask::new(ZipDecompressTask {
        zip_path: PathBuf::from(zip_path),
        output_map: output_map.unwrap_or_default(),
        as_buffer: as_buffer.unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("freeshow_zip_test_{nanos}_{name}"))
    }

    #[test]
    fn sanitizes_zip_slip_paths() {
        assert_eq!(sanitize_zip_path("../../etc/passwd"), "etc/passwd");
        assert_eq!(sanitize_zip_path("C:\\Windows\\evil.txt"), "Windows/evil.txt");
        assert_eq!(sanitize_zip_path("SHOWS/Test.show"), "SHOWS/Test.show");
    }

    #[test]
    fn compresses_and_decompresses_roundtrip() {
        let out = tmp_path("roundtrip.zip");
        let entries = vec![OwnedZipEntry {
            name: "SHOWS/Test.show".to_string(),
            file_path: None,
            content: Some(br#"["id1",{"name":"Test"}]"#.to_vec()),
        }];

        compress_entries_sync(&entries, &out).expect("compress ok");
        let extracted = decompress_zip_sync(&out, &HashMap::new(), false).expect("decompress ok");
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].name, "SHOWS/Test.show");
        assert_eq!(extracted[0].text_content.as_deref(), Some(r#"["id1",{"name":"Test"}]"#));
        let _ = fs::remove_file(&out);
    }
}
