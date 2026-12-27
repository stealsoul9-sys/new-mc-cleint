import { motion } from "framer-motion";
import { EclipseLogo } from "../components/EclipseLogo";
import { LANGUAGES, type LangCode } from "../i18n/translations";

export function WelcomePage({
  lang,
  onStart,
  onSignIn,
}: {
  lang: LangCode;
  onStart: () => void;
  onSignIn: () => void;
}) {
  const t = LANGUAGES[lang];
  return (
    <div className="h-screen w-screen flex items-center justify-center relative overflow-hidden bg-[#060812]">
      <div className="absolute inset-0 bg-[radial-gradient(circle_at_30%_20%,rgba(139,92,246,0.28),transparent_45%),radial-gradient(circle_at_75%_80%,rgba(6,182,212,0.22),transparent_45%)]" />
      <motion.div
        initial={{ opacity: 0, y: 18 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.55 }}
        className="relative z-10 text-center space-y-6 max-w-xl px-6"
      >
        <div className="flex justify-center">
          <EclipseLogo size={76} />
        </div>
        <div className="space-y-2">
          <h1 className="text-5xl font-extrabold tracking-tight text-white">
            ECLIPSE CLIENT
          </h1>
          <p className="text-lg text-cyan-300/90 font-medium">{t.tagline}</p>
        </div>
        <div className="flex flex-col sm:flex-row items-center justify-center gap-3 pt-2">
          <button
            type="button"
            onClick={onStart}
            className="w-full sm:w-auto px-8 py-3.5 rounded-xl eclipse-btn-primary text-sm font-semibold"
          >
            {t.getStarted}
          </button>
          <button
            type="button"
            onClick={onSignIn}
            className="w-full sm:w-auto px-6 py-3.5 rounded-xl bg-slate-900/80 hover:bg-slate-800 border border-slate-700 text-sm text-slate-200 font-medium"
          >
            {t.alreadyHaveAccount}
          </button>
        </div>
      </motion.div>
    </div>
  );
}
