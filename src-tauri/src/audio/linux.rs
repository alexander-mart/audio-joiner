use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use super::error::{AudioError, AudioResult};
use super::manifest::{write_join_manifest, ManifestLine};
use super::metadata::{probe_duration_ms, SILENCE_BETWEEN_NOTES_SEC, SPEECH_SAMPLE_RATE};
use super::linux_util::run_ffmpeg;
use super::JoinSegment;

/// Builds one join: PCM decode → silence gaps → mono MP3 64 kbps, plus markdown manifest.
pub fn build_join_mp3(
    built_at: &str,
    segments: &[JoinSegment],
    manifest_lines: &[ManifestLine],
    output_mp3: &Path,
    output_manifest: &Path,
) -> AudioResult<()> {
    if segments.is_empty() {
        return Err(AudioError::EmptyJoin);
    }
    if segments.len() != manifest_lines.len() {
        return Err(AudioError::Metadata(format!(
            "segment count {} does not match manifest lines {}",
            segments.len(),
            manifest_lines.len()
        )));
    }
    for seg in segments {
        if !seg.path.is_file() {
            return Err(AudioError::Metadata(format!(
                "missing audio file: {}",
                seg.path.display()
            )));
        }
        if seg.slice_start_ms.is_some() ^ seg.slice_duration_ms.is_some() {
            return Err(AudioError::Metadata(
                "slice_start_ms and slice_duration_ms must both be set or both unset".into(),
            ));
        }
    }

    if let Some(parent) = output_mp3.parent() {
        fs::create_dir_all(parent)?;
    }

    let temp_dir = tempfile_join_dir(output_mp3)?;
    let silence_wav = temp_dir.join("silence.wav");
    generate_silence_wav(&silence_wav)?;

    let mut wav_paths: Vec<PathBuf> = Vec::with_capacity(segments.len());
    for (idx, seg) in segments.iter().enumerate() {
        let wav = temp_dir.join(format!("seg_{idx:03}.wav"));
        decode_segment_to_wav(seg, &wav)?;
        wav_paths.push(wav);
    }

  let concat_list = temp_dir.join("concat.txt");
  write_concat_list(&concat_list, &wav_paths, &silence_wav)?;

  let joined_wav = temp_dir.join("joined.wav");
  run_ffmpeg(&[
    "-y",
    "-f",
    "concat",
    "-safe",
    "0",
    "-i",
    concat_list.to_str().ok_or_else(|| {
      AudioError::Metadata("temp concat path is not valid UTF-8".into())
    })?,
    "-c",
    "copy",
    joined_wav.to_str().unwrap(),
  ])?;

  run_ffmpeg(&[
    "-y",
    "-i",
    joined_wav.to_str().unwrap(),
    "-c:a",
    "libmp3lame",
    "-b:a",
    "64k",
    "-ac",
    "1",
    "-ar",
    &SPEECH_SAMPLE_RATE.to_string(),
    output_mp3.to_str().ok_or_else(|| {
      AudioError::Metadata("output mp3 path is not valid UTF-8".into())
    })?,
  ])?;

    write_join_manifest(output_manifest, built_at, manifest_lines)?;
  let _ = fs::remove_dir_all(&temp_dir);
    Ok(())
}

/// Decode one note to normalized mono WAV (original speed, no tempo change).
pub fn decode_segment_to_wav(segment: &JoinSegment, wav_out: &Path) -> AudioResult<()> {
    let mut args: Vec<String> = vec!["-y".into()];
    if let (Some(start), Some(dur)) = (segment.slice_start_ms, segment.slice_duration_ms) {
        args.push("-ss".into());
        args.push(format!("{:.3}", start as f64 / 1000.0));
        args.push("-t".into());
        args.push(format!("{:.3}", dur as f64 / 1000.0));
    }
    args.push("-i".into());
    args.push(segment.path.display().to_string());
    args.push("-ar".into());
    args.push(SPEECH_SAMPLE_RATE.to_string());
    args.push("-ac".into());
    args.push("1".into());
    args.push("-sample_fmt".into());
    args.push("s16".into());
    args.push(wav_out.display().to_string());

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_ffmpeg(&arg_refs)
}

fn generate_silence_wav(path: &Path) -> AudioResult<()> {
    let rate = SPEECH_SAMPLE_RATE.to_string();
    let dur = format!("{SILENCE_BETWEEN_NOTES_SEC}");
    let layout = "mono";
    let lavfi = format!("anullsrc=r={rate}:cl={layout}");
    run_ffmpeg(&[
        "-y",
        "-f",
        "lavfi",
        "-i",
        &lavfi,
        "-t",
        &dur,
        "-ar",
        &rate,
        "-ac",
        "1",
        "-sample_fmt",
        "s16",
        path.to_str().ok_or_else(|| AudioError::Metadata("silence wav path".into()))?,
    ])
}

fn write_concat_list(list_path: &Path, wavs: &[PathBuf], silence: &Path) -> AudioResult<()> {
    let mut file = File::create(list_path)?;
    for (i, wav) in wavs.iter().enumerate() {
        writeln!(file, "file '{}'", escape_concat_path(wav))?;
        if i + 1 < wavs.len() {
            writeln!(file, "file '{}'", escape_concat_path(silence))?;
        }
    }
    Ok(())
}

fn escape_concat_path(path: &Path) -> String {
    path.display().to_string().replace('\'', "'\\''")
}

fn tempfile_join_dir(near: &Path) -> AudioResult<PathBuf> {
    let parent = near
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let dir = parent.join(format!(
        ".audio-join-{}-{}",
        std::process::id(),
        near.file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "out".into())
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Re-export for callers validating note length before layout.
pub fn duration_ms(path: &Path) -> AudioResult<i64> {
    probe_duration_ms(path)
}