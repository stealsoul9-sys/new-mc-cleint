use crate::database::Database;
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnboardingState {
    pub completed: bool,
    pub current_step: u32,
    pub language: String,
    pub display_name: String,
    pub performance_profile: String,
}

#[tauri::command]
pub fn get_onboarding_state(db: State<Database>) -> Result<OnboardingState, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT completed, current_step, language, display_name, performance_profile
             FROM onboarding_state WHERE id = 1",
        )?;
        let mut rows = stmt.query([])?;
        if let Some(r) = rows.next()? {
            Ok(OnboardingState {
                completed: r.get::<_, i64>(0)? != 0,
                current_step: r.get::<_, u32>(1)?,
                language: r.get(2)?,
                display_name: r.get(3)?,
                performance_profile: r.get(4)?,
            })
        } else {
            Ok(OnboardingState {
                completed: false,
                current_step: 0,
                language: "en".to_string(),
                display_name: String::new(),
                performance_profile: "balanced".to_string(),
            })
        }
    })
}

#[tauri::command]
pub fn save_onboarding_state(
    db: State<Database>,
    state: OnboardingState,
) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO onboarding_state (id, completed, current_step, language, display_name, performance_profile, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
               completed = excluded.completed,
               current_step = excluded.current_step,
               language = excluded.language,
               display_name = excluded.display_name,
               performance_profile = excluded.performance_profile,
               updated_at = excluded.updated_at",
            params![
                if state.completed { 1 } else { 0 },
                state.current_step,
                state.language,
                state.display_name,
                state.performance_profile,
                now
            ],
        )?;
        Ok(())
    })
}
