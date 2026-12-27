use crate::database::Database;
use crate::models::minecraft_profile::{MinecraftProfile, ModLoader};
use crate::models::{
    CatalogProject, CompatibilityReport, InstalledItem, ProjectSource, ProjectType, ProjectVersion,
    SearchQuery, SearchResponse, UpdateCheckResult,
};
use crate::services::curseforge::CurseForgeService;
use crate::services::dependency_resolver::DependencyResolver;
use crate::services::download_manager::DownloadManager;
use crate::services::modrinth::ModrinthService;
use chrono::Utc;
use rusqlite::params;
use std::path::PathBuf;
use tauri::{AppHandle, State};
use uuid::Uuid;

fn folder_for(pt: ProjectType) -> &'static str {
    match pt {
        ProjectType::Mod => "mods",
        ProjectType::ResourcePack => "resourcepacks",
        ProjectType::ShaderPack => "shaderpacks",
        ProjectType::Modpack => "modpacks",
    }
}

fn source_str(s: ProjectSource) -> &'static str {
    match s {
        ProjectSource::Modrinth => "modrinth",
        ProjectSource::CurseForge => "curseforge",
        ProjectSource::Local => "local",
    }
}

fn pt_str(pt: ProjectType) -> &'static str {
    match pt {
        ProjectType::Mod => "mod",
        ProjectType::ResourcePack => "resource_pack",
        ProjectType::ShaderPack => "shader_pack",
        ProjectType::Modpack => "modpack",
    }
}

fn parse_source(s: &str) -> ProjectSource {
    match s {
        "curseforge" => ProjectSource::CurseForge,
        "local" => ProjectSource::Local,
        _ => ProjectSource::Modrinth,
    }
}

fn parse_pt(s: &str) -> ProjectType {
    match s {
        "resource_pack" => ProjectType::ResourcePack,
        "shader_pack" => ProjectType::ShaderPack,
        "modpack" => ProjectType::Modpack,
        _ => ProjectType::Mod,
    }
}

fn list_installed_items_inner(
    db: &Database,
    profile_id: &str,
    project_type: Option<ProjectType>,
) -> Result<Vec<InstalledItem>, String> {
    db.with_conn(|conn| {
        let sql = if project_type.is_some() {
            "SELECT id, profile_id, source, project_id, version_id, version_number, project_type,
                    title, author, filename, icon_url, enabled, sha1, installed_at
             FROM installed_items WHERE profile_id = ?1 AND project_type = ?2 ORDER BY title ASC"
        } else {
            "SELECT id, profile_id, source, project_id, version_id, version_number, project_type,
                    title, author, filename, icon_url, enabled, sha1, installed_at
             FROM installed_items WHERE profile_id = ?1 ORDER BY title ASC"
        };
        let mut stmt = conn.prepare(sql)?;
        let map_row = |row: &rusqlite::Row| {
            let src: String = row.get(2)?;
            let pt: String = row.get(6)?;
            Ok(InstalledItem {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                source: parse_source(&src),
                project_id: row.get(3)?,
                version_id: row.get(4)?,
                version_number: row.get(5)?,
                project_type: parse_pt(&pt),
                title: row.get(7)?,
                author: row.get(8)?,
                filename: row.get(9)?,
                icon_url: row.get(10)?,
                enabled: row.get::<_, i64>(11)? != 0,
                sha1: row.get(12)?,
                installed_at: row.get(13)?,
            })
        };
        let rows = if let Some(pt) = project_type {
            stmt.query_map(params![profile_id, pt_str(pt)], map_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map(params![profile_id], map_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        Ok(rows)
    })
}

#[tauri::command]
pub async fn search_catalog(query: SearchQuery) -> Result<SearchResponse, String> {
    let cf_configured = CurseForgeService::is_configured();
    let mut items: Vec<CatalogProject> = Vec::new();
    let mut total_hits: u64 = 0;
    let mut warnings: Vec<String> = Vec::new();

    let requested_source = query.source.as_deref().unwrap_or("all");

    if requested_source == "all" || requested_source == "modrinth" {
        let mr = ModrinthService::new();
        match mr.search(&query).await {
            Ok((mut mr_items, mr_total)) => {
                items.append(&mut mr_items);
                total_hits += mr_total;
            }
            Err(e) => warnings.push(format!("Modrinth: {e}")),
        }
    }

    if requested_source == "all" || requested_source == "curseforge" {
        if cf_configured {
            let cf = CurseForgeService::new();
            match cf.search(&query).await {
                Ok((mut cf_items, cf_total)) => {
                    items.append(&mut cf_items);
                    total_hits += cf_total;
                }
                Err(e) => warnings.push(format!("CurseForge: {e}")),
            }
        } else if requested_source == "curseforge" {
            warnings.push(
                "CurseForge API key is not configured. Set CURSEFORGE_API_KEY in backend environment or Settings → Integrations."
                    .to_string(),
            );
        }
    }

    Ok(SearchResponse {
        items,
        total_hits,
        curseforge_configured: cf_configured,
        warnings,
    })
}

#[tauri::command]
pub async fn get_project_versions(
    source: ProjectSource,
    project_id: String,
    game_version: Option<String>,
    loader: Option<String>,
) -> Result<Vec<ProjectVersion>, String> {
    match source {
        ProjectSource::Modrinth => {
            ModrinthService::new()
                .get_versions(&project_id, game_version.as_deref(), loader.as_deref())
                .await
        }
        ProjectSource::CurseForge => {
            CurseForgeService::new()
                .get_versions(&project_id, game_version.as_deref(), loader.as_deref())
                .await
        }
        ProjectSource::Local => Ok(vec![]),
    }
}

#[tauri::command]
pub fn list_installed_items(
    db: State<Database>,
    profile_id: String,
    project_type: Option<ProjectType>,
) -> Result<Vec<InstalledItem>, String> {
    list_installed_items_inner(&db, &profile_id, project_type)
}

#[tauri::command]
pub async fn install_catalog_item(
    app: AppHandle,
    db: State<'_, Database>,
    profile_id: String,
    project: CatalogProject,
    version: ProjectVersion,
) -> Result<(InstalledItem, CompatibilityReport), String> {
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

    let installed = list_installed_items_inner(&db, &profile_id, None)?;
    let report = DependencyResolver::check_compatibility(
        &profile,
        project.project_type,
        &version,
        &installed,
    );

    let file = version
        .files
        .iter()
        .find(|f| f.primary)
        .or_else(|| version.files.first())
        .ok_or_else(|| "Selected version contains no downloadable files.".to_string())?;

    if file.url.is_empty() {
        return Err("Download URL unavailable for this file (third-party distribution may be restricted).".to_string());
    }

    let dest = PathBuf::from(&profile.game_dir)
        .join(folder_for(project.project_type))
        .join(&file.filename);

    let dm = DownloadManager::new();
    dm.download_file(
        Some(&app),
        &format!("item-{}", project.id),
        &format!("{} ({})", project.title, version.version_number),
        &file.url,
        &dest,
        file.sha1.as_deref(),
        file.sha512.as_deref(),
        3,
    )
    .await?;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let item = InstalledItem {
        id: id.clone(),
        profile_id: profile_id.clone(),
        source: project.source,
        project_id: project.id.clone(),
        version_id: version.id.clone(),
        version_number: version.version_number.clone(),
        project_type: project.project_type,
        title: project.title.clone(),
        author: project.author.clone(),
        filename: file.filename.clone(),
        icon_url: project.icon_url.clone(),
        enabled: true,
        sha1: file.sha1.clone(),
        installed_at: now.clone(),
    };

    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO installed_items (id, profile_id, source, project_id, version_id, version_number,
                                          project_type, title, author, filename, icon_url, enabled, sha1, installed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1, ?12, ?13)",
            params![
                id,
                profile_id,
                source_str(project.source),
                project.id,
                version.id,
                version.version_number,
                pt_str(project.project_type),
                project.title,
                project.author,
                file.filename,
                project.icon_url,
                file.sha1,
                now
            ],
        )?;
        Ok(())
    })?;

    Ok((item, report))
}

#[tauri::command]
pub fn toggle_installed_item(
    db: State<Database>,
    item_id: String,
    enabled: bool,
) -> Result<(), String> {
    let (profile_id, project_type, filename) = db.with_conn(|conn| {
        conn.query_row(
            "SELECT profile_id, project_type, filename FROM installed_items WHERE id = ?1",
            params![item_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
    })?;
    let game_dir: String = db.with_conn(|conn| {
        conn.query_row(
            "SELECT game_dir FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| r.get(0),
        )
    })?;

    let folder = folder_for(parse_pt(&project_type));
    let base_name = filename.trim_end_matches(".disabled");
    let new_name = if enabled {
        base_name.to_string()
    } else {
        format!("{base_name}.disabled")
    };

    let old_path = PathBuf::from(&game_dir).join(folder).join(&filename);
    let new_path = PathBuf::from(&game_dir).join(folder).join(&new_name);
    if old_path.exists() && old_path != new_path {
        std::fs::rename(&old_path, &new_path)
            .map_err(|e| format!("Failed to rename file: {e}"))?;
    }

    db.with_conn(|conn| {
        conn.execute(
            "UPDATE installed_items SET enabled = ?1, filename = ?2 WHERE id = ?3",
            params![if enabled { 1 } else { 0 }, new_name, item_id],
        )?;
        Ok(())
    })
}

#[tauri::command]
pub fn remove_installed_item(db: State<Database>, item_id: String) -> Result<(), String> {
    let (profile_id, project_type, filename) = db.with_conn(|conn| {
        conn.query_row(
            "SELECT profile_id, project_type, filename FROM installed_items WHERE id = ?1",
            params![item_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
    })?;
    let game_dir: String = db.with_conn(|conn| {
        conn.query_row(
            "SELECT game_dir FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| r.get(0),
        )
    })?;

    let path = PathBuf::from(&game_dir)
        .join(folder_for(parse_pt(&project_type)))
        .join(&filename);
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }

    db.with_conn(|conn| {
        conn.execute("DELETE FROM installed_items WHERE id = ?1", params![item_id])?;
        Ok(())
    })
}

#[tauri::command]
pub async fn check_updates(
    db: State<'_, Database>,
    profile_id: String,
) -> Result<Vec<UpdateCheckResult>, String> {
    let profile_info: (String, String) = db.with_conn(|conn| {
        conn.query_row(
            "SELECT minecraft_version, loader FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    })?;

    let items = list_installed_items_inner(&db, &profile_id, None)?;
    let mr = ModrinthService::new();
    let cf = CurseForgeService::new();
    let mut updates = Vec::new();

    for item in items {
        let versions_res = match item.source {
            ProjectSource::Modrinth => {
                mr.get_versions(
                    &item.project_id,
                    Some(&profile_info.0),
                    Some(&profile_info.1),
                )
                .await
            }
            ProjectSource::CurseForge if CurseForgeService::is_configured() => {
                cf.get_versions(
                    &item.project_id,
                    Some(&profile_info.0),
                    Some(&profile_info.1),
                )
                .await
            }
            _ => continue,
        };

        if let Ok(versions) = versions_res {
            if let Some(latest) = versions.first() {
                if latest.id != item.version_id {
                    updates.push(UpdateCheckResult {
                        item_id: item.id,
                        title: item.title,
                        source: item.source,
                        current_version: item.version_number,
                        latest_version_id: latest.id.clone(),
                        latest_version_number: latest.version_number.clone(),
                        project_type: item.project_type,
                    });
                }
            }
        }
    }

    Ok(updates)
}
