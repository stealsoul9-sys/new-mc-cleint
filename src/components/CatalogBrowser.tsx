import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, Download, ExternalLink, Search } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type {
  CatalogProject,
  MinecraftProfile,
  ProjectType,
} from "../services/types";

interface CatalogBrowserProps {
  projectType: ProjectType;
  activeProfile: MinecraftProfile | null;
  offline: boolean;
  onInstalled?: () => void;
}

export function CatalogBrowser({
  projectType,
  activeProfile,
  offline,
  onInstalled,
}: CatalogBrowserProps) {
  const [query, setQuery] = useState("");
  const [source, setSource] = useState<"all" | "modrinth" | "curseforge">("all");
  const [sort, setSort] = useState("downloads");
  const [items, setItems] = useState<CatalogProject[]>([]);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [cfConfigured, setCfConfigured] = useState(false);
  const [loading, setLoading] = useState(false);
  const [installingId, setInstallingId] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const runSearch = useCallback(async () => {
    if (offline) {
      setItems([]);
      setWarnings(["Catalog browsing requires Online Mode and an active internet connection."]);
      return;
    }
    setLoading(true);
    setStatusMsg(null);
    try {
      const resp = await EclipseAPI.searchCatalog({
        query,
        source,
        project_type: projectType,
        game_version: activeProfile?.minecraft_version,
        loader: projectType === "mod" ? activeProfile?.loader : undefined,
        sort,
        limit: 24,
      });
      setItems(resp.items);
      setWarnings(resp.warnings);
      setCfConfigured(resp.curseforge_configured);
    } catch (err) {
      setWarnings([String(err)]);
    } finally {
      setLoading(false);
    }
  }, [query, source, projectType, activeProfile?.minecraft_version, activeProfile?.loader, sort, offline]);

  useEffect(() => {
    void runSearch();
  }, [runSearch]);

  const handleInstall = async (project: CatalogProject) => {
    if (!activeProfile) {
      setStatusMsg("Create and select a Minecraft profile before installing.");
      return;
    }
    setInstallingId(project.id);
    setStatusMsg(null);
    try {
      const versions = await EclipseAPI.getProjectVersions(
        project.source,
        project.id,
        activeProfile.minecraft_version,
        projectType === "mod" ? activeProfile.loader : undefined
      );
      if (versions.length === 0) {
        setStatusMsg(
          `No compatible version of "${project.title}" found for Minecraft ${activeProfile.minecraft_version} (${activeProfile.loader}).`
        );
        return;
      }
      const [installed, report] = await EclipseAPI.installCatalogItem(
        activeProfile.id,
        project,
        versions[0]
      );
      const depNote =
        report.missing_dependencies.length > 0
          ? ` (${report.missing_dependencies.length} required dependency check(s) flagged)`
          : "";
      setStatusMsg(
        `Installed ${installed.title} into "${activeProfile.name}"${depNote}.`
      );
      onInstalled?.();
    } catch (err) {
      setStatusMsg(`Install failed: ${String(err)}`);
    } finally {
      setInstallingId(null);
    }
  };

  const formatDownloads = (n: number) =>
    n >= 1_000_000
      ? `${(n / 1_000_000).toFixed(1)}M`
      : n >= 1_000
      ? `${(n / 1_000).toFixed(1)}K`
      : String(n);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2.5">
        <div className="relative flex-1 min-w-[220px]">
          <Search
            size={15}
            className="absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400"
          />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && void runSearch()}
            placeholder="Search Modrinth & CurseForge..."
            className="w-full pl-10 pr-4 py-2 rounded-full bg-white/[0.04] border border-white/[0.1] text-sm text-white placeholder-slate-500 focus:outline-none focus:border-violet-400/60"
          />
        </div>

        <div className="inline-flex rounded-full bg-white/[0.04] border border-white/[0.1] p-0.5 text-xs">
          {(["all", "modrinth", "curseforge"] as const).map((s) => (
            <button
              key={s}
              type="button"
              onClick={() => setSource(s)}
              className={`px-3 py-1 rounded-full capitalize font-medium transition-colors ${
                source === s
                  ? "bg-white text-slate-950"
                  : "text-slate-400 hover:text-white"
              }`}
            >
              {s === "all" ? "All" : s}
            </button>
          ))}
        </div>

        <select
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          className="px-3 py-2 rounded-full bg-white/[0.04] border border-white/[0.1] text-xs text-slate-200 focus:outline-none"
        >
          <option value="downloads">Most downloaded</option>
          <option value="updated">Recently updated</option>
          <option value="newest">Newest</option>
        </select>
      </div>

      {!cfConfigured && source !== "modrinth" && !offline && (
        <div className="flex items-start gap-2.5 p-3 rounded-xl bg-violet-500/10 border border-violet-500/30 text-xs text-violet-200">
          <AlertTriangle size={15} className="shrink-0 mt-0.5 text-violet-300" />
          <span>
            CurseForge API key is not configured. Add{" "}
            <code className="px-1 py-0.5 rounded bg-slate-900 text-cyan-300">
              CURSEFORGE_API_KEY
            </code>{" "}
            in Settings → Integrations to enable CurseForge search alongside Modrinth.
          </span>
        </div>
      )}

      {warnings.map((w, i) => (
        <div
          key={i}
          className="p-3 rounded-xl bg-amber-500/10 border border-amber-500/30 text-xs text-amber-200"
        >
          {w}
        </div>
      ))}

      {statusMsg && (
        <div className="p-3 rounded-xl bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {statusMsg}
        </div>
      )}

      {loading ? (
        <div className="py-16 text-center text-sm text-slate-400">
          Loading catalog...
        </div>
      ) : items.length === 0 ? (
        <div className="py-16 text-center text-sm text-slate-500">
          No matching items found.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {items.map((item) => (
            <div
              key={`${item.source}-${item.id}`}
              className="eclipse-card rounded-2xl overflow-hidden flex flex-col justify-between"
            >
              <div className="p-4 space-y-3">
                <div className="flex items-start justify-between gap-3">
                  <div className="w-12 h-12 rounded-xl bg-white/[0.06] border border-white/[0.08] overflow-hidden shrink-0 flex items-center justify-center text-xs font-bold text-cyan-300">
                    {item.icon_url ? (
                      <img
                        src={item.icon_url}
                        alt={item.title}
                        className="w-full h-full object-cover"
                      />
                    ) : (
                      item.title.slice(0, 2).toUpperCase()
                    )}
                  </div>
                  <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-black/50 border border-white/[0.08] text-[10px] font-semibold text-slate-200">
                    <Download size={10} />
                    {formatDownloads(item.downloads)}
                  </span>
                </div>

                <div>
                  <h4 className="font-bold text-white text-sm truncate">
                    {item.title}
                  </h4>
                  <p className="text-xs text-slate-400 line-clamp-2 mt-1 leading-relaxed">
                    {item.description}
                  </p>
                </div>

                <div className="flex flex-wrap gap-1.5 text-[10px] text-slate-400">
                  <span className="px-2 py-0.5 rounded-full bg-white/[0.05] capitalize text-cyan-300">
                    {item.source}
                  </span>
                  {item.categories.slice(0, 2).map((c) => (
                    <span
                      key={c}
                      className="px-2 py-0.5 rounded-full bg-white/[0.05] capitalize"
                    >
                      {c}
                    </span>
                  ))}
                </div>
              </div>

              <div className="px-4 py-3 border-t border-white/[0.06] flex items-center justify-between gap-2">
                <button
                  type="button"
                  disabled={installingId === item.id || !activeProfile}
                  onClick={() => void handleInstall(item)}
                  className="px-4 py-1.5 rounded-full bg-white text-slate-950 hover:bg-slate-200 text-xs font-bold transition-colors disabled:opacity-40"
                >
                  {installingId === item.id ? "Installing..." : "Install"}
                </button>
                <a
                  href={item.project_url}
                  target="_blank"
                  rel="noreferrer"
                  className="p-1.5 rounded-full hover:bg-white/[0.08] text-slate-400 hover:text-white"
                  title="Open project page"
                >
                  <ExternalLink size={13} />
                </a>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
