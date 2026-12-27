import { Search, Wifi, WifiOff } from "lucide-react";
import type { Account } from "../services/types";
import { PAGE_TITLES, type PageId } from "./Sidebar";

interface TopBarProps {
  activePage: PageId;
  offline: boolean;
  account: Account | null;
  onOpenAccounts: () => void;
  onQuickSearch: (query: string) => void;
}

export function TopBar({
  activePage,
  offline,
  account,
  onOpenAccounts,
  onQuickSearch,
}: TopBarProps) {
  return (
    <header className="h-14 shrink-0 border-b border-white/[0.07] bg-[#090b12]/80 backdrop-blur-md px-5 flex items-center justify-between gap-4 z-10">
      <div className="flex items-center gap-2.5 min-w-[160px]">
        <span className="text-sm font-semibold text-white tracking-tight">
          {PAGE_TITLES[activePage]}
        </span>
      </div>

      <div className="relative flex-1 max-w-md hidden sm:block">
        <Search
          size={14}
          className="absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400"
        />
        <input
          type="text"
          placeholder="Search profiles, mods, servers..."
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              onQuickSearch((e.target as HTMLInputElement).value);
            }
          }}
          className="w-full pl-9 pr-14 py-1.5 rounded-full bg-white/[0.04] hover:bg-white/[0.07] focus:bg-white/[0.08] border border-white/[0.09] text-xs text-white placeholder-slate-400 focus:outline-none focus:border-violet-400/60 transition-colors"
        />
        <span className="absolute right-2.5 top-1/2 -translate-y-1/2 px-1.5 py-0.5 rounded bg-white/[0.08] text-[10px] text-slate-400 font-mono">
          Ctrl K
        </span>
      </div>

      <div className="flex items-center gap-2.5">
        <div
          className={`flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11px] font-medium border ${
            offline
              ? "bg-amber-500/10 text-amber-300 border-amber-500/30"
              : "bg-emerald-500/10 text-emerald-300 border-emerald-500/30"
          }`}
        >
          {offline ? <WifiOff size={12} /> : <Wifi size={12} />}
          <span>{offline ? "Offline" : "Online"}</span>
        </div>

        <button
          type="button"
          onClick={onOpenAccounts}
          className="flex items-center gap-2 pl-1.5 pr-3 py-1 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.09] transition-colors"
        >
          <div className="w-6 h-6 rounded-full bg-gradient-to-br from-violet-500 to-cyan-400 flex items-center justify-center text-[10px] font-bold text-white uppercase overflow-hidden shrink-0">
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
          <span className="text-xs font-medium text-white max-w-[110px] truncate">
            {account?.username ?? "Sign in"}
          </span>
        </button>
      </div>
    </header>
  );
}
