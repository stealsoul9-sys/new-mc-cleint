use crate::database::Database;
use crate::models::minecraft_profile::{CreateProfileRequest, MinecraftProfile, ModLoader};
use chrono::Utc;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_profiles(db: State<Database>) -> Result<Vec<MinecraftProfile>, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, name, minecraft_version, loader, loader_version, game_dir, java_path,
                    memory_mb, jvm_args, width, height, installed, last_played, created_at
             FROM profiles ORDER BY last_played DESC, created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let loader_str: String = row.get(3)?;
            Ok(MinecraftProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                minecraft_version: row.get(2)?,
                loader: ModLoader::from_str_lossy(&loader_str),
                loader_version: row.get(4)?,
                game_dir: row.get(5)?,
                java_path: row.get(6)?,
                memory_mb: row.get::<_, u32>(7)?,
                jvm_args: row.get(8)?,
                width: row.get::<_, u32>(9)?,
                height: row.get::<_, u32>(10)?,
                installed: row.get::<_, i64>(11)? != 0,
                last_played: row.get(12)?,
                created_at: row.get(13)?,
            })
        })?;
        rows.collect()
    })
}

#[tauri::command]
pub fn create_profile(
    db: State<Database>,
    req: CreateProfileRequest,
) -> Result<MinecraftProfile, String> {
    let id = Uuid::new_v4().to_string();
    let slug = req
        .name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>();
    let dir = db.profiles_dir().join(format!("{slug}-{}", &id[..8]));

    // Strictly isolated directories per profile
    for sub in ["mods", "resourcepacks", "shaderpacks", "saves", "screenshots", "config"] {
        std::fs::create_dir_all(dir.join(sub))
            .map_err(|e| format!("Failed to create profile directory '{sub}': {e}"))?;
    }

    let now = Utc::now().to_rfc3339();
    let memory_mb = req.memory_mb.unwrap_or(4096);
    let game_dir = dir.to_string_lossy().to_string();

    let installed = db
        .versions_dir()
        .join(&req.minecraft_version)
        .join(format!("{}.jar", req.minecraft_version))
        .exists();

    let profile = MinecraftProfile {
        id: id.clone(),
        name: req.name.clone(),
        minecraft_version: req.minecraft_version.clone(),
        loader: req.loader,
        loader_version: req.loader_version.clone(),
        game_dir: game_dir.clone(),
        java_path: req.java_path.clone(),
        memory_mb,
        jvm_args: String::new(),
        width: 1280,
        height: 720,
        installed,
        last_played: None,
        created_at: now.clone(),
    };

    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO profiles (id, name, minecraft_version, loader, loader_version, game_dir,
                                   java_path, memory_mb, jvm_args, width, height, installed,
                                   last_played, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, '', 1280, 720, ?9, NULL, ?10)",
            params![
                id,
                req.name,
                req.minecraft_version,
                req.loader.as_str(),
                req.loader_version,
                game_dir,
                req.java_path,
                memory_mb,
                if installed { 1 } else { 0 },
                now
            ],
        )?;
        Ok(())
    })?;

    Ok(profile)
}

#[tauri::command]
pub fn delete_profile(db: State<Database>, profile_id: String) -> Result<(), String> {
    db.with_conn(|conn| {
        conn.execute("DELETE FROM profiles WHERE id = ?1", params![profile_id])?;
        Ok(())
    })
}
