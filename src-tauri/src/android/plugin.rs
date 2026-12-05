use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime,
};

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("audio-joiner")
        .setup(|_app, api| {
            #[cfg(target_os = "android")]
            api.register_android_plugin("com.audiojoiner.app", "AudioJoinerPlugin")?;
            Ok(())
        })
        .build()
}