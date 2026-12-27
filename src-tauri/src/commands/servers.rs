use crate::database::Database;
use crate::models::server::{SaveServerRequest, ServerEntry, ServerStatus};
use chrono::Utc;
use rusqlite::params;
use serde_json::Value;
use std::time::{Duration, Instant};
use tauri::State;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use uuid::Uuid;

#[tauri::command]
pub fn list_servers(db: State<Database>) -> Result<Vec<ServerEntry>, String> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, name, host, port, description, icon_base64, favorite, last_joined, created_at
             FROM servers ORDER BY favorite DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ServerEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                port: row.get(3)?,
                description: row.get(4)?,
                icon_base64: row.get(5)?,
                favorite: row.get::<_, i64>(6)? != 0,
                last_joined: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?;
        rows.collect()
    })
}

#[tauri::command]
pub fn save_server(db: State<Database>, req: SaveServerRequest) -> Result<ServerEntry, String> {
    let now = Utc::now().to_rfc3339();
    let id = req.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let entry = ServerEntry {
        id: id.clone(),
        name: req.name.trim().to_string(),
        host: req.host.trim().to_string(),
        port: if req.port == 0 { 25565 } else { req.port },
        description: req.description.unwrap_or_default(),
        icon_base64: None,
        favorite: req.favorite.unwrap_or(false),
        last_joined: None,
        created_at: now.clone(),
    };

    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO servers (id, name, host, port, description, icon_base64, favorite, last_joined, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, NULL, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               host = excluded.host,
               port = excluded.port,
               description = excluded.description,
               favorite = excluded.favorite",
            params![
                entry.id,
                entry.name,
                entry.host,
                entry.port,
                entry.description,
                if entry.favorite { 1 } else { 0 },
                now
            ],
        )?;
        Ok(())
    })?;

    Ok(entry)
}

#[tauri::command]
pub fn delete_server(db: State<Database>, server_id: String) -> Result<(), String> {
    db.with_conn(|conn| {
        conn.execute("DELETE FROM servers WHERE id = ?1", params![server_id])?;
        Ok(())
    })
}

/// Real Minecraft Server List Ping (SLP) over TCP with 4-second timeout.
/// Never claims a server is online when its status cannot be verified.
#[tauri::command]
pub async fn ping_server(host: String, port: u16) -> ServerStatus {
    let target_port = if port == 0 { 25565 } else { port };
    let addr = format!("{host}:{target_port}");
    let start = Instant::now();

    let connect = tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(&addr)).await;
    let mut stream = match connect {
        Ok(Ok(s)) => s,
        _ => {
            return ServerStatus {
                online: false,
                version_name: None,
                protocol: None,
                players_online: None,
                players_max: None,
                motd: None,
                latency_ms: None,
                favicon_base64: None,
                error: Some("Unable to reach server (offline or unreachable).".to_string()),
            };
        }
    };

    // Build SLP Handshake packet (protocol 767 = 1.21.x, next state = 1 status)
    let mut handshake_data = Vec::new();
    write_varint(&mut handshake_data, 0x00); // Packet ID
    write_varint(&mut handshake_data, 767);
    write_varint(&mut handshake_data, host.len() as i32);
    handshake_data.extend_from_slice(host.as_bytes());
    handshake_data.extend_from_slice(&target_port.to_be_bytes());
    write_varint(&mut handshake_data, 1);

    let mut packet = Vec::new();
    write_varint(&mut packet, handshake_data.len() as i32);
    packet.extend_from_slice(&handshake_data);
    // Status Request packet (length 1, packet ID 0)
    packet.extend_from_slice(&[0x01, 0x00]);

    if stream.write_all(&packet).await.is_err() {
        return offline_err("Failed to send status handshake.");
    }

    let result = tokio::time::timeout(Duration::from_secs(4), read_slp_json(&mut stream)).await;
    let latency_ms = start.elapsed().as_millis() as u64;

    match result {
        Ok(Ok(json)) => {
            let motd = match &json["description"] {
                Value::String(s) => Some(s.clone()),
                Value::Object(obj) => obj.get("text").and_then(|v| v.as_str()).map(String::from),
                _ => None,
            };
            ServerStatus {
                online: true,
                version_name: json["version"]["name"].as_str().map(String::from),
                protocol: json["version"]["protocol"].as_i64().map(|v| v as i32),
                players_online: json["players"]["online"].as_u64().map(|v| v as u32),
                players_max: json["players"]["max"].as_u64().map(|v| v as u32),
                motd,
                latency_ms: Some(latency_ms),
                favicon_base64: json["favicon"].as_str().map(String::from),
                error: None,
            }
        }
        _ => offline_err("Server did not return a valid status response."),
    }
}

fn offline_err(msg: &str) -> ServerStatus {
    ServerStatus {
        online: false,
        version_name: None,
        protocol: None,
        players_online: None,
        players_max: None,
        motd: None,
        latency_ms: None,
        favicon_base64: None,
        error: Some(msg.to_string()),
    }
}

fn write_varint(buf: &mut Vec<u8>, mut val: i32) {
    loop {
        let mut temp = (val & 0x7f) as u8;
        val = ((val as u32) >> 7) as i32;
        if val != 0 {
            temp |= 0x80;
        }
        buf.push(temp);
        if val == 0 {
            break;
        }
    }
}

async fn read_varint(stream: &mut TcpStream) -> Result<i32, ()> {
    let mut num_read = 0;
    let mut result = 0i32;
    loop {
        let mut byte = [0u8; 1];
        stream.read_exact(&mut byte).await.map_err(|_| ())?;
        let val = (byte[0] & 0x7f) as i32;
        result |= val << (7 * num_read);
        num_read += 1;
        if num_read > 5 {
            return Err(());
        }
        if (byte[0] & 0x80) == 0 {
            break;
        }
    }
    Ok(result)
}

async fn read_slp_json(stream: &mut TcpStream) -> Result<Value, ()> {
    let _packet_len = read_varint(stream).await?;
    let packet_id = read_varint(stream).await?;
    if packet_id != 0 {
        return Err(());
    }
    let json_len = read_varint(stream).await? as usize;
    if json_len == 0 || json_len > 2 * 1024 * 1024 {
        return Err(());
    }
    let mut buf = vec![0u8; json_len];
    stream.read_exact(&mut buf).await.map_err(|_| ())?;
    serde_json::from_slice(&buf).map_err(|_| ())
}
