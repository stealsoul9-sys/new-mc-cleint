import { useState } from "react";
import { motion } from "framer-motion";
import { Cpu, Globe, Play, ShieldCheck, Sparkles, User } from "lucide-react";
import { EclipseLogo } from "../components/EclipseLogo";
import { LANGUAGES, type LangCode } from "../i18n/translations";
import type { ModLoader } from "../services/types";

interface OnboardingProps {
  initialStep: number;
  lang: LangCode;
  onLangChange: (l: LangCode) => void;
  onComplete: (cfg: {
    displayName: string;
    mcVersion: string;
    loader: ModLoader;
    performanceProfile: string;
  }) => void;
  onSkip: () => void;
}

const TOTAL_STEPS = 7;

export function OnboardingPage({
  initialStep,
  lang,
  onLangChange,
  onComplete,
  onSkip,
}: OnboardingProps) {
  const [step, setStep] = useState(Math.min(initialStep, TOTAL_STEPS - 1));
  const [displayName, setDisplayName] = useState("");
  const [mcVersion, setMcVersion] = useState("1.21.4");
  const [loader, setLoader] = useState<ModLoader>("fabric");
  const [perfProfile, setPerfProfile] = useState("balanced");
  const t = LANGUAGES[lang];

  const next = () => {
    if (step < TOTAL_STEPS - 1) setStep(step + 1);
    else onComplete({ displayName, mcVersion, loader, performanceProfile: perfProfile });
  };

  return (
    <div className="h-screen w-screen flex items-center justify-center p-6 relative overflow-hidden bg-[#060812]">
      <div className="absolute inset-0 bg-[radial-gradient(circle_at_25%_15%,rgba(139,92,246,0.2),transparent_40%),radial-gradient(circle_at_80%_85%,rgba(6,182,212,0.16),transparent_40%)]" />
      <motion.div
        key={step}
        initial={{ opacity: 0, x: 14 }}
        animate={{ opacity: 1, x: 0 }}
        transition={{ duration: 0.25 }}
        className="relative z-10 w-full max-w-2xl eclipse-glass rounded-2xl p-8 space-y-6 border border-violet-500/30"
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <EclipseLogo size={34} />
            <div className="text-xs uppercase tracking-widest text-cyan-300 font-semibold">
              Step {step + 1} of {TOTAL_STEPS}
            </div>
          </div>
          <button
            type="button"
            onClick={onSkip}
            className="text-xs text-slate-400 hover:text-white"
          >
            Skip setup
          </button>
        </div>

        {step === 0 && (
          <div className="space-y-4">
            <div className="flex items-center gap-2 text-xl font-bold text-white">
              <Globe size={20} className="text-cyan-400" />
              <span>Choose Language</span>
            </div>
            <div className="grid grid-cols-2 sm:grid-cols-3 gap-2.5">
              {(Object.keys(LANGUAGES) as LangCode[]).map((code) => (
                <button
                  key={code}
                  type="button"
                  onClick={() => onLangChange(code)}
                  className={`p-3 rounded-xl text-sm font-medium border transition-colors ${
                    lang === code
                      ? "bg-violet-600/25 border-cyan-400 text-white"
                      : "bg-slate-900/70 border-slate-700 text-slate-300 hover:border-slate-500"
                  }`}
                >
                  {LANGUAGES[code].label}
                </button>
              ))}
            </div>
          </div>
        )}

        {step === 1 && (
          <div className="space-y-4">
            <div className="flex items-center gap-2 text-xl font-bold text-white">
              <User size={20} className="text-violet-400" />
              <span>Welcome Profile</span>
            </div>
            <p className="text-xs text-slate-400">
              Your launcher display name is local to Eclipse Client and separate
              from your official Minecraft username.
            </p>
            <input
              type="text"
              placeholder="Preferred display name"
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
              className="w-full px-4 py-3 rounded-xl bg-slate-900 border border-slate-700 text-sm text-white"
            />
          </div>
        )}

        {step === 2 && (
          <div className="space-y-4">
            <div className="flex items-center gap-2 text-xl font-bold text-white">
              <ShieldCheck size={20} className="text-emerald-400" />
              <span>Connect Minecraft Account</span>
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div className="p-4 rounded-xl bg-slate-900/80 border border-cyan-500/40 space-y-1">
                <div className="font-semibold text-white text-sm">
                  Microsoft Account
                </div>
                <p className="text-xs text-slate-400">
                  Official OAuth sign-in for online multiplayer servers and
                  account verification. Configure in Accounts after setup.
                </p>
              </div>
              <div className="p-4 rounded-xl bg-slate-900/80 border border-slate-700 space-y-1">
                <div className="font-semibold text-white text-sm">
                  Offline Mode
                </div>
                <p className="text-xs text-slate-400">
                  Intended for local single-player and previously installed game
                  files. Does not bypass Microsoft authentication.
                </p>
              </div>
            </div>
          </div>
        )}

        {step === 3 && (
          <div className="space-y-4">
            <div className="text-xl font-bold text-white">
              Select Minecraft Version & Loader
            </div>
            <div className="grid grid-cols-2 gap-3">
              <input
                type="text"
                value={mcVersion}
                onChange={(e) => setMcVersion(e.target.value)}
                className="px-4 py-3 rounded-xl bg-slate-900 border border-slate-700 text-sm text-white"
                placeholder="e.g. 1.21.4"
              />
              <select
                value={loader}
                onChange={(e) => setLoader(e.target.value as ModLoader)}
                className="px-4 py-3 rounded-xl bg-slate-900 border border-slate-700 text-sm text-white"
              >
                <option value="fabric">Fabric (Recommended for FPS)</option>
                <option value="neoforge">NeoForge</option>
                <option value="forge">Forge</option>
                <option value="quilt">Quilt</option>
                <option value="vanilla">Vanilla</option>
              </select>
            </div>
          </div>
        )}

        {step === 4 && (
          <div className="space-y-4">
            <div className="flex items-center gap-2 text-xl font-bold text-white">
              <Cpu size={20} className="text-cyan-400" />
              <span>Performance Setup</span>
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              {[
                {
                  id: "ultra_performance",
                  title: "Ultra Performance",
                  desc: "Prioritizes frame rate & minimal overhead for lower-end PCs.",
                },
                {
                  id: "balanced",
                  title: "Balanced",
                  desc: "Balances visuals and FPS smoothly on most systems.",
                },
                {
                  id: "visual_quality",
                  title: "Visual Quality",
                  desc: "Enables enhancements and shaders where supported.",
                },
              ].map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => setPerfProfile(opt.id)}
                  className={`p-4 rounded-xl text-left border space-y-1 ${
                    perfProfile === opt.id
                      ? "bg-violet-600/20 border-cyan-400"
                      : "bg-slate-900/70 border-slate-700"
                  }`}
                >
                  <div className="text-sm font-semibold text-white">
                    {opt.title}
                  </div>
                  <div className="text-[11px] text-slate-400">{opt.desc}</div>
                </button>
              ))}
            </div>
          </div>
        )}

        {step === 5 && (
          <div className="space-y-3 text-center py-4">
            <Sparkles size={32} className="text-cyan-400 mx-auto" />
            <div className="text-xl font-bold text-white">
              Ready to Prepare Your Workspace
            </div>
            <p className="text-xs text-slate-400 max-w-md mx-auto">
              Your isolated profile ({mcVersion} — {loader}) and{" "}
              {perfProfile.replace("_", " ")} configuration will be created.
              Version files download cleanly from the Versions page whenever
              you're online.
            </p>
          </div>
        )}

        {step === 6 && (
          <div className="space-y-3 text-center py-4">
            <div className="text-2xl font-bold text-white">{t.readyTitle}</div>
            <p className="text-xs text-cyan-300">
              Minecraft {mcVersion} • {loader} •{" "}
              {perfProfile.replace("_", " ")}
            </p>
          </div>
        )}

        <div className="flex items-center justify-between pt-2">
          <button
            type="button"
            disabled={step === 0}
            onClick={() => setStep(Math.max(0, step - 1))}
            className="px-4 py-2 rounded-lg text-xs font-medium text-slate-400 hover:text-white disabled:opacity-30"
          >
            Back
          </button>
          <button
            type="button"
            onClick={next}
            className="inline-flex items-center gap-2 px-6 py-2.5 rounded-xl eclipse-btn-primary text-sm font-semibold"
          >
            {step === TOTAL_STEPS - 1 && <Play size={14} fill="currentColor" />}
            <span>{step === TOTAL_STEPS - 1 ? "Enter Eclipse Client" : "Continue"}</span>
          </button>
        </div>
      </motion.div>
    </div>
  );
}
