use crate::database::Database;
use crate::models::resource::LauncherSettings;
use crate::services::curseforge::CurseForgeService;
use tauri::State;

#[tauri::command]
pub fn get_settings(db: State<Database>) -> Result<LauncherSettings, String> {
    let get_bool = |k: &str, default: bool| -> bool {
        db.get_setting(k)
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(default)
    };
    let get_u32 = |k: &str, default: u32| -> u32 {
        db.get_setting(k)
            .ok()
            .flatten()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };

    Ok(LauncherSettings {
        offline_mode: get_bool("offline_mode", false),
        default_memory_mb: get_u32("default_memory_mb", 4096),
        default_java_path: db.get_setting("default_java_path")?.filter(|s| !s.is_empty()),
        close_on_launch: get_bool("close_on_launch", false),
        discord_enabled: get_bool("discord_enabled", true),
        discord_show_activity: get_bool("discord_show_activity", true),
        discord_show_version: get_bool("discord_show_version", true),
        discord_show_server: get_bool("discord_show_server", false),
        discord_show_elapsed: get_bool("discord_show_elapsed", true),
        curseforge_api_key_configured: CurseForgeService::is_configured(),
        data_directory: db.base_dir.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub fn save_settings(db: State<Database>, settings: LauncherSettings) -> Result<(), String> {
    db.set_setting("offline_mode", &settings.offline_mode.to_string())?;
    db.set_setting("default_memory_mb", &settings.default_memory_mb.to_string())?;
    db.set_setting(
        "default_java_path",
        settings.default_java_path.as_deref().unwrap_or(""),
    )?;
    db.set_setting("close_on_launch", &settings.close_on_launch.to_string())?;
    db.set_setting("discord_enabled", &settings.discord_enabled.to_string())?;
    db.set_setting(
        "discord_show_activity",
        &settings.discord_show_activity.to_string(),
    )?;
    db.set_setting(
        "discord_show_version",
        &settings.discord_show_version.to_string(),
    )?;
    db.set_setting(
        "discord_show_server",
        &settings.discord_show_server.to_string(),
    )?;
    db.set_setting(
        "discord_show_elapsed",
        &settings.discord_show_elapsed.to_string(),
    )?;
    Ok(())
}

#[tauri::command]
pub fn set_curseforge_api_key(api_key: String) -> Result<bool, String> {
    CurseForgeService::save_api_key(&api_key)?;
    Ok(CurseForgeService::is_configured())
}
