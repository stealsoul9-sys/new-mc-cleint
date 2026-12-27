use crate::database::Database;
use crate::models::minecraft_profile::MinecraftVersionSummary;
use crate::services::minecraft_installer::MinecraftInstaller;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn get_minecraft_versions(
    db: State<'_, Database>,
    include_snapshots: bool,
    offline_only: bool,
) -> Result<Vec<MinecraftVersionSummary>, String> {
    if offline_only {
        return Ok(MinecraftInstaller::list_cached_versions(&db));
    }
    let installer = MinecraftInstaller::new();
    match installer.fetch_versions(&db, include_snapshots).await {
        Ok(list) => Ok(list),
        Err(_) => Ok(MinecraftInstaller::list_cached_versions(&db)),
    }
}

#[tauri::command]
pub async fn install_minecraft_version(
    app: AppHandle,
    db: State<'_, Database>,
    version: String,
) -> Result<(), String> {
    let installer = MinecraftInstaller::new();
    installer
        .install_vanilla_version(Some(&app), &db, &version)
        .await
}
