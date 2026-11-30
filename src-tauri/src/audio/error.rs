use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum AudioError {
    UnsupportedPlatform,
    FfmpegNotFound,
    FfprobeNotFound,
    FfmpegFailed {
        argv: Vec<String>,
        stderr: String,
    },
    FfprobeFailed {
        argv: Vec<String>,
        stderr: String,
    },
    EmptyJoin,
    Io(std::io::Error),
    Json(serde_json::Error),
    Metadata(String),
    InvalidDuration(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::UnsupportedPlatform => {
                write!(f, "audio join encode is only implemented on Linux in this build")
            }
            AudioError::FfmpegNotFound => write!(f, "ffmpeg was not found on PATH"),
            AudioError::FfprobeNotFound => write!(f, "ffprobe was not found on PATH"),
            AudioError::FfmpegFailed { argv, stderr } => {
                write!(f, "ffmpeg failed ({}): {stderr}", argv.join(" "))
            }
            AudioError::FfprobeFailed { argv, stderr } => {
                write!(f, "ffprobe failed ({}): {stderr}", argv.join(" "))
            }
            AudioError::EmptyJoin => write!(f, "join must contain at least one segment"),
            AudioError::Io(e) => write!(f, "{e}"),
            AudioError::Json(e) => write!(f, "{e}"),
            AudioError::Metadata(msg) => write!(f, "{msg}"),
            AudioError::InvalidDuration(msg) => write!(f, "invalid duration: {msg}"),
        }
    }
}

impl std::error::Error for AudioError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AudioError::Io(e) => Some(e),
            AudioError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AudioError {
    fn from(value: std::io::Error) -> Self {
        AudioError::Io(value)
    }
}

impl From<serde_json::Error> for AudioError {
    fn from(value: serde_json::Error) -> Self {
        AudioError::Json(value)
    }
}

pub type AudioResult<T> = Result<T, AudioError>;

#[derive(Debug, Clone)]
pub struct ImportMetadata {
    pub title: String,
    pub recorded_at: String,
    pub source_path: PathBuf,
}