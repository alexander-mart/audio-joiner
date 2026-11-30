//! Mono speech MP3 via bundled libmp3lame (narrow build, not full libavcodec).

use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::audio::SPEECH_SAMPLE_RATE;

use super::error::AndroidAudioError;

pub const MP3_BITRATE_KBPS: i32 = 64;
pub const SPEECH_CHANNELS: u16 = 1;

/// Inserts ~0.4 s of digital silence between note PCM blobs (16-bit LE mono).
pub fn interleave_silence_pcm(
    segments: &[&[u8]],
    sample_rate: u32,
    silence_sec: f64,
) -> Vec<u8> {
    let silence_samples = (sample_rate as f64 * silence_sec).round() as usize;
    let silence_bytes = silence_samples * 2;
    let silence = vec![0u8; silence_bytes];

    let total: usize = segments.iter().map(|s| s.len()).sum::<usize>()
        + silence_bytes * segments.len().saturating_sub(1);
    let mut out = Vec::with_capacity(total);
    for (idx, seg) in segments.iter().enumerate() {
        if idx > 0 {
            out.extend_from_slice(&silence);
        }
        out.extend_from_slice(seg);
    }
    out
}

pub fn encode_mono_pcm_to_mp3(
    pcm_s16le: &[u8],
    sample_rate: u32,
    out_path: &Path,
) -> Result<(), AndroidAudioError> {
    if sample_rate != SPEECH_SAMPLE_RATE {
        return Err(AndroidAudioError::Lame(format!(
            "expected {SPEECH_SAMPLE_RATE} Hz, got {sample_rate}"
        )));
    }
    if pcm_s16le.len() % 2 != 0 {
        return Err(AndroidAudioError::Lame(
            "PCM length is not 16-bit aligned".into(),
        ));
    }

    #[cfg(target_os = "android")]
    {
        return lame_encode_mp3_file(
            pcm_s16le,
            sample_rate,
            SPEECH_CHANNELS,
            MP3_BITRATE_KBPS,
            out_path,
        );
    }

    #[cfg(not(target_os = "android"))]
    {
        let _ = (pcm_s16le, out_path);
        Err(AndroidAudioError::Lame(
            "Android MP3 encode is only available on Android targets".into(),
        ))
    }
}

#[cfg(target_os = "android")]
fn lame_encode_mp3_file(
    pcm_s16le: &[u8],
    sample_rate: u32,
    channels: u16,
    bitrate_kbps: i32,
    out_path: &Path,
) -> Result<(), AndroidAudioError> {
    use mp3lame_encoder::{
        Bitrate, Builder, FlushNoGap, MonoPcm, Quality,
    };

    if channels != 1 {
        return Err(AndroidAudioError::Lame("only mono speech MP3 is supported".into()));
    }

    let brate = match bitrate_kbps {
        64 => Bitrate::Kbps64,
        other => {
            return Err(AndroidAudioError::Lame(format!(
                "unsupported MP3 bitrate {other} kbps"
            )))
        }
    };
    let mut encoder = Builder::new()
        .ok_or_else(|| AndroidAudioError::Lame("lame_init failed".into()))?
        .with_num_channels(1)
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?
        .with_sample_rate(sample_rate)
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?
        .with_brate(brate)
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?
        .with_quality(Quality::Good)
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?
        .build()
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?;

    let samples: Vec<i16> = pcm_s16le
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    let mut mp3_out = Vec::new();
    let input = MonoPcm(&samples);
    mp3_out.reserve(mp3lame_encoder::max_required_buffer_size(input.0.len()));
    let encoded = encoder
        .encode(input, mp3_out.spare_capacity_mut())
        .map_err(|e| AndroidAudioError::Lame(e.to_string()))?;
    unsafe {
        mp3_out.set_len(mp3_out.len() + encoded);
        let flushed = encoder
            .flush::<FlushNoGap>(mp3_out.spare_capacity_mut())
            .map_err(|e| AndroidAudioError::Lame(e.to_string()))?;
        mp3_out.set_len(mp3_out.len() + flushed);
    }

    let mut file = File::create(out_path)?;
    file.write_all(&mp3_out)?;
    Ok(())
}