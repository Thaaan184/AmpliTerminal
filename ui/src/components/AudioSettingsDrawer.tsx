import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { useAppStore } from "../state/appStore";
import type { AudioMode, BusId, SafetyRing } from "../bridge/types";

export function AudioSettingsDrawer() {
  const activeDrawer = useAppStore((s) => s.activeDrawer);
  const engine = useAppStore((s) => s.engine);
  const devices = useAppStore((s) => s.devices);
  const setDrawer = useAppStore((s) => s.setDrawer);
  const applyAudioConfig = useAppStore((s) => s.applyAudioConfig);
  const resetCounters = useAppStore((s) => s.resetCounters);

  const [mode, setMode] = useState<AudioMode>("MultiAppShared");
  const [safetyRing, setSafetyRing] = useState<SafetyRing>("Safe");
  const [busA, setBusA] = useState<string>("");
  const [busB, setBusB] = useState<string>("");
  const [guitar, setGuitar] = useState<string>("");
  const [mic, setMic] = useState<string>("");
  const [recDir, setRecDir] = useState<string>("");
  const [recBus, setRecBus] = useState<BusId>("BusA");

  useEffect(() => {
    if (!engine) return;
    setMode(engine.mode);
    setSafetyRing(engine.safety_ring);
    setBusA(engine.bus_a_device_id ?? devices.render[0]?.id ?? "");
    setBusB(engine.bus_b_device_id ?? "");
    setGuitar(engine.guitar_device_id ?? devices.capture[0]?.id ?? "");
    setMic(engine.mic_device_id ?? "");
  }, [engine, devices, activeDrawer]);

  const isOpen = activeDrawer === "settings";

  const handleApply = async () => {
    if (!engine) return;
    await applyAudioConfig({
      mode,
      safety_ring: safetyRing,
      bus_a_device_id: busA || null,
      bus_b_device_id: busB || null,
      guitar_device_id: guitar || null,
      mic_device_id: mic || null,
      dynamic_lines: engine.mixer_strips.map((s) => ({
        kind: s.kind,
        device_id: s.device_id,
        label: s.label,
      })),
      recording_dir: recDir,
      recording_bus: recBus,
      direct_monitor_hint_dismissed: engine.direct_monitor_hint_dismissed,
    });
    setDrawer("none");
  };

  return (
    <AnimatePresence initial={false}>
      {isOpen && engine && (
        <div className="fixed inset-0 z-40 flex justify-end bg-black/50">
          <div className="flex-1" onClick={() => setDrawer("none")} />
          <motion.aside
            role="dialog"
            aria-label="Audio Kernel Settings"
            data-testid="audio-settings-drawer"
            initial={{ x: 400, opacity: 0 }}
            animate={{ x: 0, opacity: 1 }}
            exit={{ x: 400, opacity: 0 }}
            transition={{ type: "spring", visualDuration: 0.22, bounce: 0 }}
            className="w-full max-w-[420px] h-full bg-surface border-l border-border-strong p-4 flex flex-col gap-4 overflow-y-auto"
          >
            <div className="flex items-center justify-between border-b border-border pb-2.5">
              <h2 className="text-[15px] font-semibold text-ink m-0">Audio Settings</h2>
              <button
                type="button"
                data-testid="close-settings-drawer"
                onClick={() => setDrawer("none")}
                className="px-2.5 py-1 text-[12px] rounded border border-border bg-elevated text-ink-muted hover:text-ink"
              >
                Close
              </button>
            </div>

            {/* Audio Mode */}
            <div className="flex flex-col gap-1.5">
              <span className="text-[11px] font-semibold text-ink-muted">Audio Mode</span>
              <div className="grid grid-cols-2 gap-1.5">
                <button
                  type="button"
                  aria-pressed={mode === "MultiAppShared"}
                  onClick={() => setMode("MultiAppShared")}
                  className={`px-2.5 py-2 text-[12px] rounded border text-left ${
                    mode === "MultiAppShared"
                      ? "bg-primary/15 border-primary text-ink font-semibold"
                      : "bg-elevated border-border text-ink-muted"
                  }`}
                >
                  Multi-App Shared
                </button>
                <button
                  type="button"
                  aria-pressed={mode === "WasapiExclusive"}
                  onClick={() => setMode("WasapiExclusive")}
                  className={`px-2.5 py-2 text-[12px] rounded border text-left ${
                    mode === "WasapiExclusive"
                      ? "bg-primary/15 border-primary text-ink font-semibold"
                      : "bg-elevated border-border text-ink-muted"
                  }`}
                >
                  WASAPI Exclusive
                </button>
              </div>
              <p className="text-[11px] text-ink-subtle m-0">
                {mode === "WasapiExclusive"
                  ? "Mengunci Bus A (Speakers) & Line In eksklusif (~9-10.5 ms RTL) sementara USB Mic & Bus B tetap aktif via Shared ASRC. Loopback sistem otomatis jeda."
                  : "Berbagi endpoint Speakers dengan YouTube, Discord, dan OBS. Driver OEM Realtek dapat menambah lonjakan RTL; gunakan Bus B ke Voicemeeter VAIO untuk streaming bersih."}
              </p>
            </div>

            {/* Safety Ring */}
            <div className="flex flex-col gap-1.5">
              <span className="text-[11px] font-semibold text-ink-muted">ASRC Safety Ring</span>
              <div className="grid grid-cols-2 gap-1.5">
                <button
                  type="button"
                  aria-pressed={safetyRing === "Tight"}
                  onClick={() => setSafetyRing("Tight")}
                  className={`px-2.5 py-1.5 text-[12px] rounded border ${
                    safetyRing === "Tight"
                      ? "bg-primary/15 border-primary text-ink font-semibold"
                      : "bg-elevated border-border text-ink-muted"
                  }`}
                >
                  Tight (0.5x)
                </button>
                <button
                  type="button"
                  aria-pressed={safetyRing === "Safe"}
                  onClick={() => setSafetyRing("Safe")}
                  className={`px-2.5 py-1.5 text-[12px] rounded border ${
                    safetyRing === "Safe"
                      ? "bg-primary/15 border-primary text-ink font-semibold"
                      : "bg-elevated border-border text-ink-muted"
                  }`}
                >
                  Safe (1.0x)
                </button>
              </div>
            </div>

            {/* Endpoints */}
            <div className="flex flex-col gap-2.5">
              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                Bus A Output (Master Clock Speakers)
                <select
                  value={busA}
                  onChange={(e) => setBusA(e.target.value)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                >
                  {devices.render.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.name}
                    </option>
                  ))}
                </select>
              </label>

              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                Bus B Output (Aux / Voicemeeter VAIO / VB-Cable)
                <select
                  value={busB}
                  onChange={(e) => setBusB(e.target.value)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                >
                  <option value="">Disabled</option>
                  {devices.render
                    .filter((d) => d.id !== busA)
                    .map((d) => (
                      <option key={d.id} value={d.id}>
                        {d.name}
                      </option>
                    ))}
                </select>
              </label>

              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                CH 1 Guitar Input (Realtek Line In)
                <select
                  value={guitar}
                  onChange={(e) => setGuitar(e.target.value)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                >
                  {devices.capture.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.name}
                    </option>
                  ))}
                </select>
              </label>

              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                CH 2 Mic Input (USB / Headset Mic)
                <select
                  value={mic}
                  onChange={(e) => setMic(e.target.value)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                >
                  <option value="">None</option>
                  {devices.capture.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.name}
                    </option>
                  ))}
                </select>
              </label>
            </div>

            {/* Recording Settings */}
            <div className="flex flex-col gap-2 border-t border-border pt-3">
              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                WAV Recording Folder (kosongkan untuk default Documents)
                <input
                  type="text"
                  placeholder="Default Documents\AmpliTerminal\Recordings"
                  value={recDir}
                  onChange={(e) => setRecDir(e.target.value)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                />
              </label>

              <label className="flex flex-col gap-1 text-[11px] text-ink-muted">
                Recording Bus Source
                <select
                  value={recBus}
                  onChange={(e) => setRecBus(e.target.value as BusId)}
                  className="px-2 py-1.5 text-[12px] rounded bg-elevated border border-border text-ink"
                >
                  <option value="BusA">Bus A (Speakers Mix)</option>
                  <option value="BusB">Bus B (Stream Mix)</option>
                </select>
              </label>
            </div>

            {/* Realtek Direct Monitor Guide & Counters */}
            <div className="p-2.5 rounded bg-elevated border border-border text-[11px] text-ink-muted flex flex-col gap-1.5">
              <strong className="text-ink">Realtek Direct Monitor Check</strong>
              <span>
                Buka Windows Sound -&gt; Recording -&gt; Line In -&gt; Properties -&gt; matikan{" "}
                <span className="font-mono">Listen to this device</span> dan mute playback{" "}
                <span className="font-mono">Line In</span> di Realtek Audio Console.
              </span>
            </div>

            <div className="flex items-center justify-between gap-2 pt-2 border-t border-border">
              <button
                type="button"
                onClick={() => void resetCounters()}
                className="px-3 py-1.5 text-[12px] rounded border border-border bg-elevated text-ink-muted hover:text-ink"
              >
                Reset XRuns
              </button>
              <button
                type="button"
                data-testid="apply-audio-config-btn"
                onClick={() => void handleApply()}
                className="px-4 py-1.5 text-[12px] font-semibold rounded bg-primary text-on-primary hover:bg-primary-hover"
              >
                Apply &amp; Restart
              </button>
            </div>
          </motion.aside>
        </div>
      )}
    </AnimatePresence>
  );
}
