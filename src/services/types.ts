export type ModLoader = "vanilla" | "fabric" | "forge" | "neoforge" | "quilt";
export type ProjectSource = "modrinth" | "curseforge" | "local";
export type ProjectType = "mod" | "resource_pack" | "shader_pack" | "modpack";
export type AccountType = "microsoft" | "offline";

export interface Account {
  id: string;
  account_type: AccountType;
  username: string;
  uuid: string;
  avatar_url: string | null;
  active: boolean;
  expires_at: string | null;
  status: string;
}

export interface DeviceCodeSession {
  device_code: string;
  user_code: string;
  verification_uri: string;
  expires_in: number;
  interval: number;
  message: string;
}

export interface MinecraftProfile {
  id: string;
  name: string;
  minecraft_version: string;
  loader: ModLoader;
  loader_version: string | null;
  game_dir: string;
  java_path: string | null;
  memory_mb: number;
  jvm_args: string;
  width: number;
  height: number;
  installed: boolean;
  last_played: string | null;
  created_at: string;
}

export interface CreateProfileRequest {
  name: string;
  minecraft_version: string;
  loader: ModLoader;
  loader_version?: string | null;
  memory_mb?: number;
  java_path?: string | null;
}

export interface MinecraftVersionSummary {
  id: string;
  version_type: string;
  url: string;
  release_time: string;
  installed: boolean;
}

export interface LoaderVersionSummary {
  loader: string;
  version: string;
  stable: boolean;
}

export interface CatalogProject {
  id: string;
  source: ProjectSource;
  project_type: ProjectType;
  slug: string;
  title: string;
  description: string;
  body: string | null;
  author: string;
  icon_url: string | null;
  screenshots: string[];
  categories: string[];
  game_versions: string[];
  loaders: string[];
  downloads: number;
  updated_at: string | null;
  client_side: string | null;
  server_side: string | null;
  project_url: string;
}

export interface ProjectDependency {
  project_id: string | null;
  version_id: string | null;
  file_name: string | null;
  dependency_type: string;
}

export interface ProjectFile {
  filename: string;
  url: string;
  size: number;
  sha1: string | null;
  sha512: string | null;
  primary: boolean;
}

export interface ProjectVersion {
  id: string;
  project_id: string;
  source: ProjectSource;
  name: string;
  version_number: string;
  game_versions: string[];
  loaders: string[];
  dependencies: ProjectDependency[];
  files: ProjectFile[];
  date_published: string | null;
}

export interface InstalledItem {
  id: string;
  profile_id: string;
  source: ProjectSource;
  project_id: string;
  version_id: string;
  version_number: string;
  project_type: ProjectType;
  title: string;
  author: string;
  filename: string;
  icon_url: string | null;
  enabled: boolean;
  sha1: string | null;
  installed_at: string;
}

export interface UpdateCheckResult {
  item_id: string;
  title: string;
  source: ProjectSource;
  current_version: string;
  latest_version_id: string;
  latest_version_number: string;
  project_type: ProjectType;
}

export interface SearchQuery {
  query: string;
  source?: string;
  project_type: ProjectType;
  game_version?: string;
  loader?: string;
  category?: string;
  sort?: string;
  offset?: number;
  limit?: number;
}

export interface SearchResponse {
  items: CatalogProject[];
  total_hits: number;
  curseforge_configured: boolean;
  warnings: string[];
}

export interface CompatibilityReport {
  compatible: boolean;
  warnings: string[];
  missing_dependencies: ProjectDependency[];
}

export interface ServerEntry {
  id: string;
  name: string;
  host: string;
  port: number;
  description: string;
  icon_base64: string | null;
  favorite: boolean;
  last_joined: string | null;
  created_at: string;
}

export interface ServerStatus {
  online: boolean;
  version_name: string | null;
  protocol: number | null;
  players_online: number | null;
  players_max: number | null;
  motd: string | null;
  latency_ms: number | null;
  favicon_base64: string | null;
  error: string | null;
}

export interface SaveServerRequest {
  id?: string | null;
  name: string;
  host: string;
  port: number;
  description?: string;
  favorite?: boolean;
}

export interface LocalWorld {
  folder_name: string;
  display_name: string;
  path: string;
  last_played: string | null;
  size_bytes: number;
  icon_base64: string | null;
}

export interface DownloadProgressEvent {
  task_id: string;
  label: string;
  bytes_downloaded: number;
  total_bytes: number | null;
  percent: number;
  status: string;
}

export interface LauncherSettings {
  offline_mode: boolean;
  default_memory_mb: number;
  default_java_path: string | null;
  close_on_launch: boolean;
  discord_enabled: boolean;
  discord_show_activity: boolean;
  discord_show_version: boolean;
  discord_show_server: boolean;
  discord_show_elapsed: boolean;
  curseforge_api_key_configured: boolean;
  data_directory: string;
}

export interface JavaInstallation {
  path: string;
  version: string;
  major: number;
}

export interface RichPresenceState {
  details: string;
  state: string;
  server_name?: string | null;
  minecraft_version?: string | null;
  loader?: string | null;
  show_elapsed: boolean;
}
