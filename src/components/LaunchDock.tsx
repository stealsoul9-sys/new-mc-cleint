import { Play, Plus, Settings2 } from "lucide-react";
import type { MinecraftProfile } from "../services/types";

interface LaunchDockProps {
  activeProfile: MinecraftProfile | null;
  onLaunch: () => void;
  onManageProfiles: () => void;
}

export function LaunchDock({
  activeProfile,
  onLaunch,
  onManageProfiles,
}: LaunchDockProps) {
  return (
    <div className="h-16 shrink-0 border-t border-white/[0.07] bg-[#090b12]/90 backdrop-blur-xl px-6 flex items-center justify-between gap-4 z-10">
      <div className="min-w-[160px]">
        <div className="text-xs font-semibold text-white truncate">
          {activeProfile ? activeProfile.name : "No profile selected"}
        </div>
        <div className="text-[11px] text-slate-400 truncate capitalize">
          {activeProfile
            ? `Minecraft ${activeProfile.minecraft_version} • ${activeProfile.loader}`
            : "Create an instance to play"}
        </div>
      </div>

      <button
        type="button"
        onClick={activeProfile ? onLaunch : onManageProfiles}
        className="flex items-center gap-2.5 px-8 py-2.5 rounded-full eclipse-btn-primary text-sm font-bold tracking-wide shadow-lg"
      >
        {activeProfile ? (
          <>
            <Play size={15} fill="currentColor" />
            <span>LAUNCH ECLIPSE</span>
          </>
        ) : (
          <>
            <Plus size={16} />
            <span>Create Instance</span>
          </>
        )}
      </button>

      <div className="min-w-[160px] flex justify-end">
        <button
          type="button"
          onClick={onManageProfiles}
          className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.08] text-xs text-slate-300 transition-colors"
        >
          <Settings2 size={14} />
          <span>Profiles</span>
        </button>
      </div>
    </div>
  );
}
