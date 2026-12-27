import { CatalogBrowser } from "../components/CatalogBrowser";
import type { MinecraftProfile } from "../services/types";

export function ModpacksPage({
  activeProfile,
  offline,
}: {
  activeProfile: MinecraftProfile | null;
  offline: boolean;
}) {
  return (
    <div className="space-y-5">
      <div>
        <h2 className="text-2xl font-bold text-white">Modpacks</h2>
        <p className="text-xs text-slate-400 mt-1">
          Discover curated modpacks from Modrinth and CurseForge.
        </p>
      </div>
      <CatalogBrowser
        projectType="modpack"
        activeProfile={activeProfile}
        offline={offline}
      />
    </div>
  );
}
