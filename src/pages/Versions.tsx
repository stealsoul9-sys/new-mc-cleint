import { useCallback, useEffect, useState } from "react";
import { CheckCircle2, Download } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type { MinecraftVersionSummary } from "../services/types";

export function VersionsPage({ offline }: { offline: boolean }) {
  const [versions, setVersions] = useState<MinecraftVersionSummary[]>([]);
  const [includeSnapshots, setIncludeSnapshots] = useState(false);
  const [loading, setLoading] = useState(false);
  const [installing, setInstalling] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const list = await EclipseAPI.getMinecraftVersions(
        includeSnapshots,
        offline
      );
      setVersions(list);
    } catch (err) {
      setMessage(String(err));
    } finally {
      setLoading(false);
    }
  }, [includeSnapshots, offline]);

  useEffect(() => {
    void load();
  }, [load]);

  const handleInstall = async (id: string) => {
    setInstalling(id);
    setMessage(null);
    try {
      await EclipseAPI.installMinecraftVersion(id);
      setMessage(`Minecraft ${id} installed and cached for offline launching.`);
      await load();
    } catch (err) {
      setMessage(`Install failed: ${String(err)}`);
    } finally {
      setInstalling(null);
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold text-white">Minecraft Versions</h2>
          <p className="text-xs text-slate-400 mt-1">
            Official Mojang version manifest with local caching for Offline Mode.
          </p>
        </div>
        <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
          <input
            type="checkbox"
            checked={includeSnapshots}
            onChange={(e) => setIncludeSnapshots(e.target.checked)}
            className="rounded border-slate-600 bg-slate-900"
          />
          <span>Show snapshots</span>
        </label>
      </div>

      {message && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {message}
        </div>
      )}

      {loading ? (
        <div className="py-12 text-center text-sm text-slate-400">
          Fetching Mojang version manifest...
        </div>
      ) : (
        <div className="eclipse-glass rounded-xl divide-y divide-slate-800/70 max-h-[540px] overflow-y-auto eclipse-scroll">
          {versions.slice(0, 80).map((v) => (
            <div
              key={v.id}
              className="px-4 py-3 flex items-center justify-between gap-3 hover:bg-slate-800/30"
            >
              <div>
                <div className="text-sm font-semibold text-white">{v.id}</div>
                <div className="text-[11px] text-slate-500 capitalize">
                  {v.version_type}{" "}
                  {v.release_time ? `• ${v.release_time.slice(0, 10)}` : ""}
                </div>
              </div>
              {v.installed ? (
                <span className="inline-flex items-center gap-1.5 text-xs text-emerald-300 font-medium">
                  <CheckCircle2 size={14} />
                  <span>Installed</span>
                </span>
              ) : (
                <button
                  type="button"
                  disabled={offline || installing === v.id}
                  onClick={() => void handleInstall(v.id)}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg eclipse-btn-primary text-xs font-semibold disabled:opacity-40"
                >
                  <Download size={13} />
                  <span>{installing === v.id ? "Downloading..." : "Install"}</span>
                </button>
              )}
            </div>
          ))}
          {versions.length === 0 && (
            <div className="p-8 text-center text-sm text-slate-500">
              No cached Minecraft versions found. Connect in Online Mode to download one.
            </div>
          )}
        </div>
      )}
    </div>
  );
}
