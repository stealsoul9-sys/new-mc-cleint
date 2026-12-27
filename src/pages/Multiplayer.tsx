import { useState, type ReactNode } from "react";
import { Globe, Play, RefreshCw, Search } from "lucide-react";
import type { MinecraftProfile, ServerEntry, ServerStatus } from "../services/types";

export function ServerDetailsPage({
  server,
  status,
  activeProfile,
  onBack,
  onPing,
  onJoin,
}: {
  server: ServerEntry;
  status?: ServerStatus;
  activeProfile: MinecraftProfile | null;
  onBack: () => void;
  onPing: () => void;
  onJoin: () => void;
}) {
  return (
    <div className="space-y-5">
      <button
        type="button"
        onClick={onBack}
        className="text-xs text-cyan-300 hover:underline"
      >
        ← Back to Multiplayer
      </button>

      <div className="eclipse-glass rounded-2xl p-6 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-4">
            <div className="w-16 h-16 rounded-xl bg-slate-800 border border-slate-700 overflow-hidden flex items-center justify-center text-lg font-bold text-cyan-300">
              {status?.favicon_base64 ? (
                <img src={status.favicon_base64} alt={server.name} className="w-full h-full object-cover" />
              ) : (
                server.name.slice(0, 2).toUpperCase()
              )}
            </div>
            <div>
              <h2 className="text-2xl font-bold text-white">{server.name}</h2>
              <div className="text-xs text-slate-400">
                {server.host}:{server.port}
                {status?.version_name ? ` • ${status.version_name}` : ""}
              </div>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onPing}
              className="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-xs text-slate-200"
            >
              <RefreshCw size={13} /> Ping Status
            </button>
            <button
              type="button"
              disabled={!activeProfile}
              onClick={onJoin}
              className="inline-flex items-center gap-1.5 px-5 py-2 rounded-lg eclipse-btn-primary text-xs font-semibold disabled:opacity-40"
            >
              <Play size={13} fill="currentColor" /> Join Server
            </button>
          </div>
        </div>

        <p className="text-sm text-slate-300">
          {status?.motd || server.description || "No server description provided."}
        </p>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
          <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
            <div className="text-slate-500">Live Status</div>
            <div className="font-semibold text-white mt-0.5">
              {status ? (status.online ? "Online" : "Unreachable") : "Not Checked"}
            </div>
          </div>
          <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
            <div className="text-slate-500">Players</div>
            <div className="font-semibold text-white mt-0.5">
              {status?.online ? `${status.players_online ?? 0} / ${status.players_max ?? 0}` : "—"}
            </div>
          </div>
          <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
            <div className="text-slate-500">Latency</div>
            <div className="font-semibold text-white mt-0.5">
              {status?.latency_ms != null ? `${status.latency_ms} ms` : "—"}
            </div>
          </div>
          <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
            <div className="text-slate-500">Address</div>
            <div className="font-semibold text-cyan-300 mt-0.5 truncate">{server.host}</div>
          </div>
        </div>
      </div>
    </div>
  );
}

export function MultiplayerPage({
  activeProfile,
  offline,
  inner,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
  onLaunchServer?: (host: string, port: number) => Promise<void>;
  inner: ReactNode;
}) {
  const [category, setCategory] = useState("All");
  const [search, setSearch] = useState("");
  const categories = [
    "All",
    "Survival",
    "SMP",
    "Creative",
    "Minigames",
    "BedWars",
    "SkyWars",
    "PvP",
    "Parkour",
    "Modded",
  ];
  return (
    <div className="space-y-5">
      <div className="eclipse-glass rounded-xl p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <Globe size={16} className="text-cyan-400" />
            <span>Server Discovery</span>
          </div>
          <div className="relative w-64">
            <Search size={13} className="absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-400" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Filter saved & submitted servers..."
              className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-slate-900 border border-slate-700 text-xs text-white"
            />
          </div>
        </div>
        <div className="flex flex-wrap gap-1.5">
          {categories.map((cat) => (
            <button
              key={cat}
              type="button"
              onClick={() => setCategory(cat)}
              className={`px-2.5 py-1 rounded-md text-[11px] font-medium border ${
                category === cat
                  ? "bg-violet-600/25 border-cyan-400/50 text-white"
                  : "bg-slate-900/70 border-slate-700 text-slate-400 hover:text-white"
              }`}
            >
              {cat}
            </button>
          ))}
        </div>
        <p className="text-[11px] text-slate-500">
          {activeProfile
            ? `Ready to join with ${activeProfile.name}.`
            : "Select a profile to join servers."}{" "}
          {offline
            ? "Offline Mode: live pings disabled, saved servers stay accessible."
            : "Popularity rankings and player counts are never fabricated — ping any server directly for verified live data."}
        </p>
      </div>
      <div data-filter-category={category} data-filter-search={search}>
        {inner}
      </div>
    </div>
  );
}
