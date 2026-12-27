#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod demo;
mod fdc;
mod migration;
mod off;
mod recipes;
mod secrets;
mod updates;

use std::sync::Mutex;

use tauri::Manager;

const MAIN_WINDOW: &str = "main";

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let new_dir = app.path().app_data_dir()?;
            let legacy_dir = app.path().data_dir()?.join(migration::CAPTAIN_ID);
            let (dir, migration_error, prefer_legacy_key) = migration::choose_data_dir(&new_dir, &legacy_dir);
            if let Some(e) = migration_error {
                eprintln!("quiethealth: {e}");
            }
            std::fs::create_dir_all(&dir)?;
            let key = secrets::data_key(prefer_legacy_key)?;
            let store = qh_store::Store::open(&dir.join("quiethealth.db"), &key)?;
            app.manage(Mutex::new(store));
            updates::start_timer(dir.clone());
            app.manage(dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::open_link,
            commands::add_weight,
            commands::list_weights,
            commands::add_dose,
            commands::list_doses,
            commands::add_glucose,
            commands::list_glucose,
            commands::add_water,
            commands::list_water,
            commands::add_vital,
            commands::list_vitals,
            commands::lookup_barcode,
            commands::add_food,
            commands::search_foods,
            commands::log_food,
            commands::list_food_log,
            commands::import_recipe,
            commands::parse_recipe_html,
            commands::add_recipe,
            commands::update_recipe,
            commands::read_image,
            commands::list_recipes,
            commands::recipe_image,
            commands::log_recipe,
            commands::add_medication,
            commands::update_medication,
            commands::list_medications,
            commands::delete_entry,
            commands::get_setting,
            commands::set_setting,
            commands::get_update_state,
            commands::get_update_consent,
            commands::set_update_consent,
            commands::check_updates_now,
            commands::get_update_check_interval,
            commands::set_update_check_interval,
            demo::seed_demo,
            demo::clear_demo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running QuietHealth");
}
