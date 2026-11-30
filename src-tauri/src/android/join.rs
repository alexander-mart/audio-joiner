use std::fs;
use std::path::Path;

use crate::audio::manifest::{write_join_manifest, ManifestLine};
use crate::audio::metadata::{SILENCE_BETWEEN_NOTES_SEC, SPEECH_SAMPLE_RATE};
use crate::audio::JoinSegment;

use super::encode::{encode_mono_pcm_to_mp3, interleave_silence_pcm};
use super::error::AndroidAudioError;
use super::jni::decode_segment_to_pcm_s16le;

/// Android join path: Kotlin MediaCodec decode → PCM → libmp3lame MP3 + markdown manifest.
pub fn build_join_mp3_android(
    built_at: &str,
    segments: &[JoinSegment],
    manifest_lines: &[ManifestLine],
    output_mp3: &Path,
    output_manifest: &Path,
) -> Result<(), AndroidAudioError> {
    if segments.is_empty() {
        return Err(AndroidAudioError::Join("join must contain at least one segment".into()));
    }
    if segments.len() != manifest_lines.len() {
        return Err(AndroidAudioError::Join(format!(
            "segment count {} does not match manifest lines {}",
            segments.len(),
            manifest_lines.len()
        )));
    }

    if let Some(parent) = output_mp3.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut pcm_parts: Vec<Vec<u8>> = Vec::with_capacity(segments.len());
    for seg in segments {
        if !seg.path.is_file() {
            return Err(AndroidAudioError::Join(format!(
                "missing audio file: {}",
                seg.path.display()
            )));
        }
        let pcm = decode_segment_to_pcm_s16le(seg, SPEECH_SAMPLE_RATE)?;
        pcm_parts.push(pcm);
    }

    let refs: Vec<&[u8]> = pcm_parts.iter().map(Vec::as_slice).collect();
    let merged = interleave_silence_pcm(&refs, SPEECH_SAMPLE_RATE, SILENCE_BETWEEN_NOTES_SEC);
    encode_mono_pcm_to_mp3(&merged, SPEECH_SAMPLE_RATE, output_mp3)?;
    write_join_manifest(output_manifest, built_at, manifest_lines)
        .map_err(|e| AndroidAudioError::Join(e.to_string()))?;
    Ok(())
}