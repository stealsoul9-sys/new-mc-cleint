pub mod commands;
pub mod database;
pub mod models;
pub mod services;

use commands::discord_rpc::DiscordState;
use database::Database;
use services::discord_service::DiscordService;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = dotenvy::dotenv();
    let db = Database::initialize().expect("Failed to initialize Eclipse Client database");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(db)
        .manage(DiscordState(Mutex::new(DiscordService::new())))
        .invoke_handler(tauri::generate_handler![
            commands::accounts::list_accounts,
            commands::accounts::add_offline_account,
            commands::accounts::switch_account,
            commands::accounts::remove_account,
            commands::authentication::start_microsoft_login,
            commands::authentication::complete_microsoft_login,
            commands::authentication::refresh_microsoft_account,
            commands::profiles::list_profiles,
            commands::profiles::create_profile,
            commands::profiles::delete_profile,
            commands::versions::get_minecraft_versions,
            commands::versions::install_minecraft_version,
            commands::loaders::get_loader_versions,
            commands::minecraft::detect_java,
            commands::minecraft::check_online_status,
            commands::minecraft::launch_minecraft,
            commands::mods::search_catalog,
            commands::mods::get_project_versions,
            commands::mods::list_installed_items,
            commands::mods::install_catalog_item,
            commands::mods::toggle_installed_item,
            commands::mods::remove_installed_item,
            commands::mods::check_updates,
            commands::resource_packs::import_resource_pack_zip,
            commands::resource_packs::list_local_worlds,
            commands::resource_packs::backup_world,
            commands::shaders::import_shader_zip,
            commands::servers::list_servers,
            commands::servers::save_server,
            commands::servers::delete_server,
            commands::servers::ping_server,
            commands::discord_rpc::update_discord_presence,
            commands::discord_rpc::clear_discord_presence,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::set_curseforge_api_key,
            commands::performance::detect_hardware,
            commands::performance::get_optimization_catalog,
            commands::cosmetics::list_cosmetics,
            commands::cosmetics::import_cape_png,
            commands::cosmetics::toggle_cosmetic,
            commands::cosmetics::remove_cosmetic,
            commands::hud::load_hud_layout,
            commands::hud::save_hud_layout,
            commands::onboarding::get_onboarding_state,
            commands::onboarding::save_onboarding_state,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running Eclipse Client");
}
