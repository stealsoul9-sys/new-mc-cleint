import { useEffect, useState } from "react";
import { KeyRound, Save } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type { JavaInstallation, LauncherSettings } from "../services/types";

export function SettingsPage({
  settings,
  onRefresh,
}: {
  settings: LauncherSettings | null;
  onRefresh: () => Promise<void>;
}) {
  const [form, setForm] = useState<LauncherSettings | null>(settings);
  const [cfKeyInput, setCfKeyInput] = useState("");
  const [javas, setJavas] = useState<JavaInstallation[]>([]);
  const [status, setStatus] = useState<string | null>(null);

  useEffect(() => {
    setForm(settings);
    void EclipseAPI.detectJava().then(setJavas);
  }, [settings]);

  if (!form) {
    return (
      <div className="text-sm text-slate-400">Loading Eclipse Client settings...</div>
    );
  }

  const handleSave = async () => {
    await EclipseAPI.saveSettings(form);
    setStatus("Saved Eclipse Client settings.");
    await onRefresh();
  };

  const handleSaveCfKey = async () => {
    const ok = await EclipseAPI.setCurseForgeApiKey(cfKeyInput);
    setCfKeyInput("");
    setStatus(
      ok
        ? "CurseForge API key stored securely in OS keyring."
        : "CurseForge API key cleared."
    );
    await onRefresh();
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white">Settings</h2>
        <p className="text-xs text-slate-400 mt-1">
          Configure Offline Mode, Java runtime, Discord Rich Presence, and
          secure backend API integrations.
        </p>
      </div>

      {status && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {status}
        </div>
      )}

      <div className="eclipse-glass rounded-xl p-5 space-y-4">
        <div className="text-sm font-semibold text-white">General & Runtime</div>
        <label className="flex items-center justify-between text-sm text-slate-200">
          <span>Force Offline Mode</span>
          <input
            type="checkbox"
            checked={form.offline_mode}
            onChange={(e) => setForm({ ...form, offline_mode: e.target.checked })}
          />
        </label>
        <label className="flex items-center justify-between text-sm text-slate-200">
          <span>Close Eclipse Client when Minecraft launches</span>
          <input
            type="checkbox"
            checked={form.close_on_launch}
            onChange={(e) =>
              setForm({ ...form, close_on_launch: e.target.checked })
            }
          />
        </label>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div>
            <label className="block text-xs text-slate-400 mb-1">
              Default Memory (MB)
            </label>
            <input
              type="number"
              min={1024}
              step={512}
              value={form.default_memory_mb}
              onChange={(e) =>
                setForm({ ...form, default_memory_mb: Number(e.target.value) })
              }
              className="w-full px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
            />
          </div>
          <div>
            <label className="block text-xs text-slate-400 mb-1">
              Detected Java Runtime
            </label>
            <select
              value={form.default_java_path ?? ""}
              onChange={(e) =>
                setForm({ ...form, default_java_path: e.target.value || null })
              }
              className="w-full px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
            >
              <option value="">Auto-detect</option>
              {javas.map((j) => (
                <option key={j.path} value={j.path}>
                  Java {j.major} ({j.version})
                </option>
              ))}
            </select>
          </div>
        </div>
      </div>

      <div className="eclipse-glass rounded-xl p-5 space-y-3">
        <div className="text-sm font-semibold text-white">
          Discord Rich Presence
        </div>
        {(
          [
            ["discord_enabled", "Enable Discord Rich Presence"],
            ["discord_show_activity", "Show current activity"],
            ["discord_show_version", "Show Minecraft version & loader"],
            ["discord_show_server", "Show active multiplayer server"],
            ["discord_show_elapsed", "Show elapsed session time"],
          ] as const
        ).map(([key, label]) => (
          <label
            key={key}
            className="flex items-center justify-between text-sm text-slate-200"
          >
            <span>{label}</span>
            <input
              type="checkbox"
              checked={form[key]}
              onChange={(e) => setForm({ ...form, [key]: e.target.checked })}
            />
          </label>
        ))}
      </div>

      <div className="eclipse-glass rounded-xl p-5 space-y-3">
        <div className="flex items-center gap-2 text-sm font-semibold text-white">
          <KeyRound size={15} className="text-violet-400" />
          <span>Integrations — CurseForge API Key</span>
        </div>
        <div className="text-xs text-slate-400">
          Status:{" "}
          <span
            className={
              form.curseforge_api_key_configured
                ? "text-emerald-300"
                : "text-amber-300"
            }
          >
            {form.curseforge_api_key_configured
              ? "Configured in secure backend storage"
              : "Not configured"}
          </span>
        </div>
        <div className="flex gap-2">
          <input
            type="password"
            placeholder="Paste official CurseForge API key"
            value={cfKeyInput}
            onChange={(e) => setCfKeyInput(e.target.value)}
            className="flex-1 px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
          />
          <button
            type="button"
            onClick={() => void handleSaveCfKey()}
            className="px-4 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-600 text-xs font-semibold text-white"
          >
            Store Securely
          </button>
        </div>
      </div>

      <div className="flex items-center justify-between pt-1">
        <div className="text-[11px] text-slate-500">
          Eclipse Client v1.0.0 • Data directory: {form.data_directory}
        </div>
        <button
          type="button"
          onClick={() => void handleSave()}
          className="inline-flex items-center gap-2 px-5 py-2.5 rounded-xl eclipse-btn-primary text-sm font-semibold"
        >
          <Save size={15} />
          <span>Save Settings</span>
        </button>
      </div>
    </div>
  );
}
