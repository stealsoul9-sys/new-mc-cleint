use crate::commands::authentication::load_tokens;
use crate::database::Database;
use crate::models::account::{Account, AccountType};
use crate::models::minecraft_profile::{MinecraftProfile, ModLoader};
use crate::models::resource::JavaInstallation;
use crate::services::java_manager::JavaManager;
use crate::services::minecraft_installer::MinecraftInstaller;
use crate::services::offline_manager::OfflineManager;
use chrono::Utc;
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn detect_java() -> Vec<JavaInstallation> {
    JavaManager::detect_installations()
}

#[tauri::command]
pub async fn check_online_status() -> bool {
    OfflineManager::check_connectivity().await
}

#[tauri::command]
pub fn launch_minecraft(
    db: State<Database>,
    profile_id: String,
    offline_mode: bool,
    server_host: Option<String>,
    server_port: Option<u16>,
) -> Result<String, String> {
    let profile: MinecraftProfile = db.with_conn(|conn| {
        conn.query_row(
            "SELECT id, name, minecraft_version, loader, loader_version, game_dir, java_path,
                    memory_mb, jvm_args, width, height, installed, last_played, created_at
             FROM profiles WHERE id = ?1",
            params![profile_id],
            |row| {
                let l: String = row.get(3)?;
                Ok(MinecraftProfile {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    minecraft_version: row.get(2)?,
                    loader: ModLoader::from_str_lossy(&l),
                    loader_version: row.get(4)?,
                    game_dir: row.get(5)?,
                    java_path: row.get(6)?,
                    memory_mb: row.get(7)?,
                    jvm_args: row.get(8)?,
                    width: row.get(9)?,
                    height: row.get(10)?,
                    installed: row.get::<_, i64>(11)? != 0,
                    last_played: row.get(12)?,
                    created_at: row.get(13)?,
                })
            },
        )
    })?;

    let account: Account = db.with_conn(|conn| {
        conn.query_row(
            "SELECT id, account_type, username, uuid, avatar_url, active, expires_at, status
             FROM accounts ORDER BY active DESC LIMIT 1",
            [],
            |row| {
                let at: String = row.get(1)?;
                Ok(Account {
                    id: row.get(0)?,
                    account_type: if at == "microsoft" {
                        AccountType::Microsoft
                    } else {
                        AccountType::Offline
                    },
                    username: row.get(2)?,
                    uuid: row.get(3)?,
                    avatar_url: row.get(4)?,
                    active: row.get::<_, i64>(5)? != 0,
                    expires_at: row.get(6)?,
                    status: row.get(7)?,
                })
            },
        )
    })?;

    let mc_token = if !offline_mode && matches!(account.account_type, AccountType::Microsoft) {
        Some(load_tokens(&account.id)?.mc_access_token)
    } else {
        None
    };

    MinecraftInstaller::launch_profile(
        &db,
        &profile,
        &account,
        mc_token.as_deref(),
        offline_mode,
        server_host.as_deref(),
        server_port,
    )?;

    let now = Utc::now().to_rfc3339();
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE profiles SET last_played = ?1 WHERE id = ?2",
            params![now, profile_id],
        )?;
        Ok(())
    })?;

    Ok(format!(
        "Launched '{}' (Minecraft {} — {}) via Eclipse Client.",
        profile.name,
        profile.minecraft_version,
        profile.loader.as_str()
    ))
}
