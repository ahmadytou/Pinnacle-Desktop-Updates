mod downloads;
#[cfg(target_os = "macos")]
mod install_location;
mod menu;
mod updater;
mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(downloads::PendingDownloads::default())
        .menu(menu::build)
        .on_menu_event(menu::handle_event)
        .setup(|app| {
            window::create_main(app.handle())?;
            updater::spawn_check(app.handle().clone(), updater::CheckMode::Silent);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Pinnacle ERP");
}
