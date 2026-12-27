use crate::database::Database;
use crate::models::resource::LocalWorld;
use base64::Engine;
use chrono::{DateTime, Utc};
use rusqlite::params;
use std::path::{Path, PathBuf};
use tauri::State;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

#[tauri::command]
pub fn import_resource_pack_zip(
    db: State<Database>,
    profile_id: String,
    source_path: String,
) -> Result<String, String> {
    let game_dir: String = db.with_conn(|conn| {
        conn.query_row(
            "SELECT game_dir FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| r.get(0),
        )
    })?;
    let src = Path::new(&source_path);
    let fname = src
        .file_name()
        .ok_or_else(|| "Invalid resource pack path".to_string())?;
    let dest = PathBuf::from(&game_dir).join("resourcepacks").join(fname);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::copy(src, &dest).map_err(|e| format!("Failed to import resource pack: {e}"))?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn list_local_worlds(db: State<Database>, profile_id: String) -> Result<Vec<LocalWorld>, String> {
    let game_dir: String = db.with_conn(|conn| {
        conn.query_row(
            "SELECT game_dir FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| r.get(0),
        )
    })?;
    let saves_dir = PathBuf::from(&game_dir).join("saves");
    if !saves_dir.exists() {
        return Ok(vec![]);
    }

    let mut worlds = Vec::new();
    for entry in std::fs::read_dir(&saves_dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        if !path.is_dir() || !path.join("level.dat").exists() {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().to_string();
        let meta = std::fs::metadata(path.join("level.dat")).ok();
        let last_played = meta
            .and_then(|m| m.modified().ok())
            .map(|t| DateTime::<Utc>::from(t).to_rfc3339());
        let size_bytes = WalkDir::new(&path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter_map(|e| e.metadata().ok())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum();

        let icon_path = path.join("icon.png");
        let icon_base64 = if icon_path.exists() {
            std::fs::read(&icon_path).ok().map(|bytes| {
                format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(bytes)
                )
            })
        } else {
            None
        };

        worlds.push(LocalWorld {
            display_name: folder_name.clone(),
            folder_name,
            path: path.to_string_lossy().to_string(),
            last_played,
            size_bytes,
            icon_base64,
        });
    }
    Ok(worlds)
}

#[tauri::command]
pub fn backup_world(db: State<Database>, world_path: String) -> Result<String, String> {
    let src = Path::new(&world_path);
    let name = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("world");
    let ts = Utc::now().format("%Y%m%d-%H%M%S");
    let out_path = db.backups_dir().join(format!("{name}-{ts}.zip"));

    let file = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            let rel = p
                .strip_prefix(src)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(rel, options).map_err(|e| e.to_string())?;
            let data = std::fs::read(p).map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut zip, &data).map_err(|e| e.to_string())?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(out_path.to_string_lossy().to_string())
}
