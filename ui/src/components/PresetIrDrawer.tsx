import { useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { useAppStore } from "../state/appStore";

export function PresetIrDrawer() {
  const activeDrawer = useAppStore((s) => s.activeDrawer);
  const presets = useAppStore((s) => s.presets);
  const activePresetId = useAppStore((s) => s.activePresetId);
  const rig = useAppStore((s) => s.rig);

  const setDrawer = useAppStore((s) => s.setDrawer);
  const loadPreset = useAppStore((s) => s.loadPreset);
  const savePreset = useAppStore((s) => s.savePreset);
  const deletePreset = useAppStore((s) => s.deletePreset);
  const loadCabIr = useAppStore((s) => s.loadCabIr);

  const [presetName, setPresetName] = useState("");
  const [customIrPath, setCustomIrPath] = useState("");

  const isOpen = activeDrawer === "presets";

  return (
    <AnimatePresence initial={false}>
      {isOpen && (
        <div className="fixed inset-0 z-40 flex justify-end bg-black/50">
          <div className="flex-1" onClick={() => setDrawer("none")} />
          <motion.aside
            role="dialog"
            aria-label="Presets and Cabinet IR Browser"
            data-testid="preset-ir-drawer"
            initial={{ x: 360, opacity: 0 }}
            animate={{ x: 0, opacity: 1 }}
            exit={{ x: 360, opacity: 0 }}
            transition={{ type: "spring", visualDuration: 0.22, bounce: 0 }}
            className="w-full max-w-[380px] h-full bg-surface border-l border-border-strong p-4 flex flex-col gap-4 overflow-y-auto"
          >
            <div className="flex items-center justify-between border-b border-border pb-2.5">
              <h2 className="text-[15px] font-semibold text-ink m-0">Presets &amp; Cab IR</h2>
              <button
                type="button"
                data-testid="close-preset-drawer"
                onClick={() => setDrawer("none")}
                className="px-2.5 py-1 text-[12px] rounded border border-border bg-elevated text-ink-muted hover:text-ink"
              >
                Close
              </button>
            </div>

            {/* Save Current Rig */}
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (!presetName.trim()) return;
                void savePreset(presetName.trim());
                setPresetName("");
              }}
              className="flex flex-col gap-1.5"
            >
              <label htmlFor="preset-name-input" className="text-[11px] font-semibold text-ink-muted">
                Save Current Rig
              </label>
              <div className="flex gap-1.5">
                <input
                  id="preset-name-input"
                  type="text"
                  placeholder="Preset name..."
                  value={presetName}
                  onChange={(e) => setPresetName(e.target.value)}
                  className="flex-1 px-2.5 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                />
                <button
                  type="submit"
                  className="px-3 py-1.5 text-[12px] font-semibold rounded bg-primary text-on-primary hover:bg-primary-hover"
                >
                  Save
                </button>
              </div>
            </form>

            {/* Preset List */}
            <div className="flex flex-col gap-1.5">
              <span className="text-[11px] font-semibold text-ink-muted">
                Rig Presets (Shortcuts 1-5)
              </span>
              {presets.length === 0 ? (
                <p className="text-[12px] text-ink-subtle">No presets available.</p>
              ) : (
                <ul className="list-none m-0 p-0 flex flex-col gap-1">
                  {presets.map((p, idx) => {
                    const active = p.id === activePresetId;
                    return (
                      <li
                        key={p.id}
                        className={`flex items-center justify-between gap-2 px-2.5 py-2 rounded border ${
                          active
                            ? "bg-primary/10 border-primary"
                            : "bg-elevated border-border hover:border-border-strong"
                        }`}
                      >
                        <button
                          type="button"
                          onClick={() => void loadPreset(p.id)}
                          className="flex-1 text-left flex items-center justify-between gap-2 bg-transparent border-0 p-0 text-ink"
                        >
                          <span className="text-[12px] font-medium">
                            {idx < 5 ? `[${idx + 1}] ` : ""}
                            {p.name}
                          </span>
                          <span className="text-[10px] font-mono text-ink-subtle">
                            {p.factory ? "FACTORY" : "USER"}
                          </span>
                        </button>
                        {!p.factory && (
                          <button
                            type="button"
                            onClick={() => void deletePreset(p.id)}
                            className="px-1.5 py-0.5 text-[11px] rounded border border-border text-ink-muted hover:text-signal-clip"
                          >
                            Del
                          </button>
                        )}
                      </li>
                    );
                  })}
                </ul>
              )}
            </div>

            {/* Custom WAV IR Loader */}
            <div className="flex flex-col gap-1.5 border-t border-border pt-3">
              <span className="text-[11px] font-semibold text-ink-muted">
                Custom Cabinet Impulse Response (.wav)
              </span>
              <div className="text-[11px] font-mono text-ink-subtle truncate">
                Active: {rig.cab_ir_id}
              </div>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  aria-label="Custom Cab IR WAV Path"
                  placeholder="C:\IRs\my_cab.wav"
                  value={customIrPath}
                  onChange={(e) => setCustomIrPath(e.target.value)}
                  className="flex-1 px-2.5 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                />
                <button
                  type="button"
                  onClick={() => {
                    if (customIrPath.trim()) void loadCabIr("CustomWav", customIrPath.trim());
                  }}
                  className="px-3 py-1.5 text-[12px] font-medium rounded border border-border-strong bg-elevated text-ink hover:border-primary"
                >
                  Load IR
                </button>
              </div>
            </div>
          </motion.aside>
        </div>
      )}
    </AnimatePresence>
  );
}
