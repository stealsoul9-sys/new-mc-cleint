use crate::models::resource::DownloadProgressEvent;
use futures_util::StreamExt;
use reqwest::Client;
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;

pub struct DownloadManager {
    client: Client,
}

impl DownloadManager {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("EclipseClient/1.0.0 (Minecraft Desktop Client)")
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Downloads a file asynchronously with retries, SHA-1/SHA-512 verification, and Tauri progress events.
    pub async fn download_file(
        &self,
        app: Option<&AppHandle>,
        task_id: &str,
        label: &str,
        url: &str,
        dest: &Path,
        expected_sha1: Option<&str>,
        expected_sha512: Option<&str>,
        max_retries: u32,
    ) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("Failed to create parent dir for {}: {e}", dest.display()))?;
        }

        // Skip download if file already exists and matches expected hash.
        if dest.exists() && (expected_sha1.is_some() || expected_sha512.is_some()) {
            if Self::verify_file_hashes(dest, expected_sha1, expected_sha512).await.is_ok() {
                if let Some(handle) = app {
                    let _ = handle.emit(
                        "eclipse://download-progress",
                        DownloadProgressEvent {
                            task_id: task_id.to_string(),
                            label: label.to_string(),
                            bytes_downloaded: 0,
                            total_bytes: None,
                            percent: 100.0,
                            status: "cached".to_string(),
                        },
                    );
                }
                return Ok(());
            }
        }

        let tmp_dest = dest.with_extension("part");
        let mut last_err = String::new();

        for attempt in 0..=max_retries {
            if attempt > 0 {
                let backoff = Duration::from_millis(500 * (1 << (attempt - 1).min(4)));
                tokio::time::sleep(backoff).await;
            }

            match self
                .try_stream_download(app, task_id, label, url, &tmp_dest)
                .await
            {
                Ok(()) => {
                    if let Err(hash_err) =
                        Self::verify_file_hashes(&tmp_dest, expected_sha1, expected_sha512).await
                    {
                        let _ = fs::remove_file(&tmp_dest).await;
                        last_err = hash_err;
                        continue;
                    }
                    fs::rename(&tmp_dest, dest)
                        .await
                        .map_err(|e| format!("Failed to finalize download {}: {e}", dest.display()))?;

                    if let Some(handle) = app {
                        let _ = handle.emit(
                            "eclipse://download-progress",
                            DownloadProgressEvent {
                                task_id: task_id.to_string(),
                                label: label.to_string(),
                                bytes_downloaded: 0,
                                total_bytes: None,
                                percent: 100.0,
                                status: "completed".to_string(),
                            },
                        );
                    }
                    return Ok(());
                }
                Err(e) => {
                    let _ = fs::remove_file(&tmp_dest).await;
                    last_err = e;
                }
            }
        }

        if let Some(handle) = app {
            let _ = handle.emit(
                "eclipse://download-progress",
                DownloadProgressEvent {
                    task_id: task_id.to_string(),
                    label: label.to_string(),
                    bytes_downloaded: 0,
                    total_bytes: None,
                    percent: 0.0,
                    status: format!("failed: {last_err}"),
                },
            );
        }
        Err(format!("Download failed after {} retries: {last_err}", max_retries))
    }

    async fn try_stream_download(
        &self,
        app: Option<&AppHandle>,
        task_id: &str,
        label: &str,
        url: &str,
        tmp_dest: &Path,
    ) -> Result<(), String> {
        let resp = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("HTTP {} returned for {url}", resp.status()));
        }

        let total_bytes = resp.content_length();
        let mut file = File::create(tmp_dest)
            .await
            .map_err(|e| format!("Failed to create temp file: {e}"))?;

        let mut stream = resp.bytes_stream();
        let mut downloaded: u64 = 0;
        let mut last_emit: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| format!("Stream read error: {e}"))?;
            file.write_all(&bytes)
                .await
                .map_err(|e| format!("File write error: {e}"))?;
            downloaded += bytes.len() as u64;

            if let Some(handle) = app {
                if downloaded - last_emit >= 64 * 1024 || total_bytes == Some(downloaded) {
                    last_emit = downloaded;
                    let percent = total_bytes
                        .map(|t| if t > 0 { (downloaded as f32 / t as f32) * 100.0 } else { 0.0 })
                        .unwrap_or(0.0);
                    let _ = handle.emit(
                        "eclipse://download-progress",
                        DownloadProgressEvent {
                            task_id: task_id.to_string(),
                            label: label.to_string(),
                            bytes_downloaded: downloaded,
                            total_bytes,
                            percent,
                            status: "downloading".to_string(),
                        },
                    );
                }
            }
        }

        file.flush()
            .await
            .map_err(|e| format!("File flush error: {e}"))?;
        Ok(())
    }

    pub async fn verify_file_hashes(
        path: &Path,
        expected_sha1: Option<&str>,
        expected_sha512: Option<&str>,
    ) -> Result<(), String> {
        if expected_sha1.is_none() && expected_sha512.is_none() {
            return Ok(());
        }
        let data = fs::read(path)
            .await
            .map_err(|e| format!("Failed to read file for verification: {e}"))?;

        if let Some(exp1) = expected_sha1 {
            let mut hasher = Sha1::new();
            hasher.update(&data);
            let actual = hex::encode(hasher.finalize());
            if !actual.eq_ignore_ascii_case(exp1) {
                return Err(format!("SHA-1 mismatch: expected {exp1}, got {actual}"));
            }
        }

        if let Some(exp512) = expected_sha512 {
            let mut hasher = Sha512::new();
            hasher.update(&data);
            let actual = hex::encode(hasher.finalize());
            if !actual.eq_ignore_ascii_case(exp512) {
                return Err(format!("SHA-512 mismatch: expected {exp512}, got {actual}"));
            }
        }

        Ok(())
    }
}
