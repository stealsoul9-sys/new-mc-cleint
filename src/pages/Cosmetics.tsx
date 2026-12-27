import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Info, RotateCw, Upload, ZoomIn, ZoomOut } from "lucide-react";
import sampleCapeUrl from "../assets/capes/eclipse-sample-cape.png";

export function CosmeticsPage() {
  const [rotY, setRotY] = useState(20);
  const [zoom, setZoom] = useState(1.1);
  const [enabled, setEnabled] = useState(true);
  const [selectedCape, setSelectedCape] = useState(sampleCapeUrl);
  const [notice, setNotice] = useState<string | null>(null);

  const handleImportCape = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: "Minecraft Cape PNG", extensions: ["png"] }],
    });
    if (typeof file === "string") {
      setNotice(
        `Selected cape asset: ${file}. Validate and save via backend import_cape_png command.`
      );
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold text-white">Cosmetics & Capes</h2>
          <p className="text-xs text-slate-400 mt-1">
            Interactive 3D cape preview using your supplied 64×32 Minecraft
            cape artwork verbatim.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void handleImportCape()}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-700 text-xs font-semibold text-white"
        >
          <Upload size={14} />
          <span>Import Cape PNG</span>
        </button>
      </div>

      <div className="flex items-start gap-2.5 p-3.5 rounded-xl bg-amber-500/10 border border-amber-500/30 text-xs text-amber-200">
        <Info size={16} className="shrink-0 mt-0.5" />
        <span>
          <strong>Visibility scope:</strong> Local Preview cosmetics are visible
          only in Eclipse Client and your local session unless supported by a
          server-authorized cosmetic ecosystem or official Microsoft account
          entitlement.
        </span>
      </div>

      {notice && (
        <div className="p-3 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-xs text-cyan-200">
          {notice}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
        <div className="eclipse-glass rounded-2xl p-6 flex flex-col items-center justify-center min-h-[380px] relative overflow-hidden">
          <div className="text-[11px] uppercase tracking-wider text-slate-400 mb-4">
            3D Player Cape Preview (Rotate & Zoom)
          </div>
          <div
            style={{
              perspective: "900px",
              transform: `scale(${zoom})`,
            }}
            className="transition-transform"
          >
            <div
              style={{
                transform: `rotateY(${rotY}deg) rotateX(6deg)`,
                transformStyle: "preserve-3d",
              }}
              className="relative w-28 h-44 flex items-center justify-center transition-transform duration-150"
            >
              {/* Stylized player torso */}
              <div className="w-20 h-28 rounded-sm bg-gradient-to-b from-slate-700 to-slate-800 border border-slate-600/80 shadow-lg" />
              {/* Head */}
              <div className="absolute -top-2 w-16 h-16 rounded-sm bg-gradient-to-b from-slate-600 to-slate-700 border border-slate-500/70" />
              {/* Rendered Cape Front Slice (10x16 UV from 64x32 texture) */}
              {enabled && (
                <div
                  style={{
                    transform: "translateZ(-14px) rotateX(8deg)",
                    backgroundImage: `url(${selectedCape})`,
                    backgroundSize: "640% 200%",
                    backgroundPosition: "-16% -6%",
                    imageRendering: "pixelated",
                  }}
                  className="absolute top-12 w-20 h-32 rounded-[2px] border border-red-900/60 shadow-2xl"
                  title="User-supplied Eclipse sample cape"
                />
              )}
            </div>
          </div>

          <div className="flex items-center gap-3 mt-8">
            <button
              type="button"
              onClick={() => setRotY((r) => r - 30)}
              className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white"
              title="Rotate left"
            >
              <RotateCw size={14} className="-scale-x-100" />
            </button>
            <input
              type="range"
              min={-180}
              max={180}
              value={rotY}
              onChange={(e) => setRotY(Number(e.target.value))}
              className="w-36 accent-cyan-400"
            />
            <button
              type="button"
              onClick={() => setRotY((r) => r + 30)}
              className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white"
              title="Rotate right"
            >
              <RotateCw size={14} />
            </button>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.max(0.7, z - 0.1))}
              className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white"
            >
              <ZoomOut size={14} />
            </button>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.min(1.6, z + 0.1))}
              className="p-2 rounded-lg bg-slate-900 border border-slate-700 text-slate-300 hover:text-white"
            >
              <ZoomIn size={14} />
            </button>
          </div>
        </div>

        <div className="eclipse-glass rounded-2xl p-5 space-y-4">
          <div className="text-sm font-semibold text-white">Available Capes</div>
          <div
            onClick={() => setSelectedCape(sampleCapeUrl)}
            className="p-4 rounded-xl bg-slate-900/90 border border-cyan-500/50 flex items-center justify-between gap-3 cursor-pointer"
          >
            <div className="flex items-center gap-3">
              <img
                src={sampleCapeUrl}
                alt="Supplied Eclipse sample cape texture"
                className="w-16 h-8 rounded border border-slate-700"
                style={{ imageRendering: "pixelated" }}
              />
              <div>
                <div className="text-sm font-semibold text-white">
                  Eclipse Sample Cape
                </div>
                <div className="text-[11px] text-amber-300">
                  Local Preview Cosmetic • 64×32 PNG
                </div>
              </div>
            </div>
            <label className="flex items-center gap-2 text-xs text-slate-300">
              <input
                type="checkbox"
                checked={enabled}
                onChange={(e) => setEnabled(e.target.checked)}
              />
              <span>Enabled</span>
            </label>
          </div>

          <div className="pt-2 border-t border-slate-800 space-y-1.5 text-xs text-slate-400">
            <div className="font-semibold text-slate-200">
              Extensible Cosmetic Architecture
            </div>
            <p>
              Ready for future Hats, Wings, Back Accessories, Emotes, and Player
              Animations with explicit Local Preview / Eclipse-Supported /
              Server-Authorized / Official Minecraft Account tags.
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
