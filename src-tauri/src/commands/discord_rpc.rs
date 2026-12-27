use crate::services::discord_service::{DiscordService, RichPresenceState};
use std::sync::Mutex;
use tauri::State;

pub struct DiscordState(pub Mutex<DiscordService>);

#[tauri::command]
pub fn update_discord_presence(
    state: State<DiscordState>,
    presence: RichPresenceState,
) -> Result<bool, String> {
    let svc = state.0.lock().map_err(|e| e.to_string())?;
    svc.update_presence(&presence)
}

#[tauri::command]
pub fn clear_discord_presence(state: State<DiscordState>) -> Result<(), String> {
    let svc = state.0.lock().map_err(|e| e.to_string())?;
    svc.clear_presence()
}
