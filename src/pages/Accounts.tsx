import { useState } from "react";
import { Check, RefreshCw, Shield, Trash2, UserPlus } from "lucide-react";
import { EclipseAPI } from "../services/tauri";
import type { Account, DeviceCodeSession } from "../services/types";

export function AccountsPage({
  accounts,
  onRefresh,
}: {
  accounts: Account[];
  onRefresh: () => Promise<void>;
}) {
  const [offlineName, setOfflineName] = useState("");
  const [deviceSession, setDeviceSession] = useState<DeviceCodeSession | null>(
    null
  );
  const [status, setStatus] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const handleStartMs = async () => {
    setBusy(true);
    setStatus(null);
    try {
      const session = await EclipseAPI.startMicrosoftLogin();
      setDeviceSession(session);
    } catch (err) {
      setStatus(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCompleteMs = async () => {
    if (!deviceSession) return;
    setBusy(true);
    setStatus(null);
    try {
      const acct = await EclipseAPI.completeMicrosoftLogin(
        deviceSession.device_code
      );
      setDeviceSession(null);
      setStatus(`Signed in securely as ${acct.username}.`);
      await onRefresh();
    } catch (err) {
      setStatus(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleAddOffline = async () => {
    setStatus(null);
    try {
      await EclipseAPI.addOfflineAccount(offlineName);
      setOfflineName("");
      setStatus("Added local offline player profile.");
      await onRefresh();
    } catch (err) {
      setStatus(String(err));
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white">Minecraft Accounts</h2>
        <p className="text-xs text-slate-400 mt-1">
          Sign in with an official Microsoft account for Online Mode. Tokens are
          stored strictly in OS credential storage and never exposed to the UI
          or logs.
        </p>
      </div>

      {status && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {status}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="eclipse-glass rounded-xl p-5 space-y-3">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <Shield size={16} className="text-cyan-400" />
            <span>Microsoft Account (Official OAuth)</span>
          </div>
          {!deviceSession ? (
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleStartMs()}
              className="px-4 py-2 rounded-lg eclipse-btn-primary text-xs font-semibold"
            >
              {busy ? "Starting..." : "Sign in with Microsoft"}
            </button>
          ) : (
            <div className="p-3.5 rounded-lg bg-slate-900 border border-violet-500/40 space-y-2 text-xs">
              <div className="text-slate-300">
                Open{" "}
                <a
                  href={deviceSession.verification_uri}
                  target="_blank"
                  rel="noreferrer"
                  className="text-cyan-300 underline"
                >
                  {deviceSession.verification_uri}
                </a>{" "}
                and enter code:
              </div>
              <div className="font-mono text-xl font-bold tracking-widest text-white">
                {deviceSession.user_code}
              </div>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleCompleteMs()}
                className="px-3.5 py-1.5 rounded-lg eclipse-btn-primary text-xs font-semibold"
              >
                {busy ? "Verifying..." : "Complete Sign-In"}
              </button>
            </div>
          )}
        </div>

        <div className="eclipse-glass rounded-xl p-5 space-y-3">
          <div className="flex items-center gap-2 text-sm font-semibold text-white">
            <UserPlus size={16} className="text-violet-400" />
            <span>Local Offline Profile</span>
          </div>
          <p className="text-[11px] text-slate-400">
            For playing cached versions offline. Does not bypass Microsoft
            authentication or grant access to online-mode multiplayer servers.
          </p>
          <div className="flex gap-2">
            <input
              type="text"
              placeholder="Player username (3–16 chars)"
              value={offlineName}
              onChange={(e) => setOfflineName(e.target.value)}
              className="flex-1 px-3 py-2 rounded-lg bg-slate-900 border border-slate-700 text-sm text-white"
            />
            <button
              type="button"
              onClick={() => void handleAddOffline()}
              className="px-4 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-600 text-xs font-semibold text-white"
            >
              Add
            </button>
          </div>
        </div>
      </div>

      <div className="space-y-2.5">
        {accounts.map((a) => (
          <div
            key={a.id}
            className={`eclipse-glass rounded-xl p-4 flex items-center justify-between gap-3 ${
              a.active ? "border-cyan-500/50" : ""
            }`}
          >
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-violet-600 to-cyan-500 overflow-hidden flex items-center justify-center text-xs font-bold text-white uppercase">
                {a.avatar_url ? (
                  <img
                    src={a.avatar_url}
                    alt={a.username}
                    className="w-full h-full object-cover"
                  />
                ) : (
                  a.username.slice(0, 2)
                )}
              </div>
              <div>
                <div className="text-sm font-semibold text-white">
                  {a.username}
                </div>
                <div className="text-[11px] text-slate-400 capitalize">
                  {a.account_type} • {a.status}
                </div>
              </div>
            </div>
            <div className="flex items-center gap-2">
              {a.account_type === "microsoft" && (
                <button
                  type="button"
                  onClick={async () => {
                    await EclipseAPI.refreshMicrosoftAccount(a.id);
                    await onRefresh();
                  }}
                  className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white"
                  title="Refresh token"
                >
                  <RefreshCw size={13} />
                </button>
              )}
              {a.active ? (
                <span className="inline-flex items-center gap-1 text-xs text-emerald-300 font-medium px-2">
                  <Check size={13} />
                  Active
                </span>
              ) : (
                <button
                  type="button"
                  onClick={async () => {
                    await EclipseAPI.switchAccount(a.id);
                    await onRefresh();
                  }}
                  className="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-xs text-white"
                >
                  Switch
                </button>
              )}
              <button
                type="button"
                onClick={async () => {
                  await EclipseAPI.removeAccount(a.id);
                  await onRefresh();
                }}
                className="p-2 rounded-lg text-slate-500 hover:text-rose-400"
              >
                <Trash2 size={14} />
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
