use directories::ProjectDirs;
use rusqlite::{params, Connection, Result as SqlResult};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
    pub base_dir: PathBuf,
}

impl Database {
    pub fn initialize() -> Result<Self, String> {
        let proj = ProjectDirs::from("com", "EclipseClient", "Eclipse Client")
            .ok_or_else(|| "Unable to resolve application data directory".to_string())?;
        let base_dir = proj.data_dir().to_path_buf();
        std::fs::create_dir_all(&base_dir)
            .map_err(|e| format!("Failed to create Eclipse Client data directory: {e}"))?;

        for sub in ["profiles", "versions", "libraries", "assets", "cache", "backups", "capes", "wallpapers"] {
            std::fs::create_dir_all(base_dir.join(sub))
                .map_err(|e| format!("Failed to create directory '{sub}': {e}"))?;
        }

        let db_path = base_dir.join("eclipse_client.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open Eclipse Client SQLite database: {e}"))?;

        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .map_err(|e| format!("Failed to configure SQLite pragmas: {e}"))?;

        let db = Self {
            conn: Mutex::new(conn),
            base_dir,
        };
        db.run_migrations()?;
        Ok(db)
    }

    pub fn profiles_dir(&self) -> PathBuf { self.base_dir.join("profiles") }
    pub fn versions_dir(&self) -> PathBuf { self.base_dir.join("versions") }
    pub fn libraries_dir(&self) -> PathBuf { self.base_dir.join("libraries") }
    pub fn assets_dir(&self) -> PathBuf { self.base_dir.join("assets") }
    pub fn cache_dir(&self) -> PathBuf { self.base_dir.join("cache") }
    pub fn backups_dir(&self) -> PathBuf { self.base_dir.join("backups") }
    pub fn capes_dir(&self) -> PathBuf { self.base_dir.join("capes") }

    fn run_migrations(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                account_type TEXT NOT NULL,
                username TEXT NOT NULL,
                uuid TEXT NOT NULL,
                avatar_url TEXT,
                active INTEGER NOT NULL DEFAULT 0,
                expires_at TEXT,
                status TEXT NOT NULL DEFAULT 'ready'
            );

            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                minecraft_version TEXT NOT NULL,
                loader TEXT NOT NULL,
                loader_version TEXT,
                game_dir TEXT NOT NULL,
                java_path TEXT,
                memory_mb INTEGER NOT NULL DEFAULT 4096,
                jvm_args TEXT NOT NULL DEFAULT '',
                width INTEGER NOT NULL DEFAULT 1280,
                height INTEGER NOT NULL DEFAULT 720,
                installed INTEGER NOT NULL DEFAULT 0,
                last_played TEXT,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS installed_items (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL,
                source TEXT NOT NULL,
                project_id TEXT NOT NULL,
                version_id TEXT NOT NULL,
                version_number TEXT NOT NULL,
                project_type TEXT NOT NULL,
                title TEXT NOT NULL,
                author TEXT NOT NULL,
                filename TEXT NOT NULL,
                icon_url TEXT,
                enabled INTEGER NOT NULL DEFAULT 1,
                sha1 TEXT,
                installed_at TEXT NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS servers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL DEFAULT 25565,
                description TEXT NOT NULL DEFAULT '',
                icon_base64 TEXT,
                favorite INTEGER NOT NULL DEFAULT 0,
                category TEXT NOT NULL DEFAULT 'other',
                region TEXT NOT NULL DEFAULT 'global',
                supported_versions TEXT NOT NULL DEFAULT '',
                last_joined TEXT,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS server_submissions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL DEFAULT 25565,
                description TEXT NOT NULL,
                category TEXT NOT NULL,
                region TEXT NOT NULL,
                supported_versions TEXT NOT NULL,
                community_url TEXT,
                status TEXT NOT NULL DEFAULT 'pending_review',
                submitted_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS hud_layouts (
                profile_id TEXT PRIMARY KEY,
                preset_name TEXT NOT NULL DEFAULT 'Default',
                layout_json TEXT NOT NULL,
                crosshair_json TEXT NOT NULL,
                keybinds_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS cosmetics (
                id TEXT PRIMARY KEY,
                profile_id TEXT,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                asset_path TEXT NOT NULL,
                visibility_scope TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS onboarding_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                completed INTEGER NOT NULL DEFAULT 0,
                current_step INTEGER NOT NULL DEFAULT 0,
                language TEXT NOT NULL DEFAULT 'en',
                display_name TEXT NOT NULL DEFAULT '',
                performance_profile TEXT NOT NULL DEFAULT 'balanced',
                updated_at TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| format!("Failed to run database migrations: {e}"))?;
        Ok(())
    }

    pub fn with_conn<T, F>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce(&Connection) -> SqlResult<T>,
    {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        f(&conn).map_err(|e| e.to_string())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
            let mut rows = stmt.query(params![key])?;
            if let Some(row) = rows.next()? {
                Ok(Some(row.get(0)?))
            } else {
                Ok(None)
            }
        })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
            Ok(())
        })
    }
}
