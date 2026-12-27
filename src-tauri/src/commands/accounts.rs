use crate::database::Database;
use crate::models::account::{Account, AccountType};
use crate::services::offline_manager::OfflineManager;
use keyring::Entry;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;

const KEYRING_SERVICE: &str = "eclipse-client-accounts";

#[tauri::command]
pub fn list_accounts(db: State<Database>) -> Result<Vec<Account>, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, account_type, username, uuid, avatar_url, active, expires_at, status
             FROM accounts ORDER BY active DESC, username ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let atype: String = row.get(1)?;
            Ok(Account {
                id: row.get(0)?,
                account_type: if atype == "microsoft" {
                    AccountType::Microsoft
                } else {
                    AccountType::Offline
                },
                username: row.get(2)?,
                uuid: row.get(3)?,
                avatar_url: row.get(4)?,
                active: row.get::<_, i64>(5)? != 0,
                expires_at: row.get(6)?,
                status: row.get(7)?,
            })
        })?;
        rows.collect()
    })
}

#[tauri::command]
pub fn add_offline_account(db: State<Database>, username: String) -> Result<Account, String> {
    let trimmed = username.trim();
    if trimmed.len() < 3 || trimmed.len() > 16 {
        return Err("Offline player username must be between 3 and 16 characters.".to_string());
    }
    if !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Offline username may only contain letters, numbers, and underscores.".to_string());
    }

    let id = Uuid::new_v4().to_string();
    let uuid = OfflineManager::offline_uuid(trimmed);
    let account = Account {
        id: id.clone(),
        account_type: AccountType::Offline,
        username: trimmed.to_string(),
        uuid: uuid.clone(),
        avatar_url: None,
        active: true,
        expires_at: None,
        status: "offline_profile".to_string(),
    };

    db.with_conn(|conn| {
        conn.execute("UPDATE accounts SET active = 0", [])?;
        conn.execute(
            "INSERT INTO accounts (id, account_type, username, uuid, avatar_url, active, expires_at, status)
             VALUES (?1, 'offline', ?2, ?3, NULL, 1, NULL, 'offline_profile')",
            params![id, trimmed, uuid],
        )?;
        Ok(())
    })?;

    Ok(account)
}

#[tauri::command]
pub fn switch_account(db: State<Database>, account_id: String) -> Result<(), String> {
    db.with_conn(|conn| {
        conn.execute("UPDATE accounts SET active = 0", [])?;
        conn.execute(
            "UPDATE accounts SET active = 1 WHERE id = ?1",
            params![account_id],
        )?;
        Ok(())
    })
}

#[tauri::command]
pub fn remove_account(db: State<Database>, account_id: String) -> Result<(), String> {
    // Clean up any tokens stored in OS keyring
    if let Ok(entry) = Entry::new(KEYRING_SERVICE, &account_id) {
        let _ = entry.delete_credential();
    }
    db.with_conn(|conn| {
        conn.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])?;
        Ok(())
    })
}
