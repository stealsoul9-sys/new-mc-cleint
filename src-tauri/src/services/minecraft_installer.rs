use crate::database::Database;
use crate::models::account::{Account, AccountType};
use crate::models::minecraft_profile::{
    LoaderVersionSummary, MinecraftProfile, MinecraftVersionSummary, ModLoader,
};
use crate::services::download_manager::DownloadManager;
use crate::services::java_manager::JavaManager;
use crate::services::offline_manager::OfflineManager;
use reqwest::Client;
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use tauri::AppHandle;

const MOJANG_VERSION_MANIFEST: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC_META_BASE: &str = "https://meta.fabricmc.net/v2";
const QUILT_META_BASE: &str = "https://meta.quiltmc.org/v3";

pub struct MinecraftInstaller {
    client: Client,
    downloader: DownloadManager,
}

impl MinecraftInstaller {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("EclipseClient/1.0.0")
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            client,
            downloader: DownloadManager::new(),
        }
    }

    pub async fn fetch_versions(
        &self,
        db: &Database,
        include_snapshots: bool,
    ) -> Result<Vec<MinecraftVersionSummary>, String> {
        let resp = self
            .client
            .get(MOJANG_VERSION_MANIFEST)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch Mojang version manifest: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Mojang manifest returned HTTP {}", resp.status()));
        }

        let json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse Mojang manifest: {e}"))?;

        // Cache manifest locally for offline browsing
        let cache_file = db.cache_dir().join("version_manifest_v2.json");
        let _ = std::fs::write(&cache_file, serde_json::to_string(&json).unwrap_or_default());

        let versions = json["versions"].as_array().cloned().unwrap_or_default();
        Ok(versions
            .into_iter()
            .filter_map(|v| {
                let id = v["id"].as_str()?.to_string();
                let vtype = v["type"].as_str().unwrap_or("release").to_string();
                if !include_snapshots && vtype != "release" {
                    return None;
                }
                let installed = db
                    .versions_dir()
                    .join(&id)
                    .join(format!("{id}.jar"))
                    .exists();
                Some(MinecraftVersionSummary {
                    id,
                    version_type: vtype,
                    url: v["url"].as_str().unwrap_or("").to_string(),
                    release_time: v["releaseTime"].as_str().unwrap_or("").to_string(),
                    installed,
                })
            })
            .collect())
    }

    pub fn list_cached_versions(db: &Database) -> Vec<MinecraftVersionSummary> {
        let mut results = Vec::new();
        if let Ok(entries) = std::fs::read_dir(db.versions_dir()) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let id = entry.file_name().to_string_lossy().to_string();
                    let jar = entry.path().join(format!("{id}.jar"));
                    if jar.exists() {
                        results.push(MinecraftVersionSummary {
                            id,
                            version_type: "release".to_string(),
                            url: String::new(),
                            release_time: String::new(),
                            installed: true,
                        });
                    }
                }
            }
        }
        results.sort_by(|a, b| b.id.cmp(&a.id));
        results
    }

    pub async fn fetch_loader_versions(
        &self,
        loader: ModLoader,
        mc_version: &str,
    ) -> Result<Vec<LoaderVersionSummary>, String> {
        match loader {
            ModLoader::Vanilla => Ok(vec![]),
            ModLoader::Fabric => {
                let url = format!(
                    "{FABRIC_META_BASE}/versions/loader/{}",
                    urlencoding::encode(mc_version)
                );
                let list: Vec<Value> = self
                    .client
                    .get(&url)
                    .send()
                    .await
                    .map_err(|e| format!("Fabric Meta API failed: {e}"))?
                    .json()
                    .await
                    .map_err(|e| format!("Failed to parse Fabric loader versions: {e}"))?;

                Ok(list
                    .into_iter()
                    .filter_map(|item| {
                        let ver = item["loader"]["version"].as_str()?.to_string();
                        let stable = item["loader"]["stable"].as_bool().unwrap_or(false);
                        Some(LoaderVersionSummary {
                            loader: "fabric".to_string(),
                            version: ver,
                            stable,
                        })
                    })
                    .collect())
            }
            ModLoader::Quilt => {
                let url = format!(
                    "{QUILT_META_BASE}/versions/loader/{}",
                    urlencoding::encode(mc_version)
                );
                let list: Vec<Value> = self
                    .client
                    .get(&url)
                    .send()
                    .await
                    .map_err(|e| format!("Quilt Meta API failed: {e}"))?
                    .json()
                    .await
                    .map_err(|e| format!("Failed to parse Quilt loader versions: {e}"))?;

                Ok(list
                    .into_iter()
                    .filter_map(|item| {
                        let ver = item["loader"]["version"].as_str()?.to_string();
                        Some(LoaderVersionSummary {
                            loader: "quilt".to_string(),
                            version: ver,
                            stable: true,
                        })
                    })
                    .collect())
            }
            ModLoader::Forge | ModLoader::NeoForge => {
                // Users can supply or install Forge/NeoForge via official installer jars;
                // return metadata placeholder informing UI to trigger official loader fetch.
                Ok(vec![LoaderVersionSummary {
                    loader: loader.as_str().to_string(),
                    version: format!("recommended-{mc_version}"),
                    stable: true,
                }])
            }
        }
    }

    pub async fn install_vanilla_version(
        &self,
        app: Option<&AppHandle>,
        db: &Database,
        mc_version: &str,
    ) -> Result<(), String> {
        let versions = self.fetch_versions(db, true).await?;
        let summary = versions
            .into_iter()
            .find(|v| v.id == mc_version)
            .ok_or_else(|| format!("Minecraft version '{mc_version}' was not found in Mojang manifest."))?;

        let version_dir = db.versions_dir().join(mc_version);
        std::fs::create_dir_all(&version_dir).map_err(|e| e.to_string())?;

        let manifest_path = version_dir.join(format!("{mc_version}.json"));
        self.downloader
            .download_file(
                app,
                &format!("manifest-{mc_version}"),
                &format!("Minecraft {mc_version} metadata"),
                &summary.url,
                &manifest_path,
                None,
                None,
                3,
            )
            .await?;

        let manifest_text = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
        let manifest: Value =
            serde_json::from_str(&manifest_text).map_err(|e| e.to_string())?;

        // Download client JAR with SHA-1 verification
        let client_url = manifest["downloads"]["client"]["url"]
            .as_str()
            .ok_or_else(|| "Missing client download URL in Mojang manifest.".to_string())?;
        let client_sha1 = manifest["downloads"]["client"]["sha1"].as_str();
        let jar_path = version_dir.join(format!("{mc_version}.jar"));

        self.downloader
            .download_file(
                app,
                &format!("client-{mc_version}"),
                &format!("Minecraft {mc_version} client JAR"),
                client_url,
                &jar_path,
                client_sha1,
                None,
                3,
            )
            .await?;

        // Download required libraries applicable to current OS
        if let Some(libs) = manifest["libraries"].as_array() {
            for lib in libs {
                if !Self::library_applies(lib) {
                    continue;
                }
                if let Some(artifact) = lib["downloads"]["artifact"].as_object() {
                    if let (Some(path), Some(url)) = (
                        artifact.get("path").and_then(|v| v.as_str()),
                        artifact.get("url").and_then(|v| v.as_str()),
                    ) {
                        let dest = db.libraries_dir().join(path);
                        let sha1 = artifact.get("sha1").and_then(|v| v.as_str());
                        let _ = self
                            .downloader
                            .download_file(
                                app,
                                &format!("lib-{path}"),
                                &format!("Library {path}"),
                                url,
                                &dest,
                                sha1,
                                None,
                                2,
                            )
                            .await;
                    }
                }
            }
        }

        // Download asset index for offline launches
        if let Some(asset_url) = manifest["assetIndex"]["url"].as_str() {
            let asset_id = manifest["assetIndex"]["id"].as_str().unwrap_or("legacy");
            let index_path = db
                .assets_dir()
                .join("indexes")
                .join(format!("{asset_id}.json"));
            let _ = self
                .downloader
                .download_file(
                    app,
                    &format!("asset-index-{asset_id}"),
                    &format!("Asset index {asset_id}"),
                    asset_url,
                    &index_path,
                    manifest["assetIndex"]["sha1"].as_str(),
                    None,
                    3,
                )
                .await;
        }

        Ok(())
    }

    pub fn launch_profile(
        db: &Database,
        profile: &MinecraftProfile,
        account: &Account,
        mc_access_token: Option<&str>,
        offline_mode: bool,
        quick_connect_host: Option<&str>,
        quick_connect_port: Option<u16>,
    ) -> Result<Child, String> {
        if offline_mode {
            OfflineManager::can_launch_offline(db, profile)?;
        }

        let java_bin = profile
            .java_path
            .clone()
            .or_else(|| JavaManager::detect_installations().first().map(|j| j.path.clone()))
            .unwrap_or_else(|| if cfg!(windows) { "java.exe".into() } else { "java".into() });

        let version_dir = db.versions_dir().join(&profile.minecraft_version);
        let manifest_path = version_dir.join(format!("{}.json", profile.minecraft_version));
        let manifest_text = std::fs::read_to_string(&manifest_path).map_err(|e| {
            format!(
                "Version manifest missing for {}: {e}. Install this version first.",
                profile.minecraft_version
            )
        })?;
        let manifest: Value =
            serde_json::from_str(&manifest_text).map_err(|e| e.to_string())?;

        let main_class = manifest["mainClass"]
            .as_str()
            .unwrap_or("net.minecraft.client.main.Main");
        let asset_index = manifest["assetIndex"]["id"].as_str().unwrap_or("legacy");

        // Build classpath from installed libraries + client jar
        let sep = if cfg!(windows) { ";" } else { ":" };
        let mut cp_entries: Vec<String> = Vec::new();
        if let Some(libs) = manifest["libraries"].as_array() {
            for lib in libs {
                if !Self::library_applies(lib) {
                    continue;
                }
                if let Some(rel) = lib["downloads"]["artifact"]["path"].as_str() {
                    let p: PathBuf = db.libraries_dir().join(rel);
                    if p.exists() {
                        cp_entries.push(p.to_string_lossy().to_string());
                    }
                }
            }
        }
        cp_entries.push(
            version_dir
                .join(format!("{}.jar", profile.minecraft_version))
                .to_string_lossy()
                .to_string(),
        );

        let token = if offline_mode || matches!(account.account_type, AccountType::Offline) {
            "0"
        } else {
            mc_access_token.ok_or_else(|| {
                "Online launch requires a valid Microsoft session token. Sign in again on the Accounts page."
                    .to_string()
            })?
        };
        let user_type = if offline_mode || matches!(account.account_type, AccountType::Offline) {
            "legacy"
        } else {
            "msa"
        };

        let mut cmd = Command::new(&java_bin);
        cmd.current_dir(&profile.game_dir)
            .arg(format!("-Xmx{}M", profile.memory_mb))
            .arg(format!("-Xms{}M", (profile.memory_mb / 2).max(512)))
            .arg("-Dminecraft.launcher.brand=Eclipse Client")
            .arg("-Dminecraft.launcher.version=1.0.0");

        for extra in profile.jvm_args.split_whitespace() {
            cmd.arg(extra);
        }

        cmd.arg("-cp")
            .arg(cp_entries.join(sep))
            .arg(main_class)
            .arg("--username")
            .arg(&account.username)
            .arg("--version")
            .arg(&profile.minecraft_version)
            .arg("--gameDir")
            .arg(&profile.game_dir)
            .arg("--assetsDir")
            .arg(db.assets_dir())
            .arg("--assetIndex")
            .arg(asset_index)
            .arg("--uuid")
            .arg(&account.uuid)
            .arg("--accessToken")
            .arg(token)
            .arg("--userType")
            .arg(user_type)
            .arg("--versionType")
            .arg("Eclipse Client")
            .arg("--width")
            .arg(profile.width.to_string())
            .arg("--height")
            .arg(profile.height.to_string());

        if let Some(host) = quick_connect_host.filter(|s| !s.is_empty()) {
            let port = quick_connect_port.unwrap_or(25565);
            cmd.arg("--quickPlayMultiplayer")
                .arg(format!("{host}:{port}"));
        }

        cmd.stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to launch Minecraft using '{java_bin}': {e}"))
    }

    fn library_applies(lib: &Value) -> bool {
        let Some(rules) = lib["rules"].as_array() else {
            return true;
        };
        let os_name = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "osx"
        } else {
            "linux"
        };
        let mut allowed = false;
        for rule in rules {
            let action = rule["action"].as_str().unwrap_or("allow");
            let matches_os = rule["os"]["name"]
                .as_str()
                .map(|n| n == os_name)
                .unwrap_or(true);
            if matches_os {
                allowed = action == "allow";
            }
        }
        allowed
    }
}
