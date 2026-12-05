//! Linux ffmpeg / Android codec audio pipeline.

mod error;
mod manifest;
mod metadata;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_util;

pub use error::{AudioError, AudioResult, ImportMetadata};
pub use manifest::{
    default_manifest_path, format_join_manifest, write_join_manifest, ManifestLine,
};
pub use metadata::{
    content_hash_sha256, probe_duration_ms, probe_import_metadata, SILENCE_BETWEEN_NOTES_SEC,
    SPEECH_SAMPLE_RATE,
};

/// One source file in join order (optional trim when a long note was split).
#[derive(Debug, Clone)]
pub struct JoinSegment {
    pub path: std::path::PathBuf,
    pub slice_start_ms: Option<u64>,
    pub slice_duration_ms: Option<u64>,
}

#[cfg(target_os = "linux")]
pub use linux::{build_join_mp3, decode_segment_to_wav};

/// Facade for the integrate layer and commands.
pub struct AudioPipeline;

impl AudioPipeline {
    /// Import probe: title, ISO `recorded_at`, duration, and content hash.
    ///
    /// `duration_ms` skips ffprobe. Android has no ffprobe; MediaExtractor supplies the value.
    pub fn inspect_import(
        path: &std::path::Path,
        duration_ms: Option<i64>,
    ) -> AudioResult<(ImportMetadata, i64, String)> {
        let meta = probe_import_metadata(path)?;
        let duration_ms = match duration_ms {
            Some(ms) if ms >= 0 => ms,
            Some(ms) => {
                return Err(AudioError::InvalidDuration(ms.to_string()));
            }
            None => probe_duration_ms(path)?,
        };
        let hash = content_hash_sha256(path)?;
        Ok((meta, duration_ms, hash))
    }

    #[cfg(target_os = "linux")]
    pub fn build_join(
        built_at: &str,
        segments: &[JoinSegment],
        manifest_lines: &[ManifestLine],
        output_mp3: &std::path::Path,
        output_manifest: &std::path::Path,
    ) -> AudioResult<()> {
        build_join_mp3(
            built_at,
            segments,
            manifest_lines,
            output_mp3,
            output_manifest,
        )
    }

    #[cfg(target_os = "android")]
    pub fn build_join(
        built_at: &str,
        segments: &[JoinSegment],
        manifest_lines: &[ManifestLine],
        output_mp3: &std::path::Path,
        output_manifest: &std::path::Path,
    ) -> AudioResult<()> {
        crate::android::build_join_mp3_android(
            built_at,
            segments,
            manifest_lines,
            output_mp3,
            output_manifest,
        )
        .map_err(|e| AudioError::Metadata(e.to_string()))
    }

    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    pub fn build_join(
        _built_at: &str,
        _segments: &[JoinSegment],
        _manifest_lines: &[ManifestLine],
        _output_mp3: &std::path::Path,
        _output_manifest: &std::path::Path,
    ) -> AudioResult<()> {
        Err(AudioError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::manifest::{format_join_manifest, ManifestLine};

    #[test]
    fn manifest_format_matches_spec_example() {
        let body = format_join_manifest(
            "2026-11-29T20:34:00+01:00",
            &[
                ManifestLine {
                    recorded_at: "2026-11-28T09:12:00+01:00".into(),
                    title: "Grocery list".into(),
                },
                ManifestLine {
                    recorded_at: "2026-11-28T14:03:11+01:00".into(),
                    title: "Dentist".into(),
                },
            ],
        );
        assert!(body.starts_with("# Join 2026-11-29T20:34:00+01:00\n\n"));
        assert!(body.contains(" — Grocery list\n"));
        assert!(body.contains(" — Dentist\n"));
    }
}