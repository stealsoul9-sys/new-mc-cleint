import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderPlus } from "lucide-react";
import { CatalogBrowser } from "../components/CatalogBrowser";
import { EclipseAPI } from "../services/tauri";
import type { MinecraftProfile } from "../services/types";

export function ShadersPage({
  activeProfile,
  offline,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
}) {
  const [notice, setNotice] = useState<string | null>(null);

  const handleImportShader = async () => {
    if (!activeProfile) return;
    const file = await open({
      multiple: false,
      filters: [{ name: "Shader Pack ZIP", extensions: ["zip"] }],
    });
    if (typeof file === "string") {
      await EclipseAPI.importShaderZip(activeProfile.id, file);
      setNotice(`Imported shader pack into "${activeProfile.name}".`);
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold text-white">Shader Packs</h2>
          <p className="text-xs text-slate-400 mt-1">
            Browse compatible shaders on Modrinth & CurseForge or import a local
            ZIP into the active profile.
          </p>
        </div>
        <button
          type="button"
          disabled={!activeProfile}
          onClick={() => void handleImportShader()}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-700 text-xs font-semibold text-white disabled:opacity-40"
        >
          <FolderPlus size={14} />
          <span>Import Shader ZIP</span>
        </button>
      </div>
      {notice && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {notice}
        </div>
      )}
      <CatalogBrowser
        projectType="shader_pack"
        activeProfile={activeProfile}
        offline={offline}
      />
    </div>
  );
}
