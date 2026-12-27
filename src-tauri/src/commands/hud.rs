use crate::database::Database;
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HudLayoutBundle {
    pub profile_id: String,
    pub preset_name: String,
    pub layout_json: String,
    pub crosshair_json: String,
    pub keybinds_json: String,
    pub updated_at: String,
}

#[tauri::command]
pub fn load_hud_layout(db: State<Database>, profile_id: String) -> Result<Option<HudLayoutBundle>, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT profile_id, preset_name, layout_json, crosshair_json, keybinds_json, updated_at
             FROM hud_layouts WHERE profile_id = ?1",
        )?;
        let mut rows = stmt.query(params![profile_id])?;
        if let Some(r) = rows.next()? {
            Ok(Some(HudLayoutBundle {
                profile_id: r.get(0)?,
                preset_name: r.get(1)?,
                layout_json: r.get(2)?,
                crosshair_json: r.get(3)?,
                keybinds_json: r.get(4)?,
                updated_at: r.get(5)?,
            }))
        } else {
            Ok(None)
        }
    })
}

/// Saves HUD layout, crosshair, and keybinds to SQLite AND syncs JSON directly to
/// `<profile>/config/eclipse_client.json` for the Eclipse in-game Fabric mod.
#[tauri::command]
pub fn save_hud_layout(
    db: State<Database>,
    profile_id: String,
    preset_name: String,
    layout_json: String,
    crosshair_json: String,
    keybinds_json: String,
) -> Result<HudLayoutBundle, String> {
    let now = Utc::now().to_rfc3339();
    let bundle = HudLayoutBundle {
        profile_id: profile_id.clone(),
        preset_name: preset_name.clone(),
        layout_json: layout_json.clone(),
        crosshair_json: crosshair_json.clone(),
        keybinds_json: keybinds_json.clone(),
        updated_at: now.clone(),
    };

    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO hud_layouts (profile_id, preset_name, layout_json, crosshair_json, keybinds_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(profile_id) DO UPDATE SET
               preset_name = excluded.preset_name,
               layout_json = excluded.layout_json,
               crosshair_json = excluded.crosshair_json,
               keybinds_json = excluded.keybinds_json,
               updated_at = excluded.updated_at",
            params![profile_id, preset_name, layout_json, crosshair_json, keybinds_json, now],
        )?;
        Ok(())
    })?;

    // Sync config JSON into profile's config folder for in-game Fabric mod
    if let Ok(game_dir) = db.with_conn(|conn| {
        conn.query_row(
            "SELECT game_dir FROM profiles WHERE id = ?1",
            params![profile_id],
            |r| r.get::<_, String>(0),
        )
    }) {
        let cfg_dir = PathBuf::from(game_dir).join("config");
        let _ = std::fs::create_dir_all(&cfg_dir);
        let synced = serde_json::to_string_pretty(&bundle).unwrap_or_default();
        let _ = std::fs::write(cfg_dir.join("eclipse_client.json"), synced);
    }

    Ok(bundle)
}
