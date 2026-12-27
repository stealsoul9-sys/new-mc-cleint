import { ArrowRight, Blocks, Play, Plus, Server, Shirt, WifiOff } from "lucide-react";
import type { Account, MinecraftProfile } from "../services/types";
import type { PageId } from "../components/Sidebar";

interface HomeProps {
  activeProfile: MinecraftProfile | null;
  account: Account | null;
  offline: boolean;
  profilesCount: number;
  onNavigate: (page: PageId) => void;
  onLaunch: () => void;
}

export function Home({
  activeProfile,
  account,
  offline,
  profilesCount,
  onNavigate,
  onLaunch,
}: HomeProps) {
  return (
    <div className="space-y-6">
      {/* Greeting row */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="w-9 h-9 rounded-lg bg-gradient-to-br from-violet-500 to-cyan-400 flex items-center justify-center text-xs font-bold text-white uppercase overflow-hidden">
            {account?.avatar_url ? (
              <img
                src={account.avatar_url}
                alt={account.username}
                className="w-full h-full object-cover"
              />
            ) : (
              (account?.username?.slice(0, 2) ?? "EC")
            )}
          </div>
          <h1 className="text-xl font-bold tracking-tight text-white">
            Welcome back{account ? `, ${account.username}` : ""}
          </h1>
        </div>
        <span className="px-3 py-1 rounded-full bg-white/[0.06] border border-white/[0.1] text-[11px] font-semibold tracking-wider uppercase text-cyan-300">
          Java Edition
        </span>
      </div>

      {/* Cinematic Hero Banner */}
      <div className="relative overflow-hidden rounded-2xl border border-white/[0.1] bg-gradient-to-br from-[#1b1433] via-[#0e1428] to-[#082430] min-h-[280px] flex items-end p-8">
        <div className="absolute -right-10 -top-20 w-96 h-96 rounded-full bg-violet-600/25 blur-3xl pointer-events-none" />
        <div className="absolute right-28 bottom-0 w-72 h-72 rounded-full bg-cyan-500/20 blur-3xl pointer-events-none" />
        <div className="absolute inset-0 bg-gradient-to-t from-[#08090e]/85 via-transparent to-transparent pointer-events-none" />

        <div className="relative z-10 max-w-xl space-y-3">
          <h2 className="text-3xl sm:text-4xl font-extrabold tracking-tight text-white leading-tight">
            {activeProfile
              ? `Ready to launch ${activeProfile.name}`
              : "Set up your first instance"}
          </h2>
          <p className="text-sm text-slate-300/90 leading-relaxed">
            {activeProfile
              ? `Minecraft ${activeProfile.minecraft_version} with ${activeProfile.loader} — isolated mods, resource packs, shaders, and FPS tuning.`
              : "Pick a Minecraft version and loader, customize your HUD and cape, and browse Modrinth & CurseForge in one place."}
          </p>
          <div className="flex flex-wrap items-center gap-3 pt-2">
            {activeProfile ? (
              <button
                type="button"
                onClick={onLaunch}
                className="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-white text-slate-950 hover:bg-slate-200 font-bold text-sm transition-colors"
              >
                <Play size={15} fill="currentColor" />
                <span>Launch Game</span>
              </button>
            ) : (
              <button
                type="button"
                onClick={() => onNavigate("play")}
                className="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-white text-slate-950 hover:bg-slate-200 font-bold text-sm transition-colors"
              >
                <Plus size={16} />
                <span>New instance</span>
              </button>
            )}
            <button
              type="button"
              onClick={() => onNavigate("mods")}
              className="px-5 py-2.5 rounded-full bg-white/[0.08] hover:bg-white/[0.14] border border-white/[0.12] text-sm font-medium text-white transition-colors"
            >
              Explore Mods
            </button>
          </div>
        </div>
      </div>

      {offline && (
        <div className="flex items-start gap-3 p-4 rounded-xl bg-amber-500/10 border border-amber-500/30 text-amber-200 text-xs">
          <WifiOff size={16} className="shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold">Offline Mode active.</span> Cached
            Minecraft versions and local worlds stay available. Online-mode
            multiplayer servers require an authenticated Microsoft account.
          </div>
        </div>
      )}

      {/* Quick Action Cards */}
      <div className="space-y-3">
        <div className="flex items-center justify-between">
          <span className="text-[11px] font-bold uppercase tracking-widest text-slate-400">
            Quick Access
          </span>
          <button
            type="button"
            onClick={() => onNavigate("servers")}
            className="text-xs text-slate-400 hover:text-cyan-300 inline-flex items-center gap-1"
          >
            All servers <ArrowRight size={12} />
          </button>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-3.5">
          <button
            type="button"
            onClick={() => onNavigate("mods")}
            className="eclipse-card rounded-xl p-4 flex items-center gap-3.5 text-left"
          >
            <div className="w-10 h-10 rounded-lg bg-violet-500/15 border border-violet-500/30 flex items-center justify-center text-violet-300 shrink-0">
              <Blocks size={18} />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-semibold text-white truncate">
                Mod Library
              </div>
              <div className="text-xs text-slate-400 truncate">
                Modrinth & CurseForge
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => onNavigate("servers")}
            className="eclipse-card rounded-xl p-4 flex items-center gap-3.5 text-left"
          >
            <div className="w-10 h-10 rounded-lg bg-cyan-500/15 border border-cyan-500/30 flex items-center justify-center text-cyan-300 shrink-0">
              <Server size={18} />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-semibold text-white truncate">
                Multiplayer
              </div>
              <div className="text-xs text-slate-400 truncate">
                {profilesCount} instance(s) ready
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => onNavigate("cosmetics")}
            className="eclipse-card rounded-xl p-4 flex items-center gap-3.5 text-left"
          >
            <div className="w-10 h-10 rounded-lg bg-blue-500/15 border border-blue-500/30 flex items-center justify-center text-blue-300 shrink-0">
              <Shirt size={18} />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-semibold text-white truncate">
                Cosmetics & Capes
              </div>
              <div className="text-xs text-slate-400 truncate">
                3D local cape preview
              </div>
            </div>
          </button>
        </div>
      </div>
    </div>
  );
}
