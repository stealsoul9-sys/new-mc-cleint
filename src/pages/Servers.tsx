import { useCallback, useEffect, useState } from "react";
import { Play, Plus, RefreshCw, Star, Trash2 } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type {
  MinecraftProfile,
  ServerEntry,
  ServerStatus,
} from "../services/types";

export function ServersPage({
  activeProfile,
  offline,
  onLaunchServer,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
  onLaunchServer: (host: string, port: number) => Promise<void>;
}) {
  const [servers, setServers] = useState<ServerEntry[]>([]);
  const [statuses, setStatuses] = useState<Record<string, ServerStatus>>({});
  const [name, setName] = useState("");
  const [host, setHost] = useState("");
  const [port, setPort] = useState(25565);
  const [description, setDescription] = useState("");

  const load = useCallback(async () => {
    const list = await EclipseAPI.listServers();
    setServers(list);
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const pingOne = async (s: ServerEntry) => {
    const st = await EclipseAPI.pingServer(s.host, s.port);
    setStatuses((prev) => ({ ...prev, [s.id]: st }));
  };

  const handleSave = async () => {
    if (!name.trim() || !host.trim()) return;
    await EclipseAPI.saveServer({
      name: name.trim(),
      host: host.trim(),
      port: Number(port) || 25565,
      description: description.trim(),
    });
    setName("");
    setHost("");
    setPort(25565);
    setDescription("");
    await load();
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white">Multiplayer Servers</h2>
        <p className="text-xs text-slate-400 mt-1">
          Saved servers stay accessible offline. Live status pings use the
          Minecraft Server List Ping protocol and never assume a server is
          online if unreachable.
        </p>
      </div>

      <div className="eclipse-glass rounded-xl p-5 space-y-3">
        <div className="text-sm font-semibold text-white">Add Server</div>
        <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
          <input
            type="text"
            placeholder="Server Name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <input
            type="text"
            placeholder="IP or Domain"
            value={host}
            onChange={(e) => setHost(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <input
            type="number"
            placeholder="Port"
            value={port}
            onChange={(e) => setPort(Number(e.target.value))}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <input
            type="text"
            placeholder="Description (optional)"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
        </div>
        <button
          type="button"
          onClick={() => void handleSave()}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-lg eclipse-btn-primary text-xs font-semibold"
        >
          <Plus size={14} />
          <span>Save Server</span>
        </button>
      </div>

      <div className="space-y-3">
        {servers.map((s) => {
          const st = statuses[s.id];
          return (
            <div
              key={s.id}
              className="eclipse-glass rounded-xl p-4 flex flex-wrap items-center justify-between gap-4"
            >
              <div className="flex items-center gap-3 min-w-0">
                <div className="w-12 h-12 rounded-lg bg-slate-800 border border-slate-700 overflow-hidden shrink-0 flex items-center justify-center text-xs font-bold text-cyan-300">
                  {st?.favicon_base64 ? (
                    <img
                      src={st.favicon_base64}
                      alt={s.name}
                      className="w-full h-full object-cover"
                    />
                  ) : (
                    s.name.slice(0, 2).toUpperCase()
                  )}
                </div>
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="font-semibold text-white text-sm">
                      {s.name}
                    </span>
                    {s.favorite && (
                      <Star
                        size={13}
                        className="text-amber-400"
                        fill="currentColor"
                      />
                    )}
                    {st && (
                      <span
                        className={`text-[10px] px-2 py-0.5 rounded-full border ${
                          st.online
                            ? "bg-emerald-500/10 text-emerald-300 border-emerald-500/30"
                            : "bg-slate-800 text-slate-400 border-slate-700"
                        }`}
                      >
                        {st.online
                          ? `Online • ${st.players_online ?? 0}/${st.players_max ?? 0} (${st.latency_ms ?? 0}ms)`
                          : "Unreachable"}
                      </span>
                    )}
                  </div>
                  <div className="text-xs text-slate-400">
                    {s.host}:{s.port}
                    {st?.version_name ? ` • ${st.version_name}` : ""}
                  </div>
                  {(st?.motd || s.description) && (
                    <div className="text-[11px] text-slate-500 truncate mt-0.5">
                      {st?.motd || s.description}
                    </div>
                  )}
                </div>
              </div>

              <div className="flex items-center gap-2">
                <button
                  type="button"
                  disabled={offline}
                  onClick={() => void pingOne(s)}
                  className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white disabled:opacity-40"
                  title="Refresh server status"
                >
                  <RefreshCw size={14} />
                </button>
                <button
                  type="button"
                  disabled={!activeProfile}
                  onClick={() => void onLaunchServer(s.host, s.port)}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg eclipse-btn-primary text-xs font-semibold disabled:opacity-40"
                >
                  <Play size={12} fill="currentColor" />
                  <span>Join</span>
                </button>
                <button
                  type="button"
                  onClick={async () => {
                    await EclipseAPI.deleteServer(s.id);
                    await load();
                  }}
                  className="p-2 rounded-lg text-slate-500 hover:text-rose-400"
                  title="Remove server"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          );
        })}
        {servers.length === 0 && (
          <div className="py-10 text-center text-sm text-slate-500">
            No multiplayer servers saved yet.
          </div>
        )}
      </div>
    </div>
  );
}
