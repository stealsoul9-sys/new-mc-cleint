use crate::models::{
    CatalogProject, ProjectDependency, ProjectFile, ProjectSource, ProjectType, ProjectVersion,
    SearchQuery,
};
use keyring::Entry;
use reqwest::Client;
use serde_json::Value;

const CURSEFORGE_API_BASE: &str = "https://api.curseforge.com/v1";
const MINECRAFT_GAME_ID: u32 = 432;
const KEYRING_SERVICE: &str = "eclipse-client";
const KEYRING_USER: &str = "curseforge_api_key";

pub struct CurseForgeService {
    client: Client,
}

impl CurseForgeService {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("EclipseClient/1.0.0")
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client }
    }

    /// Reads the official CurseForge API key from secure OS keyring or backend env var.
    /// Never hardcoded and never returned to the frontend.
    pub fn api_key() -> Option<String> {
        if let Ok(entry) = Entry::new(KEYRING_SERVICE, KEYRING_USER) {
            if let Ok(secret) = entry.get_password() {
                let trimmed = secret.trim().to_string();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
            }
        }
        std::env::var("CURSEFORGE_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    pub fn is_configured() -> bool {
        Self::api_key().is_some()
    }

    pub fn save_api_key(key: &str) -> Result<(), String> {
        let entry = Entry::new(KEYRING_SERVICE, KEYRING_USER)
            .map_err(|e| format!("Failed to access OS credential storage: {e}"))?;
        if key.trim().is_empty() {
            let _ = entry.delete_credential();
            return Ok(());
        }
        entry
            .set_password(key.trim())
            .map_err(|e| format!("Failed to save CurseForge API key securely: {e}"))
    }

    fn class_id_for(pt: ProjectType) -> u32 {
        match pt {
            ProjectType::Mod => 6,
            ProjectType::ResourcePack => 12,
            ProjectType::Modpack => 4471,
            ProjectType::ShaderPack => 6552,
        }
    }

    fn loader_type_for(loader: &str) -> Option<u32> {
        match loader.to_lowercase().as_str() {
            "forge" => Some(1),
            "fabric" => Some(4),
            "quilt" => Some(5),
            "neoforge" => Some(6),
            _ => None,
        }
    }

    pub async fn search(&self, q: &SearchQuery) -> Result<(Vec<CatalogProject>, u64), String> {
        let key = Self::api_key().ok_or_else(|| {
            "CurseForge API key is not configured. Add CURSEFORGE_API_KEY in backend environment or Settings → Integrations.".to_string()
        })?;

        let mut params = vec![
            format!("gameId={MINECRAFT_GAME_ID}"),
            format!("classId={}", Self::class_id_for(q.project_type)),
            format!("pageSize={}", q.limit.unwrap_or(20).min(50)),
            format!("index={}", q.offset.unwrap_or(0)),
            format!("searchFilter={}", urlencoding::encode(&q.query)),
        ];

        if let Some(ver) = q.game_version.as_deref().filter(|s| !s.is_empty()) {
            params.push(format!("gameVersion={}", urlencoding::encode(ver)));
        }
        if let Some(loader) = q.loader.as_deref().and_then(Self::loader_type_for) {
            params.push(format!("modLoaderType={loader}"));
        }
        let sort_field = match q.sort.as_deref() {
            Some("updated") => 3,
            Some("newest") => 11,
            _ => 2, // Popularity
        };
        params.push(format!("sortField={sort_field}&sortOrder=desc"));

        let url = format!("{CURSEFORGE_API_BASE}/mods/search?{}", params.join("&"));
        let resp = self
            .client
            .get(&url)
            .header("x-api-key", key)
            .send()
            .await
            .map_err(|e| format!("CurseForge request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("CurseForge API returned HTTP {}", resp.status()));
        }

        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse CurseForge response: {e}"))?;

        let total = json["pagination"]["totalCount"].as_u64().unwrap_or(0);
        let data = json["data"].as_array().cloned().unwrap_or_default();

        let items = data
            .into_iter()
            .map(|m| {
                let author = m["authors"]
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|x| x["name"].as_str())
                    .unwrap_or("Unknown")
                    .to_string();
                let game_versions = m["latestFilesIndexes"]
                    .as_array()
                    .map(|arr| {
                        let mut vs: Vec<String> = arr
                            .iter()
                            .filter_map(|x| x["gameVersion"].as_str().map(String::from))
                            .collect();
                        vs.sort();
                        vs.dedup();
                        vs
                    })
                    .unwrap_or_default();
                let screenshots = m["screenshots"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|s| s["url"].as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let categories = m["categories"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|c| c["name"].as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();

                CatalogProject {
                    id: m["id"].as_u64().unwrap_or(0).to_string(),
                    source: ProjectSource::CurseForge,
                    project_type: q.project_type,
                    slug: m["slug"].as_str().unwrap_or("").to_string(),
                    title: m["name"].as_str().unwrap_or("Untitled").to_string(),
                    description: m["summary"].as_str().unwrap_or("").to_string(),
                    body: None,
                    author,
                    icon_url: m["logo"]["url"].as_str().map(String::from),
                    screenshots,
                    categories,
                    game_versions,
                    loaders: Vec::new(),
                    downloads: m["downloadCount"].as_u64().unwrap_or(0),
                    updated_at: m["dateModified"].as_str().map(String::from),
                    client_side: None,
                    server_side: None,
                    project_url: m["links"]["websiteUrl"]
                        .as_str()
                        .unwrap_or("https://www.curseforge.com/minecraft")
                        .to_string(),
                }
            })
            .collect();

        Ok((items, total))
    }

    pub async fn get_versions(
        &self,
        mod_id: &str,
        game_version: Option<&str>,
        loader: Option<&str>,
    ) -> Result<Vec<ProjectVersion>, String> {
        let key = Self::api_key().ok_or_else(|| {
            "CurseForge API key is not configured.".to_string()
        })?;

        let mut params = Vec::new();
        if let Some(ver) = game_version.filter(|s| !s.is_empty()) {
            params.push(format!("gameVersion={}", urlencoding::encode(ver)));
        }
        if let Some(l) = loader.and_then(Self::loader_type_for) {
            params.push(format!("modLoaderType={l}"));
        }
        let query = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };
        let url = format!("{CURSEFORGE_API_BASE}/mods/{mod_id}/files{query}");

        let resp = self
            .client
            .get(&url)
            .header("x-api-key", key)
            .send()
            .await
            .map_err(|e| format!("CurseForge files request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("CurseForge files API returned HTTP {}", resp.status()));
        }

        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse CurseForge files: {e}"))?;

        let data = json["data"].as_array().cloned().unwrap_or_default();
        Ok(data
            .into_iter()
            .map(|f| {
                let sha1 = f["hashes"].as_array().and_then(|arr| {
                    arr.iter()
                        .find(|h| h["algo"].as_u64() == Some(1))
                        .and_then(|h| h["value"].as_str().map(String::from))
                });
                let deps = f["dependencies"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .map(|d| {
                                let dtype = match d["relationType"].as_u64().unwrap_or(2) {
                                    3 => "required",
                                    2 => "optional",
                                    5 => "incompatible",
                                    _ => "embedded",
                                };
                                ProjectDependency {
                                    project_id: d["modId"].as_u64().map(|id| id.to_string()),
                                    version_id: None,
                                    file_name: None,
                                    dependency_type: dtype.to_string(),
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let dl_url = f["downloadUrl"].as_str().unwrap_or("").to_string();
                let filename = f["fileName"].as_str().unwrap_or("mod.jar").to_string();
                let size = f["fileLength"].as_u64().unwrap_or(0);

                ProjectVersion {
                    id: f["id"].as_u64().unwrap_or(0).to_string(),
                    project_id: mod_id.to_string(),
                    source: ProjectSource::CurseForge,
                    name: f["displayName"].as_str().unwrap_or(&filename).to_string(),
                    version_number: filename.clone(),
                    game_versions: f["gameVersions"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                    loaders: Vec::new(),
                    dependencies: deps,
                    files: vec![ProjectFile {
                        filename,
                        url: dl_url,
                        size,
                        sha1,
                        sha512: None,
                        primary: true,
                    }],
                    date_published: f["fileDate"].as_str().map(String::from),
                }
            })
            .collect())
    }
}
