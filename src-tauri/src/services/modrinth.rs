use crate::models::{
    CatalogProject, ProjectDependency, ProjectFile, ProjectSource, ProjectType, ProjectVersion,
    SearchQuery,
};
use reqwest::Client;
use serde_json::Value;

const MODRINTH_API_BASE: &str = "https://api.modrinth.com/v2";

pub struct ModrinthService {
    client: Client,
}

impl ModrinthService {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("EclipseClient/1.0.0 (https://github.com/eclipse-client)")
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client }
    }

    fn map_project_type(pt: ProjectType) -> &'static str {
        match pt {
            ProjectType::Mod => "mod",
            ProjectType::ResourcePack => "resourcepack",
            ProjectType::ShaderPack => "shader",
            ProjectType::Modpack => "modpack",
        }
    }

    pub async fn search(&self, q: &SearchQuery) -> Result<(Vec<CatalogProject>, u64), String> {
        let mut facets: Vec<Vec<String>> = vec![vec![format!(
            "project_type:{}",
            Self::map_project_type(q.project_type)
        )]];

        if let Some(ver) = q.game_version.as_deref().filter(|s| !s.is_empty()) {
            facets.push(vec![format!("versions:{ver}")]);
        }
        if let Some(loader) = q.loader.as_deref().filter(|s| !s.is_empty() && *s != "vanilla") {
            facets.push(vec![format!("categories:{loader}")]);
        }
        if let Some(cat) = q.category.as_deref().filter(|s| !s.is_empty()) {
            facets.push(vec![format!("categories:{cat}")]);
        }

        let facets_json = serde_json::to_string(&facets).map_err(|e| e.to_string())?;
        let index = match q.sort.as_deref() {
            Some("updated") => "updated",
            Some("newest") => "newest",
            Some("follows") => "follows",
            _ => "downloads",
        };
        let limit = q.limit.unwrap_or(20).min(100);
        let offset = q.offset.unwrap_or(0);

        let url = format!(
            "{MODRINTH_API_BASE}/search?query={}&facets={}&index={index}&limit={limit}&offset={offset}",
            urlencoding::encode(&q.query),
            urlencoding::encode(&facets_json)
        );

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Modrinth request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Modrinth API returned HTTP {}", resp.status()));
        }

        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse Modrinth response: {e}"))?;

        let total_hits = json["total_hits"].as_u64().unwrap_or(0);
        let hits = json["hits"].as_array().cloned().unwrap_or_default();

        let items = hits
            .into_iter()
            .map(|h| {
                let slug = h["slug"].as_str().unwrap_or("").to_string();
                let type_path = Self::map_project_type(q.project_type);
                CatalogProject {
                    id: h["project_id"].as_str().unwrap_or("").to_string(),
                    source: ProjectSource::Modrinth,
                    project_type: q.project_type,
                    slug: slug.clone(),
                    title: h["title"].as_str().unwrap_or("Untitled").to_string(),
                    description: h["description"].as_str().unwrap_or("").to_string(),
                    body: None,
                    author: h["author"].as_str().unwrap_or("Unknown").to_string(),
                    icon_url: h["icon_url"].as_str().map(|s| s.to_string()),
                    screenshots: h["gallery"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    categories: h["categories"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    game_versions: h["versions"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    loaders: Vec::new(),
                    downloads: h["downloads"].as_u64().unwrap_or(0),
                    updated_at: h["date_modified"].as_str().map(|s| s.to_string()),
                    client_side: h["client_side"].as_str().map(|s| s.to_string()),
                    server_side: h["server_side"].as_str().map(|s| s.to_string()),
                    project_url: format!("https://modrinth.com/{type_path}/{slug}"),
                }
            })
            .collect();

        Ok((items, total_hits))
    }

    pub async fn get_project(&self, id_or_slug: &str) -> Result<CatalogProject, String> {
        let url = format!("{MODRINTH_API_BASE}/project/{}", urlencoding::encode(id_or_slug));
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Modrinth project request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Modrinth project API returned HTTP {}", resp.status()));
        }

        let p: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse Modrinth project: {e}"))?;

        let pt_str = p["project_type"].as_str().unwrap_or("mod");
        let project_type = match pt_str {
            "resourcepack" => ProjectType::ResourcePack,
            "shader" => ProjectType::ShaderPack,
            "modpack" => ProjectType::Modpack,
            _ => ProjectType::Mod,
        };
        let slug = p["slug"].as_str().unwrap_or("").to_string();

        Ok(CatalogProject {
            id: p["id"].as_str().unwrap_or("").to_string(),
            source: ProjectSource::Modrinth,
            project_type,
            slug: slug.clone(),
            title: p["title"].as_str().unwrap_or("Untitled").to_string(),
            description: p["description"].as_str().unwrap_or("").to_string(),
            body: p["body"].as_str().map(|s| s.to_string()),
            author: p["team"].as_str().unwrap_or("Modrinth Team").to_string(),
            icon_url: p["icon_url"].as_str().map(|s| s.to_string()),
            screenshots: p["gallery"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v["url"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            categories: p["categories"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            game_versions: p["game_versions"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            loaders: p["loaders"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            downloads: p["downloads"].as_u64().unwrap_or(0),
            updated_at: p["updated"].as_str().map(|s| s.to_string()),
            client_side: p["client_side"].as_str().map(|s| s.to_string()),
            server_side: p["server_side"].as_str().map(|s| s.to_string()),
            project_url: format!("https://modrinth.com/{pt_str}/{slug}"),
        })
    }

    pub async fn get_versions(
        &self,
        project_id: &str,
        game_version: Option<&str>,
        loader: Option<&str>,
    ) -> Result<Vec<ProjectVersion>, String> {
        let mut params: Vec<String> = Vec::new();
        if let Some(v) = game_version.filter(|s| !s.is_empty()) {
            let arr = serde_json::to_string(&vec![v]).unwrap_or_default();
            params.push(format!("game_versions={}", urlencoding::encode(&arr)));
        }
        if let Some(l) = loader.filter(|s| !s.is_empty() && *s != "vanilla") {
            let arr = serde_json::to_string(&vec![l]).unwrap_or_default();
            params.push(format!("loaders={}", urlencoding::encode(&arr)));
        }

        let query = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };
        let url = format!(
            "{MODRINTH_API_BASE}/project/{}/version{query}",
            urlencoding::encode(project_id)
        );

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Modrinth versions request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Modrinth versions API returned HTTP {}", resp.status()));
        }

        let list: Vec<Value> = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse Modrinth versions: {e}"))?;

        Ok(list
            .into_iter()
            .map(|v| ProjectVersion {
                id: v["id"].as_str().unwrap_or("").to_string(),
                project_id: v["project_id"].as_str().unwrap_or(project_id).to_string(),
                source: ProjectSource::Modrinth,
                name: v["name"].as_str().unwrap_or("").to_string(),
                version_number: v["version_number"].as_str().unwrap_or("").to_string(),
                game_versions: v["game_versions"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default(),
                loaders: v["loaders"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default(),
                dependencies: v["dependencies"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|d| ProjectDependency {
                                project_id: d["project_id"].as_str().map(String::from),
                                version_id: d["version_id"].as_str().map(String::from),
                                file_name: d["file_name"].as_str().map(String::from),
                                dependency_type: d["dependency_type"]
                                    .as_str()
                                    .unwrap_or("optional")
                                    .to_string(),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                files: v["files"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|f| ProjectFile {
                                filename: f["filename"].as_str().unwrap_or("").to_string(),
                                url: f["url"].as_str().unwrap_or("").to_string(),
                                size: f["size"].as_u64().unwrap_or(0),
                                sha1: f["hashes"]["sha1"].as_str().map(String::from),
                                sha512: f["hashes"]["sha512"].as_str().map(String::from),
                                primary: f["primary"].as_bool().unwrap_or(false),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                date_published: v["date_published"].as_str().map(String::from),
            })
            .collect())
    }
}
