import { useEffect, useState } from "react";
import { Sidebar, type PageId } from "./components/Sidebar";
import { TopBar } from "./components/TopBar";
import { LaunchDock } from "./components/LaunchDock";
import { useEclipseState } from "./hooks/useEclipseState";
import { EclipseAPI } from "./services/tauri";
import type { LangCode } from "./i18n/translations";
import { WelcomePage } from "./pages/Welcome";
import { OnboardingPage } from "./pages/Onboarding";
import { Home } from "./pages/Home";
import { PlayPage } from "./pages/Play";
import { VersionsPage } from "./pages/Versions";
import { ModsPage } from "./pages/Mods";
import { ResourcePacksPage } from "./pages/ResourcePacks";
import { ShadersPage } from "./pages/Shaders";
import { ModpacksPage } from "./pages/Modpacks";
import { ServersPage } from "./pages/Servers";
import { MultiplayerPage } from "./pages/Multiplayer";
import { CosmeticsPage } from "./pages/Cosmetics";
import { HudEditorPage } from "./pages/HudEditor";
import { AccountsPage } from "./pages/Accounts";
import { SettingsPage } from "./pages/Settings";

export function App() {
  const [phase, setPhase] = useState<"welcome" | "onboarding" | "app">("app");
  const [lang, setLang] = useState<LangCode>("en");
  const [page, setPage] = useState<PageId>("home");
  const state = useEclipseState();

  useEffect(() => {
    void EclipseAPI.getOnboardingState()
      .then((ob) => {
        if (ob.language) setLang(ob.language as LangCode);
        if (!ob.completed) setPhase("welcome");
      })
      .catch(() => {
        // Leave in main app if running outside Tauri during dev checks
      });
  }, []);

  useEffect(() => {
    if (phase !== "app" || !state.settings?.discord_enabled) return;
    const labels: Record<PageId, string> = {
      home: "In Eclipse Client Launcher",
      play: "Selecting a Minecraft profile",
      versions: "Selecting a Minecraft version",
      mods: "Managing Mods in Eclipse Client",
      "resource-packs": "Browsing Resource Packs",
      shaders: "Configuring Shader Packs",
      modpacks: "Exploring Modpacks",
      servers: "Browsing Multiplayer Servers",
      cosmetics: "Customizing Capes in Eclipse",
      hud: "Editing HUD & Crosshair",
      accounts: "Managing Accounts",
      settings: "Adjusting Eclipse Settings",
    };
    void EclipseAPI.updateDiscordPresence({
      details: state.settings.discord_show_activity
        ? labels[page]
        : "Using Eclipse Client",
      state:
        state.settings.discord_show_version && state.activeProfile
          ? `Minecraft ${state.activeProfile.minecraft_version} (${state.activeProfile.loader})`
          : "Eclipse Client",
      minecraft_version: state.activeProfile?.minecraft_version ?? null,
      loader: state.activeProfile?.loader ?? null,
      show_elapsed: state.settings.discord_show_elapsed,
    });
  }, [phase, page, state.activeProfile, state.settings]);

  const handleLaunch = async (
    profileId: string,
    serverHost?: string,
    serverPort?: number
  ) => {
    try {
      const msg = await EclipseAPI.launchMinecraft(
        profileId,
        state.effectiveOffline,
        serverHost,
        serverPort
      );
      state.setNotice(msg);
    } catch (err) {
      state.setNotice(`Launch failed: ${String(err)}`);
    }
  };

  if (phase === "welcome") {
    return (
      <WelcomePage
        lang={lang}
        onStart={() => setPhase("onboarding")}
        onSignIn={() => {
          setPhase("app");
          setPage("accounts");
        }}
      />
    );
  }

  if (phase === "onboarding") {
    return (
      <OnboardingPage
        initialStep={0}
        lang={lang}
        onLangChange={setLang}
        onSkip={() => {
          void EclipseAPI.saveOnboardingState({
            completed: true,
            current_step: 6,
            language: lang,
            display_name: "",
            performance_profile: "balanced",
          });
          setPhase("app");
        }}
        onComplete={async (cfg) => {
          await EclipseAPI.saveOnboardingState({
            completed: true,
            current_step: 6,
            language: lang,
            display_name: cfg.displayName,
            performance_profile: cfg.performanceProfile,
          });
          if (state.profiles.length === 0) {
            await EclipseAPI.createProfile({
              name: `${cfg.mcVersion} ${cfg.loader}`,
              minecraft_version: cfg.mcVersion,
              loader: cfg.loader,
              memory_mb: cfg.performanceProfile === "ultra_performance" ? 2560 : 4096,
            });
            await state.refresh();
          }
          setPhase("app");
        }}
      />
    );
  }

  return (
    <div className="flex h-screen w-screen overflow-hidden text-slate-100">
      <Sidebar activePage={page} onSelect={setPage} />

      <div className="flex-1 flex flex-col min-w-0 h-screen">
        <TopBar
          activePage={page}
          offline={state.effectiveOffline}
          account={state.activeAccount}
          onOpenAccounts={() => setPage("accounts")}
          onQuickSearch={() => setPage("mods")}
        />

        <main className="flex-1 overflow-y-auto eclipse-scroll px-7 py-6">
          <div className="max-w-6xl mx-auto space-y-5">
            {state.notice && (
              <div className="flex items-center justify-between gap-3 px-4 py-2.5 rounded-xl bg-white/[0.05] border border-cyan-500/40 text-xs text-cyan-200">
                <span>{state.notice}</span>
                <button
                  type="button"
                  onClick={() => state.setNotice(null)}
                  className="text-slate-400 hover:text-white"
                >
                  Dismiss
                </button>
              </div>
            )}

            {page === "home" && (
              <Home
                activeProfile={state.activeProfile}
                account={state.activeAccount}
                offline={state.effectiveOffline}
                profilesCount={state.profiles.length}
                onNavigate={setPage}
                onLaunch={() =>
                  state.activeProfile
                    ? void handleLaunch(state.activeProfile.id)
                    : setPage("play")
                }
              />
            )}

            {page === "play" && (
              <PlayPage
                profiles={state.profiles}
                activeProfileId={state.activeProfileId}
                onSelectProfile={state.setActiveProfileId}
                offline={state.effectiveOffline}
                onRefresh={state.refresh}
                onLaunch={(id) => handleLaunch(id)}
              />
            )}

            {page === "versions" && <VersionsPage offline={state.effectiveOffline} />}

            {page === "mods" && (
              <ModsPage
                activeProfile={state.activeProfile}
                offline={state.effectiveOffline}
              />
            )}

            {page === "resource-packs" && (
              <ResourcePacksPage
                activeProfile={state.activeProfile}
                offline={state.effectiveOffline}
              />
            )}

            {page === "shaders" && (
              <ShadersPage
                activeProfile={state.activeProfile}
                offline={state.effectiveOffline}
              />
            )}

            {page === "modpacks" && (
              <ModpacksPage
                activeProfile={state.activeProfile}
                offline={state.effectiveOffline}
              />
            )}

            {page === "servers" && (
              <MultiplayerPage
                activeProfile={state.activeProfile}
                offline={state.effectiveOffline}
                inner={
                  <ServersPage
                    activeProfile={state.activeProfile}
                    offline={state.effectiveOffline}
                    onLaunchServer={(host, port) =>
                      state.activeProfile
                        ? handleLaunch(state.activeProfile.id, host, port)
                        : Promise.resolve()
                    }
                  />
                }
              />
            )}

            {page === "cosmetics" && <CosmeticsPage />}

            {page === "hud" && <HudEditorPage activeProfile={state.activeProfile} />}

            {page === "accounts" && (
              <AccountsPage accounts={state.accounts} onRefresh={state.refresh} />
            )}

            {page === "settings" && (
              <SettingsPage settings={state.settings} onRefresh={state.refresh} />
            )}
          </div>
        </main>

        <LaunchDock
          activeProfile={state.activeProfile}
          onLaunch={() =>
            state.activeProfile
              ? void handleLaunch(state.activeProfile.id)
              : setPage("play")
          }
          onManageProfiles={() => setPage("play")}
        />
      </div>
    </div>
  );
}

export default App;
