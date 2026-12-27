use crate::database::Database;
use rusqlite::params;
use std::path::{Path, PathBuf};
use tauri::State;

#[tauri::command]
pub fn import_shader_zip(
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
        .ok_or_else(|| "Invalid shader pack path".to_string())?;
    let dest = PathBuf::from(&game_dir).join("shaderpacks").join(fname);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::copy(src, &dest).map_err(|e| format!("Failed to import shader pack: {e}"))?;
    Ok(dest.to_string_lossy().to_string())
}
