import { useCallback, useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Archive, FolderPlus, Trash2 } from "lucide-react";
import { CatalogBrowser } from "../components/CatalogBrowser";
import { EclipseAPI } from "../services/tauri";
import type {
  InstalledItem,
  LocalWorld,
  MinecraftProfile,
} from "../services/types";

export function ResourcePacksPage({
  activeProfile,
  offline,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
}) {
  const [installed, setInstalled] = useState<InstalledItem[]>([]);
  const [worlds, setWorlds] = useState<LocalWorld[]>([]);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    if (!activeProfile) return;
    const [packs, w] = await Promise.all([
      EclipseAPI.listInstalledItems(activeProfile.id, "resource_pack"),
      EclipseAPI.listLocalWorlds(activeProfile.id),
    ]);
    setInstalled(packs);
    setWorlds(w);
  }, [activeProfile]);

  useEffect(() => {
    void load();
  }, [load]);

  const handleImportZip = async () => {
    if (!activeProfile) return;
    const file = await open({
      multiple: false,
      filters: [{ name: "Resource Pack ZIP", extensions: ["zip"] }],
    });
    if (typeof file === "string") {
      await EclipseAPI.importResourcePackZip(activeProfile.id, file);
      setNotice("Imported resource pack ZIP into active profile.");
      await load();
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold text-white">
            Resource Packs & Local Worlds
          </h2>
          <p className="text-xs text-slate-400 mt-1">
            Import ZIP packs, browse Modrinth/CurseForge, and back up local worlds.
          </p>
        </div>
        <button
          type="button"
          disabled={!activeProfile}
          onClick={() => void handleImportZip()}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-700 text-xs font-semibold text-white"
        >
          <FolderPlus size={14} />
          <span>Import Pack ZIP</span>
        </button>
      </div>

      {notice && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {notice}
        </div>
      )}

      <CatalogBrowser
        projectType="resource_pack"
        activeProfile={activeProfile}
        offline={offline}
        onInstalled={() => void load()}
      />

      {installed.length > 0 && (
        <div className="space-y-2">
          <h3 className="text-sm font-semibold text-white">
            Installed in {activeProfile?.name}
          </h3>
          {installed.map((item) => (
            <div
              key={item.id}
              className="eclipse-glass rounded-xl p-3 flex items-center justify-between"
            >
              <span className="text-sm text-slate-200">{item.title}</span>
              <button
                type="button"
                onClick={async () => {
                  await EclipseAPI.removeInstalledItem(item.id);
                  await load();
                }}
                className="p-1.5 rounded text-slate-500 hover:text-rose-400"
              >
                <Trash2 size={14} />
              </button>
            </div>
          ))}
        </div>
      )}

      <div className="space-y-2.5">
        <h3 className="text-sm font-semibold text-white">Local Worlds</h3>
        {worlds.map((w) => (
          <div
            key={w.path}
            className="eclipse-glass rounded-xl p-4 flex items-center justify-between gap-3"
          >
            <div className="flex items-center gap-3 min-w-0">
              <div className="w-10 h-10 rounded-lg bg-slate-800 overflow-hidden shrink-0">
                {w.icon_base64 && (
                  <img
                    src={w.icon_base64}
                    alt={w.display_name}
                    className="w-full h-full object-cover"
                  />
                )}
              </div>
              <div className="min-w-0">
                <div className="text-sm font-semibold text-white truncate">
                  {w.display_name}
                </div>
                <div className="text-[11px] text-slate-400">
                  {(w.size_bytes / (1024 * 1024)).toFixed(1)} MB
                  {w.last_played ? ` • Played ${w.last_played.slice(0, 10)}` : ""}
                </div>
              </div>
            </div>
            <button
              type="button"
              onClick={async () => {
                const out = await EclipseAPI.backupWorld(w.path);
                setNotice(`World backup created: ${out}`);
              }}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-700 text-xs text-cyan-300"
            >
              <Archive size={13} />
              <span>Backup ZIP</span>
            </button>
          </div>
        ))}
        {worlds.length === 0 && (
          <div className="text-xs text-slate-500 py-4">
            No local worlds found in the selected profile.
          </div>
        )}
      </div>
    </div>
  );
}
