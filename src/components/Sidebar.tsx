import {
  Blocks,
  Box,
  Compass,
  Home,
  Layers,
  Palette,
  Play,
  Server,
  Settings,
  SlidersHorizontal,
  Sparkles,
  Shirt,
  UserCircle,
} from "lucide-react";
import { EclipseLogo } from "./EclipseLogo";

export type PageId =
  | "home"
  | "play"
  | "versions"
  | "mods"
  | "resource-packs"
  | "shaders"
  | "modpacks"
  | "servers"
  | "cosmetics"
  | "hud"
  | "accounts"
  | "settings";

interface SidebarProps {
  activePage: PageId;
  onSelect: (page: PageId) => void;
}

const TOP_NAV: { id: PageId; label: string; icon: typeof Home }[] = [
  { id: "home", label: "Home", icon: Home },
  { id: "play", label: "Instances", icon: Play },
  { id: "versions", label: "Versions", icon: Layers },
  { id: "mods", label: "Explore Mods", icon: Compass },
  { id: "resource-packs", label: "Resource Packs", icon: Palette },
  { id: "shaders", label: "Shaders", icon: Sparkles },
  { id: "modpacks", label: "Modpacks", icon: Box },
  { id: "servers", label: "Multiplayer", icon: Server },
  { id: "cosmetics", label: "Cosmetics", icon: Shirt },
  { id: "hud", label: "HUD & Modules", icon: SlidersHorizontal },
];

export const PAGE_TITLES: Record<PageId, string> = {
  home: "Home",
  play: "Profiles & Instances",
  versions: "Minecraft Versions",
  mods: "Explore Mods",
  "resource-packs": "Resource Packs & Worlds",
  shaders: "Shader Packs",
  modpacks: "Modpacks",
  servers: "Multiplayer Servers",
  cosmetics: "Cosmetics & Capes",
  hud: "HUD Editor & Keybinds",
  accounts: "Accounts",
  settings: "Settings",
};

export function Sidebar({ activePage, onSelect }: SidebarProps) {
  return (
    <aside className="w-[68px] shrink-0 bg-[#090b12]/95 border-r border-white/[0.07] flex flex-col items-center py-4 h-screen select-none z-20">
      <button
        type="button"
        onClick={() => onSelect("home")}
        title="Eclipse Client"
        className="mb-5 rounded-xl hover:scale-105 transition-transform"
      >
        <EclipseLogo size={36} />
      </button>

      <nav className="flex-1 flex flex-col items-center gap-1.5 overflow-y-auto eclipse-scroll w-full px-2">
        {TOP_NAV.map(({ id, label, icon: Icon }) => {
          const active = activePage === id;
          return (
            <button
              key={id}
              type="button"
              onClick={() => onSelect(id)}
              title={label}
              aria-label={label}
              className={`relative w-11 h-11 rounded-xl flex items-center justify-center transition-all group ${
                active
                  ? "bg-white/[0.1] text-white shadow-[inset_0_0_0_1px_rgba(139,92,246,0.45)]"
                  : "text-slate-400 hover:text-white hover:bg-white/[0.06]"
              }`}
            >
              {active && (
                <span className="absolute -left-2 w-1 h-5 rounded-r-full bg-gradient-to-b from-violet-400 to-cyan-400" />
              )}
              <Icon size={19} strokeWidth={active ? 2.2 : 1.8} />
            </button>
          );
        })}
      </nav>

      <div className="flex flex-col items-center gap-1.5 pt-3 border-t border-white/[0.07] w-full px-2">
        <button
          type="button"
          onClick={() => onSelect("accounts")}
          title="Accounts"
          aria-label="Accounts"
          className={`w-11 h-11 rounded-xl flex items-center justify-center transition-all ${
            activePage === "accounts"
              ? "bg-white/[0.1] text-white"
              : "text-slate-400 hover:text-white hover:bg-white/[0.06]"
          }`}
        >
          <UserCircle size={19} />
        </button>
        <button
          type="button"
          onClick={() => onSelect("settings")}
          title="Settings"
          aria-label="Settings"
          className={`w-11 h-11 rounded-xl flex items-center justify-center transition-all ${
            activePage === "settings"
              ? "bg-white/[0.1] text-white"
              : "text-slate-400 hover:text-white hover:bg-white/[0.06]"
          }`}
        >
          <Settings size={19} />
        </button>
      </div>
    </aside>
  );
}

// Re-export Blocks to keep icon import tree clean if needed
export { Blocks };
