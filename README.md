# Eclipse Client

**Eclipse Client** is a Minecraft desktop client and launcher built with **Rust + Tauri v2 + React + TypeScript**.

## Included Features
- **Custom Eclipse Branding**: Dark purple/blue/cyan UI theme, custom SVG logo, PNG/ICO bundle icons, and consistent `Eclipse Client` metadata everywhere.
- **Modrinth v2 API Integration**: Live search, popular/updated sorting, version/loader filtering, installation, enable/disable toggling, removal, and update checking.
- **CurseForge v1 API Integration**: Secure backend-only API key via OS keyring (`Settings → Integrations`) or `CURSEFORGE_API_KEY` env var. Clear configuration message when unset.
- **Unified Mod & Resource Manager**: `Discover`, `Installed Mods`, `Resource Packs`, `Shader Packs`, `Modpacks`, and `Updates` tabs with strict per-profile directory isolation.
- **Online & Offline Modes**: Official Microsoft OAuth Device Code → Xbox Live → XSTS → Minecraft Services flow (tokens saved solely in OS keyring), plus cached offline launches with local player profiles.
- **Multiplayer Server Manager**: Persistent SQLite server list, real TCP Minecraft Server List Ping (SLP) status checks, favorites, icons, MOTD, latency, and quick-connect launch.
- **Custom Discord Rich Presence**: Local Discord IPC socket / Windows named-pipe integration with privacy toggles and graceful fallback when Discord is closed.
- **Resource Packs, Shaders & Local Worlds**: ZIP imports per profile and local world listing with ZIP backups.

## Backend Environment Variables
Copy `.env.example` to `.env` or set these in your OS environment before running:
- `CURSEFORGE_API_KEY`: Official CurseForge API key (optional; can also be entered in **Settings → Integrations** and saved to OS keyring).
- `ECLIPSE_MS_CLIENT_ID`: Microsoft Entra ID (Azure AD) public client ID with public client flows enabled for Device Code OAuth.
- `ECLIPSE_DISCORD_CLIENT_ID`: Discord Developer Portal application ID named **Eclipse Client** (upload asset key `eclipse_logo`).

## Build Windows Installer (`.exe`)
### Option A — Local Windows Machine
1. Install Node.js 20+, Rust stable (`rustup`), and Visual Studio C++ Build Tools.
2. Run:
   ```powershell
   npm install
   npm run tauri build -- --bundles nsis
   ```
3. The installer will be generated at:
   `src-tauri/target/release/bundle/nsis/Eclipse Client_1.0.0_x64-setup.exe`

### Option B — GitHub Actions
Push this repository to GitHub with repository secrets (`CURSEFORGE_API_KEY`, `ECLIPSE_MS_CLIENT_ID`, `ECLIPSE_DISCORD_CLIENT_ID`) and trigger the included `.github/workflows/build-windows.yml` workflow to download the compiled `.exe` installer artifact.
