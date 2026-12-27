use crate::database::Database;
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSubmission {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub description: String,
    pub category: String,
    pub region: String,
    pub supported_versions: String,
    pub community_url: Option<String>,
    pub status: String,
    pub submitted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitServerRequest {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub description: String,
    pub category: String,
    pub region: String,
    pub supported_versions: String,
    pub community_url: Option<String>,
}

pub struct ServerDiscoveryService;

impl ServerDiscoveryService {
    /// Stores a user/community server submission locally for moderation review.
    /// Does not fabricate popularity rankings or player counts.
    pub fn submit(db: &Database, req: SubmitServerRequest) -> Result<ServerSubmission, String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let sub = ServerSubmission {
            id: id.clone(),
            name: req.name.trim().to_string(),
            host: req.host.trim().to_string(),
            port: if req.port == 0 { 25565 } else { req.port },
            description: req.description.trim().to_string(),
            category: req.category,
            region: req.region,
            supported_versions: req.supported_versions,
            community_url: req.community_url,
            status: "pending_review".to_string(),
            submitted_at: now.clone(),
        };
        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO server_submissions
                 (id, name, host, port, description, category, region, supported_versions, community_url, status, submitted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    sub.id,
                    sub.name,
                    sub.host,
                    sub.port,
                    sub.description,
                    sub.category,
                    sub.region,
                    sub.supported_versions,
                    sub.community_url,
                    sub.status,
                    sub.submitted_at
                ],
            )?;
            Ok(())
        })?;
        Ok(sub)
    }

    pub fn list_submissions(db: &Database) -> Result<Vec<ServerSubmission>, String> {
        db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, host, port, description, category, region, supported_versions, community_url, status, submitted_at
                 FROM server_submissions ORDER BY submitted_at DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ServerSubmission {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    host: r.get(2)?,
                    port: r.get(3)?,
                    description: r.get(4)?,
                    category: r.get(5)?,
                    region: r.get(6)?,
                    supported_versions: r.get(7)?,
                    community_url: r.get(8)?,
                    status: r.get(9)?,
                    submitted_at: r.get(10)?,
                })
            })?;
            rows.collect()
        })
    }
}
