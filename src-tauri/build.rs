fn main() {
    // Plugin commands are denied unless this inlined plugin publishes
    // permissions/audio-joiner into the ACL.
    let attributes = tauri_build::Attributes::new().plugin(
        "audio-joiner",
        tauri_build::InlinedPlugin::new(),
    );
    if let Err(error) = tauri_build::try_build(attributes) {
        println!("{error:#}");
        std::process::exit(1);
    }
}