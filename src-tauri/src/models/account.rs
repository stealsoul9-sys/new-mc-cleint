use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountType {
    Microsoft,
    Offline,
}

/// Public account metadata safe to return to the frontend.
/// Access tokens and refresh tokens are NEVER stored here or sent to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub account_type: AccountType,
    pub username: String,
    pub uuid: String,
    pub avatar_url: Option<String>,
    pub active: bool,
    pub expires_at: Option<String>,
    pub status: String,
}

/// Response from initiating Microsoft OAuth Device Code flow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeSession {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

/// Internal credential bundle stored exclusively in OS keyring.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecureTokenBundle {
    pub ms_access_token: String,
    pub ms_refresh_token: String,
    pub mc_access_token: String,
    pub mc_expires_at: String,
}
