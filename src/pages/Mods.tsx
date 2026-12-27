import { useCallback, useEffect, useState } from "react";
import { RefreshCw, Trash2 } from "lucide-react";
import { CatalogBrowser } from "../components/CatalogBrowser";
import { EclipseAPI } from "../services/tauri";
import type {
  InstalledItem,
  MinecraftProfile,
  UpdateCheckResult,
} from "../services/types";

type ModTab =
  | "discover"
  | "installed"
  | "resource_packs"
  | "shader_packs"
  | "modpacks"
  | "updates";

const TABS: { id: ModTab; label: string }[] = [
  { id: "discover", label: "Discover" },
  { id: "installed", label: "Installed Mods" },
  { id: "resource_packs", label: "Resource Packs" },
  { id: "shader_packs", label: "Shader Packs" },
  { id: "modpacks", label: "Modpacks" },
  { id: "updates", label: "Updates" },
];

export function ModsPage({
  activeProfile,
  offline,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
}) {
  const [tab, setTab] = useState<ModTab>("discover");
  const [installed, setInstalled] = useState<InstalledItem[]>([]);
  const [updates, setUpdates] = useState<UpdateCheckResult[]>([]);
  const [checking, setChecking] = useState(false);

  const loadInstalled = useCallback(async () => {
    if (!activeProfile) {
      setInstalled([]);
      return;
    }
    const list = await EclipseAPI.listInstalledItems(activeProfile.id, "mod");
    setInstalled(list);
  }, [activeProfile]);

  useEffect(() => {
    void loadInstalled();
  }, [loadInstalled]);

  const handleCheckUpdates = async () => {
    if (!activeProfile || offline) return;
    setChecking(true);
    try {
      const res = await EclipseAPI.checkUpdates(activeProfile.id);
      setUpdates(res);
    } finally {
      setChecking(false);
    }
  };

  return (
    <div className="space-y-5">
      <div>
        <h2 className="text-2xl font-bold text-white">
          Unified Mod & Resource Manager
        </h2>
        <p className="text-xs text-slate-400 mt-1">
          {activeProfile
            ? `Active profile: ${activeProfile.name} (${activeProfile.minecraft_version} — ${activeProfile.loader})`
            : "Select or create a profile to isolate mods, resource packs, and shaders."}
        </p>
      </div>

      <div className="flex flex-wrap gap-1.5 border-b border-slate-800 pb-2">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => setTab(t.id)}
            className={`px-3.5 py-1.5 rounded-lg text-xs font-semibold transition-colors ${
              tab === t.id
                ? "bg-violet-600/25 text-cyan-200 border border-violet-500/40"
                : "text-slate-400 hover:text-white hover:bg-slate-800/50 border border-transparent"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === "discover" && (
        <CatalogBrowser
          projectType="mod"
          activeProfile={activeProfile}
          offline={offline}
          onInstalled={() => void loadInstalled()}
        />
      )}

      {tab === "resource_packs" && (
        <CatalogBrowser
          projectType="resource_pack"
          activeProfile={activeProfile}
          offline={offline}
        />
      )}

      {tab === "shader_packs" && (
        <CatalogBrowser
          projectType="shader_pack"
          activeProfile={activeProfile}
          offline={offline}
        />
      )}

      {tab === "modpacks" && (
        <CatalogBrowser
          projectType="modpack"
          activeProfile={activeProfile}
          offline={offline}
        />
      )}

      {tab === "installed" && (
        <div className="space-y-2.5">
          {installed.map((item) => (
            <div
              key={item.id}
              className="eclipse-glass rounded-xl p-4 flex items-center justify-between gap-3"
            >
              <div className="min-w-0">
                <div className="font-semibold text-white text-sm truncate">
                  {item.title}
                </div>
                <div className="text-xs text-slate-400 truncate">
                  {item.version_number} • {item.source} • {item.filename}
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <button
                  type="button"
                  onClick={async () => {
                    await EclipseAPI.toggleInstalledItem(item.id, !item.enabled);
                    await loadInstalled();
                  }}
                  className={`px-3 py-1 rounded-md text-xs font-medium border ${
                    item.enabled
                      ? "bg-emerald-500/15 text-emerald-300 border-emerald-500/30"
                      : "bg-slate-800 text-slate-400 border-slate-700"
                  }`}
                >
                  {item.enabled ? "Enabled" : "Disabled"}
                </button>
                <button
                  type="button"
                  onClick={async () => {
                    await EclipseAPI.removeInstalledItem(item.id);
                    await loadInstalled();
                  }}
                  className="p-1.5 rounded-md text-slate-500 hover:text-rose-400 hover:bg-rose-500/10"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          ))}
          {installed.length === 0 && (
            <div className="py-12 text-center text-sm text-slate-500">
              No mods installed in this profile yet.
            </div>
          )}
        </div>
      )}

      {tab === "updates" && (
        <div className="space-y-4">
          <button
            type="button"
            disabled={offline || !activeProfile || checking}
            onClick={() => void handleCheckUpdates()}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-lg eclipse-btn-primary text-xs font-semibold disabled:opacity-50"
          >
            <RefreshCw size={14} className={checking ? "animate-spin" : ""} />
            <span>{checking ? "Checking..." : "Check for Updates"}</span>
          </button>
          {updates.map((u) => (
            <div
              key={u.item_id}
              className="eclipse-glass rounded-xl p-4 flex items-center justify-between"
            >
              <div>
                <div className="font-semibold text-white text-sm">{u.title}</div>
                <div className="text-xs text-slate-400">
                  {u.current_version} →{" "}
                  <span className="text-cyan-300">{u.latest_version_number}</span>
                </div>
              </div>
              <span className="text-[11px] uppercase px-2 py-0.5 rounded bg-slate-800 text-slate-300">
                {u.source}
              </span>
            </div>
          ))}
          {updates.length === 0 && !checking && (
            <div className="py-10 text-center text-sm text-slate-500">
              Run an update check to compare installed items against Modrinth &
              CurseForge.
            </div>
          )}
        </div>
      )}
    </div>
  );
}
