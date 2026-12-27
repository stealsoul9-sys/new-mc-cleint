import { useState } from "react";
import { Crosshair, Keyboard, LayoutGrid, Save } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type { MinecraftProfile } from "../services/types";

interface HudModule {
  id: string;
  label: string;
  x: number;
  y: number;
  enabled: boolean;
  sample: string;
}

const DEFAULT_MODULES: HudModule[] = [
  { id: "fps", label: "FPS Display", x: 16, y: 16, enabled: true, sample: "FPS: 240" },
  { id: "cps", label: "CPS Counter", x: 16, y: 56, enabled: true, sample: "CPS: 11 | 8" },
  { id: "coords", label: "Coordinates", x: 16, y: 96, enabled: true, sample: "XYZ: 128 / 64 / -42" },
  { id: "keystrokes", label: "Keystrokes", x: 16, y: 148, enabled: true, sample: "[W] [A][S][D]" },
  { id: "ping", label: "Ping Display", x: 420, y: 16, enabled: true, sample: "28 ms" },
  { id: "armor", label: "Armor Status", x: 420, y: 56, enabled: false, sample: "Diamond Set" },
  { id: "mem", label: "Memory Usage", x: 420, y: 96, enabled: true, sample: "1420 / 4096 MB" },
  { id: "clock", label: "Clock", x: 220, y: 16, enabled: false, sample: "12:14" },
];

const DEFAULT_KEYBINDS: Record<string, string> = {
  "Eclipse In-Game Menu": "Right Shift",
  Zoom: "C",
  "Toggle Sprint": "R",
  "Toggle Sneak": "G",
  Waypoints: "M",
};

export function HudEditorPage({
  activeProfile,
}: {
  activeProfile: MinecraftProfile | null;
}) {
  const [preset, setPreset] = useState("PvP Profile");
  const [modules, setModules] = useState<HudModule[]>(DEFAULT_MODULES);
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [snapGrid, setSnapGrid] = useState(true);
  const [chSize, setChSize] = useState(10);
  const [chGap, setChGap] = useState(4);
  const [chThickness, setChThickness] = useState(2);
  const [chColor, setChColor] = useState("#06b6d4");
  const [keybinds, setKeybinds] = useState<Record<string, string>>(DEFAULT_KEYBINDS);
  const [status, setStatus] = useState<string | null>(null);

  const duplicateKeys = (() => {
    const counts: Record<string, number> = {};
    Object.values(keybinds).forEach((k) => {
      const norm = k.trim().toLowerCase();
      counts[norm] = (counts[norm] || 0) + 1;
    });
    return new Set(
      Object.entries(counts)
        .filter(([, c]) => c > 1)
        .map(([k]) => k)
    );
  })();

  const handleSave = async () => {
    if (!activeProfile) {
      setStatus("Select a Minecraft profile first to sync HUD settings.");
      return;
    }
    try {
      await EclipseAPI.saveHudLayout(
        activeProfile.id,
        preset,
        JSON.stringify(modules),
        JSON.stringify({ size: chSize, gap: chGap, thickness: chThickness, color: chColor }),
        JSON.stringify(keybinds)
      );
      setStatus(
        `Saved "${preset}" and synced config to ${activeProfile.name}/config/eclipse_client.json.`
      );
    } catch (err) {
      setStatus(String(err));
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold text-white">
            HUD Editor, Crosshair & Keybinds
          </h2>
          <p className="text-xs text-slate-400 mt-1">
            Drag modules on the canvas. Config syncs directly to the Eclipse
            Fabric in-game mod (Right Shift menu).
          </p>
        </div>
        <div className="flex items-center gap-2">
          <select
            value={preset}
            onChange={(e) => setPreset(e.target.value)}
            className="px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-xs text-white"
          >
            <option>PvP Profile</option>
            <option>Survival Profile</option>
            <option>BedWars Profile</option>
            <option>SkyWars Profile</option>
            <option>Custom Profile</option>
          </select>
          <button
            type="button"
            onClick={() => void handleSave()}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-lg eclipse-btn-primary text-xs font-semibold"
          >
            <Save size={14} />
            <span>Save & Sync</span>
          </button>
        </div>
      </div>

      {status && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {status}
        </div>
      )}

      <div className="eclipse-glass rounded-2xl p-4 space-y-3">
        <div className="flex items-center justify-between text-xs text-slate-300">
          <span className="inline-flex items-center gap-1.5 font-semibold">
            <LayoutGrid size={14} className="text-cyan-400" />
            Interactive HUD Canvas
          </span>
          <label className="flex items-center gap-1.5 cursor-pointer">
            <input
              type="checkbox"
              checked={snapGrid}
              onChange={(e) => setSnapGrid(e.target.checked)}
            />
            <span>Snap to grid (8px)</span>
          </label>
        </div>
        <div
          className="relative h-72 rounded-xl bg-gradient-to-br from-[#0b1021] via-[#101830] to-[#080d1b] border border-slate-700/80 overflow-hidden select-none"
          style={{
            backgroundImage: snapGrid
              ? "linear-gradient(to right, rgba(148,163,184,0.06) 1px, transparent 1px), linear-gradient(to bottom, rgba(148,163,184,0.06) 1px, transparent 1px)"
              : undefined,
            backgroundSize: "16px 16px",
          }}
          onPointerMove={(e) => {
            if (!draggingId) return;
            const rect = e.currentTarget.getBoundingClientRect();
            let nx = Math.max(4, Math.min(rect.width - 110, e.clientX - rect.left - 45));
            let ny = Math.max(4, Math.min(rect.height - 32, e.clientY - rect.top - 14));
            if (snapGrid) {
              nx = Math.round(nx / 8) * 8;
              ny = Math.round(ny / 8) * 8;
            }
            setModules((prev) =>
              prev.map((m) => (m.id === draggingId ? { ...m, x: nx, y: ny } : m))
            );
          }}
          onPointerUp={() => setDraggingId(null)}
          onPointerLeave={() => setDraggingId(null)}
        >
          {/* Live Crosshair centered inside preview */}
          <div className="pointer-events-none absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2">
            <div style={{ width: chThickness, height: chSize, background: chColor, position: "absolute", left: -chThickness / 2, top: -(chGap + chSize) }} />
            <div style={{ width: chThickness, height: chSize, background: chColor, position: "absolute", left: -chThickness / 2, top: chGap }} />
            <div style={{ height: chThickness, width: chSize, background: chColor, position: "absolute", top: -chThickness / 2, left: -(chGap + chSize) }} />
            <div style={{ height: chThickness, width: chSize, background: chColor, position: "absolute", top: -chThickness / 2, left: chGap }} />
          </div>

          {modules
            .filter((m) => m.enabled)
            .map((m) => (
              <div
                key={m.id}
                onPointerDown={() => setDraggingId(m.id)}
                style={{ left: m.x, top: m.y }}
                className="absolute px-2.5 py-1 rounded-md bg-slate-950/75 border border-violet-500/50 text-[11px] font-mono text-white cursor-move shadow-md"
              >
                {m.sample}
              </div>
            ))}
        </div>

        <div className="flex flex-wrap gap-2">
          {modules.map((m) => (
            <button
              key={m.id}
              type="button"
              onClick={() =>
                setModules((prev) =>
                  prev.map((x) =>
                    x.id === m.id ? { ...x, enabled: !x.enabled } : x
                  )
                )
              }
              className={`px-2.5 py-1 rounded-md text-[11px] border ${
                m.enabled
                  ? "bg-violet-600/25 border-violet-400/50 text-white"
                  : "bg-slate-900 border-slate-700 text-slate-400"
              }`}
            >
              {m.label}
            </button>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="eclipse-glass rounded-xl p-5 space-y-3">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <Crosshair size={15} className="text-cyan-400" />
            <span>Crosshair Editor</span>
          </div>
          <label className="flex items-center justify-between text-xs text-slate-300">
            <span>Size ({chSize}px)</span>
            <input type="range" min={3} max={24} value={chSize} onChange={(e) => setChSize(Number(e.target.value))} />
          </label>
          <label className="flex items-center justify-between text-xs text-slate-300">
            <span>Gap ({chGap}px)</span>
            <input type="range" min={0} max={16} value={chGap} onChange={(e) => setChGap(Number(e.target.value))} />
          </label>
          <label className="flex items-center justify-between text-xs text-slate-300">
            <span>Thickness ({chThickness}px)</span>
            <input type="range" min={1} max={5} value={chThickness} onChange={(e) => setChThickness(Number(e.target.value))} />
          </label>
          <label className="flex items-center justify-between text-xs text-slate-300">
            <span>Color</span>
            <input type="color" value={chColor} onChange={(e) => setChColor(e.target.value)} />
          </label>
        </div>

        <div className="eclipse-glass rounded-xl p-5 space-y-2.5">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <Keyboard size={15} className="text-violet-400" />
            <span>Keybind Manager</span>
          </div>
          {Object.entries(keybinds).map(([action, key]) => {
            const conflict = duplicateKeys.has(key.trim().toLowerCase());
            return (
              <div key={action} className="flex items-center justify-between gap-2 text-xs">
                <span className="text-slate-300">{action}</span>
                <input
                  type="text"
                  value={key}
                  onChange={(e) =>
                    setKeybinds((prev) => ({ ...prev, [action]: e.target.value }))
                  }
                  className={`w-32 px-2 py-1 rounded bg-slate-900 border text-right text-white ${
                    conflict ? "border-rose-500 text-rose-300" : "border-slate-700"
                  }`}
                />
              </div>
            );
          })}
          {duplicateKeys.size > 0 && (
            <div className="text-[11px] text-rose-300">
              Keybind conflict detected! Assign unique keys to avoid overlaps.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
