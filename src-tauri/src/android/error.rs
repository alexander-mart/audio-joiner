use std::fmt;

#[derive(Debug)]
pub enum AndroidAudioError {
    UnsupportedFormat(String),
    DecoderUnavailable(String),
    Lame(String),
    Jni(String),
    Io(std::io::Error),
    Join(String),
}

impl fmt::Display for AndroidAudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AndroidAudioError::UnsupportedFormat(msg) => write!(f, "{msg}"),
            AndroidAudioError::DecoderUnavailable(msg) => write!(f, "This device cannot decode that audio format: {msg}"),
            AndroidAudioError::Lame(msg) => write!(f, "MP3 encode failed: {msg}"),
            AndroidAudioError::Jni(msg) => write!(f, "Android bridge error: {msg}"),
            AndroidAudioError::Io(e) => write!(f, "{e}"),
            AndroidAudioError::Join(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for AndroidAudioError {}

impl From<std::io::Error> for AndroidAudioError {
    fn from(value: std::io::Error) -> Self {
        AndroidAudioError::Io(value)
    }
}