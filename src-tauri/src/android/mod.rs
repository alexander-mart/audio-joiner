//! Android share intake, MediaCodec decode (via Kotlin/JNI), and narrow libmp3lame encode.

mod encode;
mod error;
mod join;
mod jni;
mod plugin;
mod share;

pub use encode::{encode_mono_pcm_to_mp3, MP3_BITRATE_KBPS, SPEECH_CHANNELS};
pub use error::AndroidAudioError;
pub use join::build_join_mp3_android;
pub use share::{
    reject_reason, sniff_container, validate_share, ShareAcceptance, ShareFileKind,
    REJECT_MESSAGE,
};
pub use jni::register_android_library;
pub use plugin::init as init_audio_joiner_plugin;