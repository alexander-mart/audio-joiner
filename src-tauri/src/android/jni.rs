use std::path::Path;

use crate::audio::JoinSegment;

use super::error::AndroidAudioError;

/// Called from integrate when the JNI bridge is registered at app start.
pub fn register_android_library() {
    #[cfg(target_os = "android")]
    {
        // Integrate: `JNI_OnLoad` + `JavaVM` cache calling
        // `com.audiojoiner.app.MediaCodecDecoder.nativeDecodeBridge`.
    }
}

#[cfg(target_os = "android")]
pub fn decode_segment_to_pcm_s16le(
    segment: &JoinSegment,
    target_rate: u32,
) -> Result<Vec<u8>, AndroidAudioError> {
    let path = segment.path.to_string_lossy();
    let start_ms = segment.slice_start_ms.unwrap_or(0);
    let duration_ms = segment
        .slice_duration_ms
        .map(|d| d as i64)
        .unwrap_or(-1);
    jni_decode_file(&path, start_ms, duration_ms, target_rate)
}

#[cfg(not(target_os = "android"))]
pub fn decode_segment_to_pcm_s16le(
    _segment: &JoinSegment,
    _target_rate: u32,
) -> Result<Vec<u8>, AndroidAudioError> {
    Err(AndroidAudioError::Jni(
        "MediaCodec decode is only available on Android".into(),
    ))
}

#[cfg(target_os = "android")]
fn jni_decode_file(
    path: &str,
    start_ms: u64,
    duration_ms: i64,
    target_rate: u32,
) -> Result<Vec<u8>, AndroidAudioError> {
    let _ = (path, start_ms, duration_ms, target_rate);
    Err(AndroidAudioError::Jni(
        "Call MediaCodecDecoder.nativeDecodeBridge via jni crate (integrate wires JVM attach)"
            .into(),
    ))
}

/// Suggested inbox file name when copying a shared import into app storage.
pub fn inbox_copy_name(original_name: &str, kind: super::share::ShareFileKind) -> String {
    let ext = match kind {
        super::share::ShareFileKind::Mp3 => "mp3",
        super::share::ShareFileKind::M4aAac => "m4a",
    };
    let stem = Path::new(original_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "import".into());
    let safe: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{safe}_{}.{}", uuid_simple(), ext)
}

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}