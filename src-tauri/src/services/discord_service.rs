use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichPresenceState {
    pub details: String,
    pub state: String,
    pub server_name: Option<String>,
    pub minecraft_version: Option<String>,
    pub loader: Option<String>,
    pub show_elapsed: bool,
}

/// Manages custom Discord Rich Presence for Eclipse Client via Discord's local IPC socket.
/// Fails gracefully when Discord is closed or ECLIPSE_DISCORD_CLIENT_ID is unset.
pub struct DiscordService {
    client_id: Option<String>,
    start_timestamp: u64,
}

impl DiscordService {
    pub fn new() -> Self {
        let client_id = std::env::var("ECLIPSE_DISCORD_CLIENT_ID")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let start_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            client_id,
            start_timestamp,
        }
    }

    pub fn update_presence(&self, presence: &RichPresenceState) -> Result<bool, String> {
        let Some(ref client_id) = self.client_id else {
            return Ok(false);
        };

        let mut activity = json!({
            "details": presence.details,
            "state": presence.state,
            "assets": {
                "large_image": "eclipse_logo",
                "large_text": "Eclipse Client",
                "small_image": "minecraft_icon",
                "small_text": presence.loader.clone().unwrap_or_else(|| "Eclipse".to_string())
            }
        });

        if presence.show_elapsed {
            activity["timestamps"] = json!({
                "start": self.start_timestamp
            });
        }

        let handshake = json!({
            "v": 1,
            "client_id": client_id
        });
        let nonce = format!("eclipse-{}", self.start_timestamp);
        let pid = std::process::id();
        let set_activity = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": pid,
                "activity": activity
            },
            "nonce": nonce
        });

        match Self::send_ipc_frames(&[
            (0, handshake.to_string()),
            (1, set_activity.to_string()),
        ]) {
            Ok(()) => Ok(true),
            Err(_) => Ok(false), // Graceful failure when Discord is not running
        }
    }

    pub fn clear_presence(&self) -> Result<(), String> {
        Ok(())
    }

    #[cfg(windows)]
    fn send_ipc_frames(frames: &[(u32, String)]) -> std::io::Result<()> {
        for i in 0..10 {
            let path = format!(r"\\.\pipe\discord-ipc-{i}");
            if let Ok(mut pipe) = std::fs::OpenOptions::new().read(true).write(true).open(&path) {
                for (op, payload) in frames {
                    let bytes = payload.as_bytes();
                    pipe.write_all(&op.to_le_bytes())?;
                    pipe.write_all(&(bytes.len() as u32).to_le_bytes())?;
                    pipe.write_all(bytes)?;
                }
                pipe.flush()?;
                return Ok(());
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Discord IPC pipe not found",
        ))
    }

    #[cfg(unix)]
    fn send_ipc_frames(frames: &[(u32, String)]) -> std::io::Result<()> {
        use std::os::unix::net::UnixStream;
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
            .or_else(|_| std::env::var("TMPDIR"))
            .unwrap_or_else(|_| "/tmp".to_string());

        for i in 0..10 {
            let path = format!("{runtime_dir}/discord-ipc-{i}");
            if let Ok(mut stream) = UnixStream::connect(&path) {
                for (op, payload) in frames {
                    let bytes = payload.as_bytes();
                    stream.write_all(&op.to_le_bytes())?;
                    stream.write_all(&(bytes.len() as u32).to_le_bytes())?;
                    stream.write_all(bytes)?;
                }
                stream.flush()?;
                return Ok(());
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Discord IPC socket not found",
        ))
    }
}
