use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalWorld {
    pub folder_name: String,
    pub display_name: String,
    pub path: String,
    pub last_played: Option<String>,
    pub size_bytes: u64,
    pub icon_base64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgressEvent {
    pub task_id: String,
    pub label: String,
    pub bytes_downloaded: u64,
    pub total_bytes: Option<u64>,
    pub percent: f32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherSettings {
    pub offline_mode: bool,
    pub default_memory_mb: u32,
    pub default_java_path: Option<String>,
    pub close_on_launch: bool,
    pub discord_enabled: bool,
    pub discord_show_activity: bool,
    pub discord_show_version: bool,
    pub discord_show_server: bool,
    pub discord_show_elapsed: bool,
    pub curseforge_api_key_configured: bool,
    pub data_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstallation {
    pub path: String,
    pub version: String,
    pub major: u32,
}
