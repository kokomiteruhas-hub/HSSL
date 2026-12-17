// Cangkang desktop tipis: satu perintah yang meneruskan JSON ke kontrak API core.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};

#[tauri::command]
async fn hsl_call(api: State<'_, Arc<Mutex<hsl_api::Api>>>, request: String) -> Result<String, String> {
    Ok(api.lock().unwrap_or_else(|p| p.into_inner()).call(&request))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let saves = app.path().app_data_dir()?.join("saves");
            app.manage(hsl_api::start_host(saves));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![hsl_call])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
