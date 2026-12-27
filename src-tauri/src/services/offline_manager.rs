use crate::database::Database;
use crate::models::minecraft_profile::MinecraftProfile;
use std::path::Path;
use uuid::Uuid;

pub struct OfflineManager;

impl OfflineManager {
    /// Generates a deterministic offline player UUID matching Minecraft's OfflinePlayer:<name> scheme.
    pub fn offline_uuid(username: &str) -> String {
        let input = format!("OfflinePlayer:{username}");
        let id = Uuid::new_v3(&Uuid::NAMESPACE_OID, input.as_bytes());
        id.hyphenated().to_string()
    }

    /// Checks whether a profile has its cached client jar and version manifest ready for offline launch.
    pub fn can_launch_offline(db: &Database, profile: &MinecraftProfile) -> Result<(), String> {
        let version_dir = db.versions_dir().join(&profile.minecraft_version);
        let client_jar = version_dir.join(format!("{}.jar", profile.minecraft_version));
        let manifest = version_dir.join(format!("{}.json", profile.minecraft_version));

        if !manifest.exists() {
            return Err(format!(
                "Version metadata for Minecraft {} is not cached locally. Connect to the internet in Online Mode to install it first.",
                profile.minecraft_version
            ));
        }
        if !client_jar.exists() {
            return Err(format!(
                "Client JAR for Minecraft {} is not cached locally. Install it in Online Mode before launching offline.",
                profile.minecraft_version
            ));
        }
        if !Path::new(&profile.game_dir).exists() {
            std::fs::create_dir_all(&profile.game_dir)
                .map_err(|e| format!("Failed to prepare profile directory: {e}"))?;
        }
        Ok(())
    }

    /// Performs a quick non-blocking connectivity probe to determine if online services are reachable.
    pub async fn check_connectivity() -> bool {
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(3))
            .build()
        {
            Ok(c) => c,
            Err(_) => return false,
        };
        client
            .head("https://api.modrinth.com/v2/tag/loader")
            .send()
            .await
            .map(|r| r.status().is_success() || r.status().is_redirection())
            .unwrap_or(false)
    }
}
