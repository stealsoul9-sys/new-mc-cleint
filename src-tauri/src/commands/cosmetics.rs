use crate::database::Database;
use base64::Engine;
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosmeticItem {
    pub id: String,
    pub profile_id: Option<String>,
    pub kind: String,
    pub name: String,
    pub asset_path: String,
    pub visibility_scope: String, // "local_preview" | "eclipse_supported" | "server_authorized" | "official_account"
    pub enabled: bool,
    pub preview_data_url: Option<String>,
}

#[tauri::command]
pub fn list_cosmetics(db: State<Database>) -> Result<Vec<CosmeticItem>, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, profile_id, kind, name, asset_path, visibility_scope, enabled
             FROM cosmetics ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            let asset_path: String = r.get(4)?;
            let preview_data_url = std::fs::read(&asset_path).ok().map(|bytes| {
                format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(bytes)
                )
            });
            Ok(CosmeticItem {
                id: r.get(0)?,
                profile_id: r.get(1)?,
                kind: r.get(2)?,
                name: r.get(3)?,
                asset_path,
                visibility_scope: r.get(5)?,
                enabled: r.get::<_, i64>(6)? != 0,
                preview_data_url,
            })
        })?;
        rows.collect()
    })
}

/// Imports and validates a user-supplied Minecraft cape PNG (64x32 or 22x17 ratio) verbatim.
/// Stored as `local_preview` so it is never falsely advertised as visible to other players.
#[tauri::command]
pub fn import_cape_png(
    db: State<Database>,
    name: String,
    source_path: String,
    profile_id: Option<String>,
) -> Result<CosmeticItem, String> {
    let bytes = std::fs::read(&source_path)
        .map_err(|e| format!("Failed to read cape file: {e}"))?;
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Invalid file: cape must be a valid PNG image.".to_string());
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if width < 22 || height < 17 || width > 2048 || height > 1024 {
        return Err(format!(
            "Unsupported cape dimensions ({width}x{height}). Standard Minecraft capes use 64x32."
        ));
    }

    let id = Uuid::new_v4().to_string();
    let dest_name = format!("cape-{}.png", &id[..8]);
    let dest = db.capes_dir().join(&dest_name);
    std::fs::copy(Path::new(&source_path), &dest)
        .map_err(|e| format!("Failed to save cape asset: {e}"))?;

    let asset_path = dest.to_string_lossy().to_string();
    let now = Utc::now().to_rfc3339();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO cosmetics (id, profile_id, kind, name, asset_path, visibility_scope, enabled, created_at)
             VALUES (?1, ?2, 'cape', ?3, ?4, 'local_preview', 1, ?5)",
            params![id, profile_id, name.trim(), asset_path, now],
        )?;
        Ok(())
    })?;

    Ok(CosmeticItem {
        id,
        profile_id,
        kind: "cape".to_string(),
        name: name.trim().to_string(),
        asset_path,
        visibility_scope: "local_preview".to_string(),
        enabled: true,
        preview_data_url: Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )),
    })
}

#[tauri::command]
pub fn toggle_cosmetic(db: State<Database>, id: String, enabled: bool) -> Result<(), String> {
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE cosmetics SET enabled = ?1 WHERE id = ?2",
            params![if enabled { 1 } else { 0 }, id],
        )?;
        Ok(())
    })
}

#[tauri::command]
pub fn remove_cosmetic(db: State<Database>, id: String) -> Result<(), String> {
    let path: Option<String> = db
        .with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT asset_path FROM cosmetics WHERE id = ?1")?;
            let mut rows = stmt.query(params![id])?;
            Ok(rows.next()?.map(|r| r.get(0)).transpose()?)
        })
        .unwrap_or(None);
    if let Some(p) = path {
        let _ = std::fs::remove_file(p);
    }
    db.with_conn(|conn| {
        conn.execute("DELETE FROM cosmetics WHERE id = ?1", params![id])?;
        Ok(())
    })
}
