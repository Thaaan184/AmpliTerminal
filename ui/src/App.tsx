import { useEffect } from "react";
import { useAppStore } from "./state/appStore";
import { useHotkeys } from "./hooks/useHotkeys";
import { TopTelemetryBar } from "./components/TopTelemetryBar";
import { SignalChainDeck } from "./components/SignalChainDeck";
import { MixerDeck } from "./components/MixerDeck";
import { PresetIrDrawer } from "./components/PresetIrDrawer";
import { AudioSettingsDrawer } from "./components/AudioSettingsDrawer";

export function App() {
  const initialized = useAppStore((s) => s.initialized);
  const engine = useAppStore((s) => s.engine);
  const statusError = useAppStore((s) => s.statusError);
  const narrowDeck = useAppStore((s) => s.narrowDeck);
  const init = useAppStore((s) => s.init);
  const setNarrowDeck = useAppStore((s) => s.setNarrowDeck);
  const togglePower = useAppStore((s) => s.togglePower);

  useEffect(() => {
    void init();
  }, [init]);

  useHotkeys();

  return (
    <div className="min-h-screen flex flex-col bg-canvas text-ink">
      <TopTelemetryBar />

      <main className="flex-1 flex flex-col gap-3 p-3 min-w-0">
        {statusError && (
          <div
            role="alert"
            className="px-3 py-2 rounded border border-signal-clip/50 bg-signal-clip-bg text-signal-clip text-[12px]"
          >
            {statusError}
          </div>
        )}

        {engine?.fault && (
          <div
            role="alert"
            data-testid="engine-fault-banner"
            className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded border border-signal-clip/50 bg-signal-clip-bg text-[12px]"
          >
            <div className="text-ink">
              <strong className="text-signal-clip">{engine.fault.code}:</strong>{" "}
              {engine.fault.message}
            </div>
            {engine.fault.recoverable && (
              <button
                type="button"
                onClick={() => void togglePower()}
                className="px-2.5 py-1 text-[11px] font-semibold rounded bg-primary text-on-primary"
              >
                Retry Start
              </button>
            )}
          </div>
        )}

        {!initialized ? (
          <div className="flex-1 flex items-center justify-center text-ink-muted text-[13px]">
            Initializing audio workspace...
          </div>
        ) : (
          <>
            {/* Narrow viewport (<1024px) deck switcher */}
            <div className="flex lg:hidden items-center gap-1.5" role="tablist" aria-label="Workspace Deck">
              <button
                type="button"
                role="tab"
                aria-selected={narrowDeck === "rig"}
                onClick={() => setNarrowDeck("rig")}
                className={`flex-1 py-1.5 text-[12px] font-semibold rounded border ${
                  narrowDeck === "rig"
                    ? "bg-primary text-on-primary border-primary"
                    : "bg-elevated border-border text-ink-muted"
                }`}
              >
                Signal Chain
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={narrowDeck === "mixer"}
                onClick={() => setNarrowDeck("mixer")}
                className={`flex-1 py-1.5 text-[12px] font-semibold rounded border ${
                  narrowDeck === "mixer"
                    ? "bg-primary text-on-primary border-primary"
                    : "bg-elevated border-border text-ink-muted"
                }`}
              >
                Mixer
              </button>
            </div>

            <div className={narrowDeck === "rig" ? "block" : "hidden lg:block"}>
              <SignalChainDeck />
            </div>

            <div className={narrowDeck === "mixer" ? "flex-1 flex" : "hidden lg:flex lg:flex-1"}>
              <MixerDeck />
            </div>
          </>
        )}
      </main>

      <PresetIrDrawer />
      <AudioSettingsDrawer />
    </div>
  );
}

export default App;
