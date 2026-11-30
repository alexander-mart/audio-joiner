use std::fs;
use std::path::Path;

use super::error::{AudioError, AudioResult};

/// One line in the join markdown manifest (`recorded_at` + title).
#[derive(Debug, Clone)]
pub struct ManifestLine {
    pub recorded_at: String,
    pub title: String,
}

/// Builds the markdown body for a join (without writing files).
pub fn format_join_manifest(built_at: &str, lines: &[ManifestLine]) -> String {
    let mut out = String::from("# Join ");
    out.push_str(built_at);
    out.push_str("\n\n");
    for line in lines {
        out.push_str("- ");
        out.push_str(&line.recorded_at);
        out.push_str(" — ");
        out.push_str(&line.title);
        out.push('\n');
    }
    out
}

/// Writes the manifest next to the MP3 (or any path the caller chooses).
pub fn write_join_manifest(path: &Path, built_at: &str, lines: &[ManifestLine]) -> AudioResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = format_join_manifest(built_at, lines);
    fs::write(path, body)?;
    Ok(())
}

/// Convenience when manifest path is derived from the MP3 path (`*.md`).
pub fn default_manifest_path(mp3_path: &Path) -> AudioResult<std::path::PathBuf> {
    let stem = mp3_path
        .file_stem()
        .ok_or_else(|| AudioError::Metadata("output mp3 path has no file name".into()))?;
    let parent = mp3_path
        .parent()
        .ok_or_else(|| AudioError::Metadata("output mp3 path has no parent directory".into()))?;
    Ok(parent.join(format!("{}.md", stem.to_string_lossy())))
}