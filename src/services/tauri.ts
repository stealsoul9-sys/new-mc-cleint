import { invoke } from "@tauri-apps/api/core";
import type {
  Account,
  CatalogProject,
  CompatibilityReport,
  CreateProfileRequest,
  DeviceCodeSession,
  InstalledItem,
  JavaInstallation,
  LauncherSettings,
  LoaderVersionSummary,
  LocalWorld,
  MinecraftProfile,
  MinecraftVersionSummary,
  ModLoader,
  ProjectSource,
  ProjectType,
  ProjectVersion,
  RichPresenceState,
  SaveServerRequest,
  SearchQuery,
  SearchResponse,
  ServerEntry,
  ServerStatus,
  UpdateCheckResult,
} from "./types";

export const EclipseAPI = {
  // Accounts & Auth
  listAccounts: () => invoke<Account[]>("list_accounts"),
  addOfflineAccount: (username: string) =>
    invoke<Account>("add_offline_account", { username }),
  switchAccount: (accountId: string) =>
    invoke<void>("switch_account", { accountId }),
  removeAccount: (accountId: string) =>
    invoke<void>("remove_account", { accountId }),
  startMicrosoftLogin: () =>
    invoke<DeviceCodeSession>("start_microsoft_login"),
  completeMicrosoftLogin: (deviceCode: string) =>
    invoke<Account>("complete_microsoft_login", { deviceCode }),
  refreshMicrosoftAccount: (accountId: string) =>
    invoke<Account>("refresh_microsoft_account", { accountId }),

  // Profiles & Versions
  listProfiles: () => invoke<MinecraftProfile[]>("list_profiles"),
  createProfile: (req: CreateProfileRequest) =>
    invoke<MinecraftProfile>("create_profile", { req }),
  deleteProfile: (profileId: string) =>
    invoke<void>("delete_profile", { profileId }),
  getMinecraftVersions: (includeSnapshots: boolean, offlineOnly: boolean) =>
    invoke<MinecraftVersionSummary[]>("get_minecraft_versions", {
      includeSnapshots,
      offlineOnly,
    }),
  installMinecraftVersion: (version: string) =>
    invoke<void>("install_minecraft_version", { version }),
  getLoaderVersions: (loader: ModLoader, minecraftVersion: string) =>
    invoke<LoaderVersionSummary[]>("get_loader_versions", {
      loader,
      minecraftVersion,
    }),

  // Runtime, Performance & Launch
  detectJava: () => invoke<JavaInstallation[]>("detect_java"),
  detectHardware: () => invoke<Record<string, unknown>>("detect_hardware"),
  getOptimizationCatalog: () =>
    invoke<Array<Record<string, unknown>>>("get_optimization_catalog"),
  checkOnlineStatus: () => invoke<boolean>("check_online_status"),
  launchMinecraft: (
    profileId: string,
    offlineMode: boolean,
    serverHost?: string,
    serverPort?: number
  ) =>
    invoke<string>("launch_minecraft", {
      profileId,
      offlineMode,
      serverHost,
      serverPort,
    }),

  // Unified Modrinth + CurseForge Manager
  searchCatalog: (query: SearchQuery) =>
    invoke<SearchResponse>("search_catalog", { query }),
  getProjectVersions: (
    source: ProjectSource,
    projectId: string,
    gameVersion?: string,
    loader?: string
  ) =>
    invoke<ProjectVersion[]>("get_project_versions", {
      source,
      projectId,
      gameVersion,
      loader,
    }),
  listInstalledItems: (profileId: string, projectType?: ProjectType) =>
    invoke<InstalledItem[]>("list_installed_items", {
      profileId,
      projectType,
    }),
  installCatalogItem: (
    profileId: string,
    project: CatalogProject,
    version: ProjectVersion
  ) =>
    invoke<[InstalledItem, CompatibilityReport]>("install_catalog_item", {
      profileId,
      project,
      version,
    }),
  toggleInstalledItem: (itemId: string, enabled: boolean) =>
    invoke<void>("toggle_installed_item", { itemId, enabled }),
  removeInstalledItem: (itemId: string) =>
    invoke<void>("remove_installed_item", { itemId }),
  checkUpdates: (profileId: string) =>
    invoke<UpdateCheckResult[]>("check_updates", { profileId }),

  // Resource Packs, Shaders & Worlds
  importResourcePackZip: (profileId: string, sourcePath: string) =>
    invoke<string>("import_resource_pack_zip", { profileId, sourcePath }),
  importShaderZip: (profileId: string, sourcePath: string) =>
    invoke<string>("import_shader_zip", { profileId, sourcePath }),
  listLocalWorlds: (profileId: string) =>
    invoke<LocalWorld[]>("list_local_worlds", { profileId }),
  backupWorld: (worldPath: string) =>
    invoke<string>("backup_world", { worldPath }),

  // Cosmetics & Capes
  listCosmetics: () => invoke<Array<Record<string, unknown>>>("list_cosmetics"),
  importCapePng: (name: string, sourcePath: string, profileId?: string) =>
    invoke<Record<string, unknown>>("import_cape_png", {
      name,
      sourcePath,
      profileId,
    }),
  toggleCosmetic: (id: string, enabled: boolean) =>
    invoke<void>("toggle_cosmetic", { id, enabled }),
  removeCosmetic: (id: string) => invoke<void>("remove_cosmetic", { id }),

  // HUD Editor & Keybinds
  loadHudLayout: (profileId: string) =>
    invoke<Record<string, unknown> | null>("load_hud_layout", { profileId }),
  saveHudLayout: (
    profileId: string,
    presetName: string,
    layoutJson: string,
    crosshairJson: string,
    keybindsJson: string
  ) =>
    invoke<Record<string, unknown>>("save_hud_layout", {
      profileId,
      presetName,
      layoutJson,
      crosshairJson,
      keybindsJson,
    }),

  // Onboarding
  getOnboardingState: () =>
    invoke<{
      completed: boolean;
      current_step: number;
      language: string;
      display_name: string;
      performance_profile: string;
    }>("get_onboarding_state"),
  saveOnboardingState: (state: {
    completed: boolean;
    current_step: number;
    language: string;
    display_name: string;
    performance_profile: string;
  }) => invoke<void>("save_onboarding_state", { state }),

  // Multiplayer Servers
  listServers: () => invoke<ServerEntry[]>("list_servers"),
  saveServer: (req: SaveServerRequest) =>
    invoke<ServerEntry>("save_server", { req }),
  deleteServer: (serverId: string) =>
    invoke<void>("delete_server", { serverId }),
  pingServer: (host: string, port: number) =>
    invoke<ServerStatus>("ping_server", { host, port }),

  // Discord Rich Presence
  updateDiscordPresence: (presence: RichPresenceState) =>
    invoke<boolean>("update_discord_presence", { presence }),
  clearDiscordPresence: () => invoke<void>("clear_discord_presence"),

  // Settings & Secrets
  getSettings: () => invoke<LauncherSettings>("get_settings"),
  saveSettings: (settings: LauncherSettings) =>
    invoke<void>("save_settings", { settings }),
  setCurseForgeApiKey: (apiKey: string) =>
    invoke<boolean>("set_curseforge_api_key", { apiKey }),
};
