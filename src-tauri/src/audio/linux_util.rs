use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::error::{AudioError, AudioResult};

pub fn which_on_path(bin: &str) -> Option<String> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

pub fn require_ffmpeg() -> AudioResult<()> {
    if which_on_path("ffmpeg").is_none() {
        return Err(AudioError::FfmpegNotFound);
    }
    Ok(())
}

pub fn require_ffprobe() -> AudioResult<()> {
    if which_on_path("ffprobe").is_none() {
        return Err(AudioError::FfprobeNotFound);
    }
    Ok(())
}

pub fn run_ffprobe_json(path: &Path, extra_args: &[&str]) -> AudioResult<Value> {
    require_ffprobe()?;
    let mut cmd = Command::new("ffprobe");
    cmd.arg("-v").arg("quiet");
    cmd.args(extra_args);
    cmd.arg("-i").arg(path);
    let output = cmd.output().map_err(AudioError::from)?;
    let argv: Vec<String> = std::iter::once("ffprobe".to_string())
        .chain(extra_args.iter().map(|s| (*s).to_string()))
        .chain(["-i".to_string(), path.display().to_string()])
        .collect();
    if !output.status.success() {
        return Err(AudioError::FfprobeFailed {
            argv,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let json: Value = serde_json::from_slice(&output.stdout)?;
    Ok(json)
}

pub fn run_ffmpeg(argv: &[&str]) -> AudioResult<()> {
    require_ffmpeg()?;
    let output = Command::new("ffmpeg").args(argv).output().map_err(AudioError::from)?;
    let argv_owned: Vec<String> = std::iter::once("ffmpeg".to_string())
        .chain(argv.iter().map(|s| (*s).to_string()))
        .collect();
    if !output.status.success() {
        return Err(AudioError::FfmpegFailed {
            argv: argv_owned,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(())
}