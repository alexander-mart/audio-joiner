mod audio;
mod commands;
mod db;
pub mod plan;

#[cfg(target_os = "android")]
mod android;

use std::sync::Mutex;

use commands::AppState;
use db::Database;
use plan::DEFAULT_CHUNK_LIMIT_MINUTES;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let builder = tauri::Builder::default();
  #[cfg(target_os = "android")]
  let builder = builder.plugin(android::init_audio_joiner_plugin());
  builder
    .setup(|app| {
      let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("app data directory: {e}"))?;
      std::fs::create_dir_all(&app_data)?;
      std::fs::create_dir_all(app_data.join("inbox"))?;
      std::fs::create_dir_all(app_data.join("audio"))?;
      std::fs::create_dir_all(app_data.join("joins"))?;

      let db = Database::open(&app_data).map_err(|e| e.to_string())?;
      let chunk_limit = commands::load_chunk_limit_minutes(&app_data)
        .unwrap_or(DEFAULT_CHUNK_LIMIT_MINUTES);

      app.manage(AppState {
        db,
        app_data: app_data.clone(),
        chunk_limit: Mutex::new(chunk_limit),
      });

      #[cfg(target_os = "android")]
      android::register_android_library();

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      commands::ping,
      commands::list_topics,
      commands::create_topic,
      commands::list_notes,
      commands::list_inbox,
      commands::import_files,
      commands::consume_shared_imports,
      commands::assign_inbox_to_topic,
      commands::create_topic_and_assign,
      commands::reorder_notes,
      commands::move_note_to_topic,
      commands::delete_note,
      commands::update_note,
      commands::get_settings,
      commands::set_chunk_limit_minutes,
      commands::propose_chunks,
      commands::list_joins,
      commands::delete_join,
      commands::build_join,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}