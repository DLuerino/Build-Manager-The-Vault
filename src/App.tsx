import { useState, useEffect } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";

const pageVariants = {
  initial: { opacity: 0, y: 10 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0, y: -10 },
};

// ── FUERA de App ─────────────────────────────────────────────────────
const DiabloPanel = ({ onBack }: { onBack: () => void }) => {
  const [url, setUrl] = useState("");
  const [status, setStatus] = useState("Inicializando datos del juego...");
  const [build, setBuild] = useState<any>(null);
  const [cacheReady, setCacheReady] = useState(false);

  useEffect(() => {
    const initCache = async () => {
      try {
        const msg: string = await invoke("update_game_cache", { force: false });
        setStatus(`Cache listo. ${msg}`);
        setCacheReady(true);
      } catch (error) {
        setStatus(`Error inicializando caché: ${error}`);
      }
    };
    initCache();
  }, []);

  const handleSync = async () => {
    if (!cacheReady) {
      setStatus("Esperando caché...");
      return;
    }
    setStatus("Extracting Essence...");
    try {
      const data: any = await invoke("sync_diablo_build", { url });
      setBuild(data);
      setStatus(`Build "${data.name}" sincronizada.`);
    } catch (error) {
      console.error(error);
      setStatus(`Error: ${error}`);
    }
  };

  return (
    <motion.div
      key="diablo-panel"
      variants={pageVariants}
      initial="initial"
      animate="animate"
      exit="exit"
      transition={{ duration: 0.4, ease: "easeOut" }}
      className="w-full max-w-5xl"
    >
      <button
        onClick={onBack}  // ← usa la prop en vez de setView directamente
        className="mb-8 text-red-600 hover:text-red-400 text-xs font-mono flex items-center gap-2 group transition-all"
      >
        <span className="group-hover:-translate-x-1 transition-transform">←</span> BACK_TO_VAULT
      </button>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-1 space-y-6">
          <div className="gamer-card diablo-glow p-1">
            <div className="bg-gradient-to-b from-[#2a0a0a]/80 to-black/90 p-6 rounded-lg border border-red-900/40 backdrop-blur-sm">
              <div className="flex justify-between items-start mb-6 border-b border-red-900/30 pb-4">
                <span className="text-[10px] text-red-700 font-mono tracking-widest">EXTRACTION_INTERFACE</span>
                <div className="w-2 h-2 bg-red-600 rounded-full shadow-[0_0_10px_rgba(255,0,0,0.8)] animate-pulse"></div>
              </div>
              <h3 className="text-red-500 font-serif italic text-xl mb-4 tracking-tight">Esencia de Santuario</h3>
              <div className="space-y-4">
                <div>
                  <label className="text-[9px] text-gray-500 block mb-2 uppercase tracking-[0.2em] font-mono">Source_Maxroll_URL</label>
                  <input
                    type="text"
                    value={url}
                    onChange={(e) => setUrl(e.target.value)}
                    placeholder="https://maxroll.gg/d4/planner/..."
                    className="w-full bg-[#0a0a0a] border border-red-900/20 rounded p-3 text-sm text-gray-300 focus:outline-none focus:border-red-600/50 transition-colors font-mono tracking-tighter"
                  />
                </div>
                <button
                  onClick={handleSync}
                  disabled={!cacheReady}
                  className={`w-full border py-3 rounded-lg font-black text-xs transition-all uppercase tracking-[0.2em] active:scale-95
                    ${cacheReady
                      ? "bg-gradient-to-r from-red-900/40 to-red-900/10 hover:from-red-800/50 border-red-600/50 text-red-400 shadow-[inset_0_0_10px_rgba(139,0,0,0.2)]"
                      : "border-gray-800 text-gray-700 cursor-not-allowed"
                    }`}
                >
                  {cacheReady ? "SYNC_VAULT" : "INITIALIZING..."}
                </button>
              </div>
            </div>
          </div>

          <div className="bg-black/60 border border-gray-800 p-6 rounded-xl font-mono text-[9px] text-green-500/70 space-y-1 shadow-[inset_0_0_15px_rgba(0,100,0,0.1)]">
            <h4 className="text-xs text-gray-600 uppercase mb-3 tracking-widest">Core_Log // [STABLE]</h4>
            <p>{">"} Status: {status}</p>
            <p className="animate-pulse">{">"} _</p>
          </div>
        </div>

        <div className="lg:col-span-2 bg-[#0a0a0a]/80 border border-red-900/20 rounded-xl p-8 relative overflow-hidden backdrop-blur-sm">
          <div className="absolute -top-10 -right-10 p-4 opacity-[0.03]">
            <h1 className="text-[180px] font-serif italic text-red-600 tracking-tighter">D4</h1>
          </div>
          <div className="relative z-10">
            <div className="border-b border-red-900/30 pb-4 mb-6 flex items-center justify-between">
              <div className="flex items-center gap-4">
                <div className="h-8 w-1 bg-red-600 rounded"></div>
                <h2 className="text-3xl font-serif italic text-gray-200 tracking-tight">
                  {build ? build.name : "Previsualización Táctica"}
                </h2>
              </div>
            </div>

            <div className="grid grid-cols-2 sm:grid-cols-4 gap-4">
              {(build ? build.items : [...Array(8)]).map((item: any, i: number) => (
                <div key={i} className="aspect-square bg-red-900/5 border border-red-900/10 rounded flex flex-col items-center justify-center p-2 text-center group hover:bg-red-900/10 hover:border-red-600/30 transition-all shadow-lg border-dashed">
                  <div className="text-[8px] text-red-900 font-mono uppercase mb-2">
                    {build ? item.slot : `SLOT_${i+1}`}
                  </div>
                  <div className={`text-[10px] font-bold leading-tight uppercase tracking-tighter ${build && item.is_unique ? "text-orange-400" : "text-gray-400"}`}>
                    {build ? item.display_name : "EMPTY"}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </motion.div>
  );
};

// ── App ──────────────────────────────────────────────────────────────
function App() {
  const [view, setView] = useState("home");

  return (
    <main className="h-screen w-screen bg-[radial-gradient(circle_at_center,_var(--tw-gradient-stops))] from-[#1a0505] via-[#050505] to-black text-gray-100 flex flex-col items-center justify-center p-6 font-sans overflow-hidden">
      <AnimatePresence mode="wait">
        {view === "home" ? (
          <motion.div
            key="home-screen"
            variants={pageVariants}
            initial="initial"
            animate="animate"
            exit="exit"
            transition={{ duration: 0.4 }}
            className="flex flex-col items-center w-full"
          >
            <header className="mb-16 text-center">
              <div className="flex flex-col items-center justify-center gap-0 mb-2">
                <div className="flex items-center justify-center gap-2 mb-2">
                  <div className="h-[1px] w-16 bg-gradient-to-r from-transparent to-gray-800"></div>
                  <span className="text-[10px] tracking-[0.5em] text-gray-600 uppercase font-bold">Santuario // Legacy</span>
                  <div className="h-[1px] w-16 bg-gradient-to-l from-transparent to-gray-800"></div>
                </div>
                <h1 className="text-7xl font-black italic tracking-tighter uppercase text-transparent bg-clip-text bg-gradient-to-b from-white via-gray-300 to-gray-600 leading-none">
                  THE VAULT
                </h1>
                <div className="h-[1px] w-full max-w-xs bg-gradient-to-r from-transparent via-red-800/50 to-transparent mt-2"></div>
              </div>
              <p className="text-[9px] tracking-[0.3em] text-red-600/70 font-mono uppercase mt-2">
                Diego's Tactical Optimization Suite // [Deployed]
              </p>
            </header>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-8 w-full max-w-4xl px-4">
              <button onClick={() => setView("diablo")} className="gamer-card diablo-glow group p-1 text-left">
                <div className="bg-gradient-to-b from-[#2a0a0a]/80 to-black/90 p-8 rounded-lg h-full border border-red-900/40 backdrop-blur-sm">
                  <div className="flex justify-between items-start mb-6 text-red-700 font-mono text-[10px] tracking-widest">
                    <span>SANTUARIO_DATA</span>
                    <div className="w-2 h-2 bg-red-600 rounded-full shadow-[0_0_10px_red] animate-pulse"></div>
                  </div>
                  <h2 className="text-4xl font-serif italic text-red-600 mb-2 tracking-tight">DIABLO IV</h2>
                  <p className="text-sm text-gray-400 italic opacity-80">Optimizador de builds y extracción de datos.</p>
                </div>
              </button>

              <button className="gamer-card warframe-glow group p-1 text-left">
                <div className="bg-gradient-to-b from-[#0a1a2a]/80 to-black/90 p-8 rounded-lg h-full border border-blue-900/40 backdrop-blur-sm">
                  <div className="flex justify-between items-start mb-6 text-blue-500 font-mono text-[10px] tracking-widest">
                    <span>ORBITER_LINK</span>
                    <div className="w-2 h-2 bg-blue-500 rounded-full shadow-[0_0_10px_cyan]"></div>
                  </div>
                  <h2 className="text-4xl font-black tracking-tighter text-blue-500 mb-2 italic">WARFRAME</h2>
                  <p className="text-sm text-gray-400 font-light opacity-80">Calculadora de mods y rutas de farmeo.</p>
                </div>
              </button>
            </div>
          </motion.div>
        ) : (
          <DiabloPanel onBack={() => setView("home")} />
        )}
      </AnimatePresence>

      <footer className="absolute bottom-6 flex gap-10 text-gray-700 text-[9px] font-mono tracking-tighter uppercase border-t border-gray-900 pt-3 px-6 shadow-inner">
        <span>Core_AMD_R5_5600G</span>
        <span>GPU_RADEON_RX6600XT</span>
        <span>REFRESH_RATE_200HZ</span>
        <span className="text-green-800 animate-pulse">[STATUS_OK]</span>
      </footer>
    </main>
  );
}

export default App;