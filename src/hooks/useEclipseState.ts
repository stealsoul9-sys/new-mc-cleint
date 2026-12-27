import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { EclipseAPI } from "../services/tauri";
import type {
  Account,
  DownloadProgressEvent,
  LauncherSettings,
  MinecraftProfile,
} from "../services/types";

export function useEclipseState() {
  const [profiles, setProfiles] = useState<MinecraftProfile[]>([]);
  const [activeProfileId, setActiveProfileId] = useState<string>("");
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [settings, setSettings] = useState<LauncherSettings | null>(null);
  const [online, setOnline] = useState<boolean>(true);
  const [downloads, setDownloads] = useState<Record<string, DownloadProgressEvent>>({});
  const [notice, setNotice] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [pList, aList, s, isOnline] = await Promise.all([
        EclipseAPI.listProfiles(),
        EclipseAPI.listAccounts(),
        EclipseAPI.getSettings(),
        EclipseAPI.checkOnlineStatus(),
      ]);
      setProfiles(pList);
      setAccounts(aList);
      setSettings(s);
      setOnline(isOnline);
      setActiveProfileId((prev) =>
        prev && pList.some((p) => p.id === prev) ? prev : pList[0]?.id ?? ""
      );
    } catch (err) {
      setNotice(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
    const unlisten = listen<DownloadProgressEvent>(
      "eclipse://download-progress",
      (event) => {
        setDownloads((prev) => ({
          ...prev,
          [event.payload.task_id]: event.payload,
        }));
      }
    );
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [refresh]);

  const activeProfile = profiles.find((p) => p.id === activeProfileId) ?? null;
  const activeAccount = accounts.find((a) => a.active) ?? accounts[0] ?? null;
  const effectiveOffline = Boolean(settings?.offline_mode || !online);

  return {
    profiles,
    activeProfile,
    activeProfileId,
    setActiveProfileId,
    accounts,
    activeAccount,
    settings,
    setSettings,
    online,
    effectiveOffline,
    downloads,
    notice,
    setNotice,
    refresh,
  };
}
