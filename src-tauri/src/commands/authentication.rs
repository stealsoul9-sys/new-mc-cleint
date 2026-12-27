use crate::database::Database;
use crate::models::account::{Account, AccountType, DeviceCodeSession, SecureTokenBundle};
use chrono::{Duration, Utc};
use keyring::Entry;
use reqwest::Client;
use rusqlite::params;
use serde_json::{json, Value};
use tauri::State;
use uuid::Uuid;

const KEYRING_SERVICE: &str = "eclipse-client-accounts";
const MS_DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBL_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_AUTH_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

fn ms_client_id() -> Result<String, String> {
    std::env::var("ECLIPSE_MS_CLIENT_ID")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Microsoft OAuth Client ID (ECLIPSE_MS_CLIENT_ID) is not configured in the backend environment."
                .to_string()
        })
}

pub fn save_tokens(account_id: &str, bundle: &SecureTokenBundle) -> Result<(), String> {
    let entry = Entry::new(KEYRING_SERVICE, account_id)
        .map_err(|e| format!("Failed to access OS credential storage: {e}"))?;
    let serialized = serde_json::to_string(bundle).map_err(|e| e.to_string())?;
    entry
        .set_password(&serialized)
        .map_err(|e| format!("Failed to securely persist auth tokens: {e}"))
}

pub fn load_tokens(account_id: &str) -> Result<SecureTokenBundle, String> {
    let entry = Entry::new(KEYRING_SERVICE, account_id)
        .map_err(|e| format!("Failed to access OS credential storage: {e}"))?;
    let raw = entry
        .get_password()
        .map_err(|e| format!("No stored session found in OS credential store: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("Corrupted credential bundle: {e}"))
}

#[tauri::command]
pub async fn start_microsoft_login() -> Result<DeviceCodeSession, String> {
    let client_id = ms_client_id()?;
    let client = Client::new();
    let resp = client
        .post(MS_DEVICE_CODE_URL)
        .form(&[
            ("client_id", client_id.as_str()),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .map_err(|e| format!("Microsoft OAuth request failed: {e}"))?;

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Microsoft OAuth response: {e}"))?;

    if let Some(err) = json["error_description"].as_str() {
        return Err(err.to_string());
    }

    Ok(DeviceCodeSession {
        device_code: json["device_code"].as_str().unwrap_or("").to_string(),
        user_code: json["user_code"].as_str().unwrap_or("").to_string(),
        verification_uri: json["verification_uri"]
            .as_str()
            .unwrap_or("https://microsoft.com/link")
            .to_string(),
        expires_in: json["expires_in"].as_u64().unwrap_or(900),
        interval: json["interval"].as_u64().unwrap_or(5),
        message: json["message"].as_str().unwrap_or("").to_string(),
    })
}

#[tauri::command]
pub async fn complete_microsoft_login(
    db: State<'_, Database>,
    device_code: String,
) -> Result<Account, String> {
    let client_id = ms_client_id()?;
    let client = Client::new();

    // 1. Exchange device_code for Microsoft OAuth tokens
    let ms_resp = client
        .post(MS_TOKEN_URL)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id.as_str()),
            ("device_code", device_code.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("Token exchange failed: {e}"))?;
    let ms_json: Value = ms_resp.json().await.map_err(|e| e.to_string())?;

    if let Some(err) = ms_json["error"].as_str() {
        return Err(format!(
            "Microsoft authentication pending or failed: {}",
            ms_json["error_description"].as_str().unwrap_or(err)
        ));
    }

    let ms_access = ms_json["access_token"]
        .as_str()
        .ok_or_else(|| "Missing Microsoft access token".to_string())?
        .to_string();
    let ms_refresh = ms_json["refresh_token"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let (mc_access, mc_expires_in, username, mc_uuid) =
        exchange_ms_for_minecraft(&client, &ms_access).await?;

    let account_id = Uuid::new_v4().to_string();
    let expires_at = (Utc::now() + Duration::seconds(mc_expires_in)).to_rfc3339();
    let avatar_url = format!("https://crafatar.com/avatars/{mc_uuid}?size=64&overlay");

    // Store sensitive tokens ONLY in OS keyring — never in SQLite or frontend
    save_tokens(
        &account_id,
        &SecureTokenBundle {
            ms_access_token: ms_access,
            ms_refresh_token: ms_refresh,
            mc_access_token: mc_access,
            mc_expires_at: expires_at.clone(),
        },
    )?;

    let account = Account {
        id: account_id.clone(),
        account_type: AccountType::Microsoft,
        username: username.clone(),
        uuid: mc_uuid.clone(),
        avatar_url: Some(avatar_url.clone()),
        active: true,
        expires_at: Some(expires_at.clone()),
        status: "authenticated".to_string(),
    };

    db.with_conn(|conn| {
        conn.execute("UPDATE accounts SET active = 0", [])?;
        conn.execute(
            "INSERT INTO accounts (id, account_type, username, uuid, avatar_url, active, expires_at, status)
             VALUES (?1, 'microsoft', ?2, ?3, ?4, 1, ?5, 'authenticated')",
            params![account_id, username, mc_uuid, avatar_url, expires_at],
        )?;
        Ok(())
    })?;

    Ok(account)
}

#[tauri::command]
pub async fn refresh_microsoft_account(
    db: State<'_, Database>,
    account_id: String,
) -> Result<Account, String> {
    let client_id = ms_client_id()?;
    let existing = load_tokens(&account_id)?;
    let client = Client::new();

    let ms_resp = client
        .post(MS_TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id.as_str()),
            ("refresh_token", existing.ms_refresh_token.as_str()),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .map_err(|e| format!("Microsoft token refresh failed: {e}"))?;
    let ms_json: Value = ms_resp.json().await.map_err(|e| e.to_string())?;

    let ms_access = ms_json["access_token"]
        .as_str()
        .ok_or_else(|| "Refresh failed: missing access_token".to_string())?
        .to_string();
    let ms_refresh = ms_json["refresh_token"]
        .as_str()
        .unwrap_or(&existing.ms_refresh_token)
        .to_string();

    let (mc_access, mc_expires_in, username, mc_uuid) =
        exchange_ms_for_minecraft(&client, &ms_access).await?;
    let expires_at = (Utc::now() + Duration::seconds(mc_expires_in)).to_rfc3339();
    let avatar_url = format!("https://crafatar.com/avatars/{mc_uuid}?size=64&overlay");

    save_tokens(
        &account_id,
        &SecureTokenBundle {
            ms_access_token: ms_access,
            ms_refresh_token: ms_refresh,
            mc_access_token: mc_access,
            mc_expires_at: expires_at.clone(),
        },
    )?;

    db.with_conn(|conn| {
        conn.execute(
            "UPDATE accounts SET username = ?2, avatar_url = ?3, expires_at = ?4, status = 'authenticated' WHERE id = ?1",
            params![account_id, username, avatar_url, expires_at],
        )?;
        Ok(())
    })?;

    Ok(Account {
        id: account_id,
        account_type: AccountType::Microsoft,
        username,
        uuid: mc_uuid,
        avatar_url: Some(avatar_url),
        active: true,
        expires_at: Some(expires_at),
        status: "authenticated".to_string(),
    })
}

async fn exchange_ms_for_minecraft(
    client: &Client,
    ms_access_token: &str,
) -> Result<(String, i64, String, String), String> {
    // Xbox Live Auth
    let xbl_resp: Value = client
        .post(XBL_AUTH_URL)
        .json(&json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={ms_access_token}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }))
        .send()
        .await
        .map_err(|e| format!("Xbox Live auth failed: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let xbl_token = xbl_resp["Token"]
        .as_str()
        .ok_or_else(|| "Missing Xbox Live token".to_string())?;
    let user_hash = xbl_resp["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or_else(|| "Missing Xbox user hash".to_string())?;

    // XSTS Auth
    let xsts_resp: Value = client
        .post(XSTS_AUTH_URL)
        .json(&json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl_token]
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }))
        .send()
        .await
        .map_err(|e| format!("XSTS auth failed: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let xsts_token = xsts_resp["Token"]
        .as_str()
        .ok_or_else(|| "XSTS authorization failed (check Xbox account status).".to_string())?;

    // Minecraft Services login
    let mc_resp: Value = client
        .post(MC_AUTH_URL)
        .json(&json!({
            "identityToken": format!("XBL3.0 x={user_hash};{xsts_token}")
        }))
        .send()
        .await
        .map_err(|e| format!("Minecraft services auth failed: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let mc_access = mc_resp["access_token"]
        .as_str()
        .ok_or_else(|| "Missing Minecraft access token".to_string())?
        .to_string();
    let expires_in = mc_resp["expires_in"].as_i64().unwrap_or(86400);

    // Fetch Minecraft profile (verifies ownership)
    let prof_resp = client
        .get(MC_PROFILE_URL)
        .bearer_auth(&mc_access)
        .send()
        .await
        .map_err(|e| format!("Minecraft profile check failed: {e}"))?;

    if !prof_resp.status().is_success() {
        return Err(
            "This Microsoft account does not own Minecraft: Java Edition.".to_string(),
        );
    }

    let prof_json: Value = prof_resp.json().await.map_err(|e| e.to_string())?;
    let username = prof_json["name"]
        .as_str()
        .ok_or_else(|| "Missing Minecraft username".to_string())?
        .to_string();
    let uuid = prof_json["id"]
        .as_str()
        .ok_or_else(|| "Missing Minecraft UUID".to_string())?
        .to_string();

    Ok((mc_access, expires_in, username, uuid))
}
