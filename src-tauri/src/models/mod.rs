pub mod account;
pub mod minecraft_profile;
pub mod resource;
pub mod server;

use serde::{Deserialize, Serialize};

/// Unified mod / modpack / resource / shader project returned by Modrinth or CurseForge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogProject {
    pub id: String,
    pub source: ProjectSource,
    pub project_type: ProjectType,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub body: Option<String>,
    pub author: String,
    pub icon_url: Option<String>,
    pub screenshots: Vec<String>,
    pub categories: Vec<String>,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub downloads: u64,
    pub updated_at: Option<String>,
    pub client_side: Option<String>,
    pub server_side: Option<String>,
    pub project_url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectSource {
    Modrinth,
    CurseForge,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectType {
    Mod,
    ResourcePack,
    ShaderPack,
    Modpack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectVersion {
    pub id: String,
    pub project_id: String,
    pub source: ProjectSource,
    pub name: String,
    pub version_number: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub dependencies: Vec<ProjectDependency>,
    pub files: Vec<ProjectFile>,
    pub date_published: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDependency {
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub file_name: Option<String>,
    pub dependency_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectFile {
    pub filename: String,
    pub url: String,
    pub size: u64,
    pub sha1: Option<String>,
    pub sha512: Option<String>,
    pub primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledItem {
    pub id: String,
    pub profile_id: String,
    pub source: ProjectSource,
    pub project_id: String,
    pub version_id: String,
    pub version_number: String,
    pub project_type: ProjectType,
    pub title: String,
    pub author: String,
    pub filename: String,
    pub icon_url: Option<String>,
    pub enabled: bool,
    pub sha1: Option<String>,
    pub installed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub item_id: String,
    pub title: String,
    pub source: ProjectSource,
    pub current_version: String,
    pub latest_version_id: String,
    pub latest_version_number: String,
    pub project_type: ProjectType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub source: Option<String>,
    pub project_type: ProjectType,
    pub game_version: Option<String>,
    pub loader: Option<String>,
    pub category: Option<String>,
    pub sort: Option<String>,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub items: Vec<CatalogProject>,
    pub total_hits: u64,
    pub curseforge_configured: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityReport {
    pub compatible: bool,
    pub warnings: Vec<String>,
    pub missing_dependencies: Vec<ProjectDependency>,
}
