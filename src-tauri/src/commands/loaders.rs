use crate::models::minecraft_profile::{LoaderVersionSummary, ModLoader};
use crate::services::minecraft_installer::MinecraftInstaller;

#[tauri::command]
pub async fn get_loader_versions(
    loader: ModLoader,
    minecraft_version: String,
) -> Result<Vec<LoaderVersionSummary>, String> {
    let installer = MinecraftInstaller::new();
    installer
        .fetch_loader_versions(loader, &minecraft_version)
        .await
}
