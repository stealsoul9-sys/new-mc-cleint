import { useState } from "react";
import { Play, Plus, Trash2 } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type { MinecraftProfile, ModLoader } from "../services/types";

interface PlayProps {
  profiles: MinecraftProfile[];
  activeProfileId: string;
  onSelectProfile: (id: string) => void;
  offline: boolean;
  onRefresh: () => Promise<void>;
  onLaunch: (profileId: string) => Promise<void>;
}

export function PlayPage({
  profiles,
  activeProfileId,
  onSelectProfile,
  offline,
  onRefresh,
  onLaunch,
}: PlayProps) {
  const [name, setName] = useState("");
  const [mcVersion, setMcVersion] = useState("1.21.4");
  const [loader, setLoader] = useState<ModLoader>("fabric");
  const [memoryMb, setMemoryMb] = useState(4096);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleCreate = async () => {
    if (!name.trim()) {
      setError("Enter a profile name.");
      return;
    }
    setCreating(true);
    setError(null);
    try {
      const created = await EclipseAPI.createProfile({
        name: name.trim(),
        minecraft_version: mcVersion.trim(),
        loader,
        memory_mb: memoryMb,
      });
      setName("");
      await onRefresh();
      onSelectProfile(created.id);
    } catch (err) {
      setError(String(err));
    } finally {
      setCreating(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold text-white">Profiles & Launch</h2>
          <p className="text-xs text-slate-400 mt-1">
            Each profile keeps its own isolated mods, resource packs, shaders,
            saves, and config directories.
          </p>
        </div>
      </div>

      {error && (
        <div className="p-3 rounded-lg bg-rose-500/10 border border-rose-500/30 text-xs text-rose-200">
          {error}
        </div>
      )}

      <div className="eclipse-glass rounded-xl p-5 space-y-4">
        <div className="text-sm font-semibold text-white">
          Create Isolated Profile
        </div>
        <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
          <input
            type="text"
            placeholder="Profile name (e.g. Survival 1.21)"
            value={name}
            onChange={(e) => setName(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <input
            type="text"
            placeholder="Minecraft version (e.g. 1.21.4)"
            value={mcVersion}
            onChange={(e) => setMcVersion(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <select
            value={loader}
            onChange={(e) => setLoader(e.target.value as ModLoader)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          >
            <option value="fabric">Fabric</option>
            <option value="forge">Forge</option>
            <option value="neoforge">NeoForge</option>
            <option value="quilt">Quilt</option>
            <option value="vanilla">Vanilla</option>
          </select>
          <input
            type="number"
            min={1024}
            step={512}
            value={memoryMb}
            onChange={(e) => setMemoryMb(Number(e.target.value))}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
        </div>
        <button
          type="button"
          onClick={() => void handleCreate()}
          disabled={creating}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-lg eclipse-btn-primary text-sm font-semibold"
        >
          <Plus size={15} />
          <span>{creating ? "Creating..." : "Create Profile"}</span>
        </button>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {profiles.map((p) => {
          const active = p.id === activeProfileId;
          return (
            <div
              key={p.id}
              onClick={() => onSelectProfile(p.id)}
              className={`eclipse-glass rounded-xl p-5 cursor-pointer transition-all space-y-3 ${
                active ? "border-cyan-500/60 ring-1 ring-cyan-500/30" : ""
              }`}
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <div className="font-semibold text-white">{p.name}</div>
                  <div className="text-xs text-cyan-300 mt-0.5 capitalize">
                    Minecraft {p.minecraft_version} — {p.loader}
                  </div>
                </div>
                <span
                  className={`text-[10px] px-2 py-0.5 rounded-full border ${
                    p.installed
                      ? "bg-emerald-500/10 text-emerald-300 border-emerald-500/30"
                      : "bg-slate-800 text-slate-400 border-slate-700"
                  }`}
                >
                  {p.installed ? "Cached" : "Install Needed"}
                </span>
              </div>
              <div className="text-[11px] text-slate-500 truncate">
                RAM: {p.memory_mb} MB • {offline ? "Offline Ready Check" : "Online Ready"}
              </div>
              <div className="flex items-center justify-between pt-1">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    void onLaunch(p.id);
                  }}
                  className="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-lg eclipse-btn-primary text-xs font-semibold"
                >
                  <Play size={13} fill="currentColor" />
                  <span>Launch</span>
                </button>
                <button
                  type="button"
                  onClick={async (e) => {
                    e.stopPropagation();
                    await EclipseAPI.deleteProfile(p.id);
                    await onRefresh();
                  }}
                  className="p-2 rounded-lg text-slate-500 hover:text-rose-400 hover:bg-rose-500/10"
                  title="Delete profile"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
