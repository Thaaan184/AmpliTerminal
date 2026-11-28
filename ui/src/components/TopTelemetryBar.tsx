import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { LayoutGroup, motion } from "motion/react";
import type { AudioMode } from "../bridge/types";
import { useAppStore } from "../state/appStore";
import { telemetryStore } from "../state/telemetryStore";

export function TopTelemetryBar() {
  const engine = useAppStore((s) => s.engine);
  const presets = useAppStore((s) => s.presets);
  const activePresetId = useAppStore((s) => s.activePresetId);
  const tunerOpen = useAppStore((s) => s.tunerOpen);
  const activeDrawer = useAppStore((s) => s.activeDrawer);
  const togglePower = useAppStore((s) => s.togglePower);
  const applyAudioConfig = useAppStore((s) => s.applyAudioConfig);
  const toggleRecord = useAppStore((s) => s.toggleRecord);
  const resetCounters = useAppStore((s) => s.resetCounters);
  const setTunerOpen = useAppStore((s) => s.setTunerOpen);
  const setDrawer = useAppStore((s) => s.setDrawer);

  const [showTooltip, setShowTooltip] = useState(false);
  const modeWrapRef = useRef<HTMLDivElement | null>(null);
  const [tooltipPos, setTooltipPos] = useState<{ top: number; left: number }>({ top: 52, left: 320 });

  const rtlRef = useRef<HTMLSpanElement | null>(null);
  const cpuRef = useRef<HTMLSpanElement | null>(null);
  const xrunRef = useRef<HTMLSpanElement | null>(null);

  useEffect(() => {
    const unreg = telemetryStore.registerDomHook((pkt) => {
      const running = pkt.header.engineStatus === 1;
      if (rtlRef.current) {
        rtlRef.current.textContent = running ? `${pkt.header.estimatedRtlMs.toFixed(1)} ms` : "--";
      }
      if (cpuRef.current) {
        cpuRef.current.textContent = running ? `${pkt.header.cpuDspPct.toFixed(1)}%` : "--";
      }
      if (xrunRef.current) {
        xrunRef.current.textContent = `XRun ${pkt.header.xrunCount}`;
      }
    });
    return unreg;
  }, []);

  const isRunning = engine?.status === "Running";
  const isFault = engine?.status === "Fault";
  const mode: AudioMode = engine?.mode ?? "WasapiExclusive";
  const activePresetName = presets.find((p) => p.id === activePresetId)?.name ?? "Preset";

  const switchMode = async (nextMode: AudioMode) => {
    if (!engine || engine.mode === nextMode) return;
    await applyAudioConfig({
      mode: nextMode,
      safety_ring: engine.safety_ring,
      bus_a_device_id: engine.bus_a_device_id,
      bus_b_device_id: engine.bus_b_device_id,
      guitar_device_id: engine.guitar_device_id,
      mic_device_id: engine.mic_device_id,
      dynamic_lines: engine.mixer_strips.map((s) => ({
        kind: s.kind,
        device_id: s.device_id,
        label: s.label,
      })),
      recording_dir: "",
      recording_bus: "BusA",
      direct_monitor_hint_dismissed: engine.direct_monitor_hint_dismissed,
    });
  };

  const openTooltip = () => {
    if (modeWrapRef.current) {
      const rect = modeWrapRef.current.getBoundingClientRect();
      setTooltipPos({ top: rect.bottom + 8, left: Math.max(12, rect.left) });
    }
    setShowTooltip(true);
  };

  return (
    <header className="flex min-h-12 shrink-0 flex-wrap items-center justify-between gap-2 whitespace-nowrap border-b border-[var(--color-border)] bg-[var(--color-elevated)] px-4 py-1.5">
      {/* Left: Brand, Engine Power, Presets, Tuner */}
      <div className="flex items-center gap-2.5">
        <span className="font-semibold tracking-tight text-[var(--color-ink)]">AmpliTerminal</span>

        <button
          type="button"
          data-testid="engine-power-btn"
          onClick={() => void togglePower()}
          aria-pressed={isRunning}
          className={`rounded-[6px] border px-2.5 py-1 font-mono text-[11px] font-semibold transition-colors ${
            isRunning
              ? "border-[var(--color-signal-ok)] bg-[var(--color-signal-ok-bg)] text-[var(--color-signal-ok)]"
              : isFault
                ? "border-[var(--color-signal-clip)] bg-[var(--color-signal-clip-bg)] text-[var(--color-signal-clip)]"
                : "border-[var(--color-border-strong)] bg-[var(--color-action)] text-[var(--color-on-action)] hover:bg-[var(--color-action-hover)]"
          }`}
        >
          {isRunning ? "STOP AUDIO" : "START AUDIO"}
        </button>

        <span
          data-testid="engine-status-badge"
          className={`rounded-full px-2.5 py-0.5 font-mono text-[11px] font-medium ${
            isRunning && mode === "WasapiExclusive"
              ? "bg-[var(--color-signal-ok-bg)] text-[var(--color-signal-ok)]"
              : isRunning
                ? "bg-[var(--color-signal-warn-bg)] text-[var(--color-primary)]"
                : isFault
                  ? "bg-[var(--color-signal-clip-bg)] text-[var(--color-signal-clip)]"
                  : "bg-[var(--color-recessed)] text-[var(--color-ink-muted)]"
          }`}
        >
          {isRunning ? (mode === "WasapiExclusive" ? "EXCL" : "SHARED") : isFault ? "FAULT" : "IDLE"}
        </span>

        <button
          type="button"
          data-testid="open-preset-drawer"
          onClick={() => setDrawer(activeDrawer === "presets" ? "none" : "presets")}
          className="rounded-[6px] border border-[var(--color-border)] bg-[var(--color-surface)] px-2.5 py-1 text-[12px] font-medium text-[var(--color-ink)] hover:border-[var(--color-border-strong)]"
        >
          {activePresetName}
        </button>

        <button
          type="button"
          data-testid="tuner-toggle-btn"
          aria-pressed={tunerOpen}
          onClick={() => setTunerOpen(!tunerOpen)}
          className={`rounded-[6px] border px-2 py-1 font-mono text-[11px] font-medium ${
            tunerOpen
              ? "border-[var(--color-primary)] bg-[var(--color-signal-warn-bg)] text-[var(--color-primary)]"
              : "border-[var(--color-border)] bg-[var(--color-surface)] text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]"
          }`}
        >
          TUNER (T)
        </button>
      </div>

      {/* Center: Mode Switcher + Honest Telemetry */}
      <div className="hidden md:flex items-center gap-3">
        <div
          ref={modeWrapRef}
          data-testid="audio-mode-switch"
          onMouseEnter={openTooltip}
          onMouseLeave={() => setShowTooltip(false)}
          onFocus={openTooltip}
          onBlur={() => setShowTooltip(false)}
          className="relative flex items-center rounded-[10px] border border-[var(--color-border)] bg-[var(--color-recessed)] p-0.5"
        >
          <LayoutGroup id="audio-mode-group">
            {(["WasapiExclusive", "MultiAppShared"] as const).map((m) => {
              const active = mode === m;
              return (
                <button
                  key={m}
                  type="button"
                  onClick={() => void switchMode(m)}
                  className={`relative z-10 rounded-[6px] px-2.5 py-1 text-[11px] font-medium transition-colors ${
                    active ? "text-[var(--color-ink)]" : "text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]"
                  }`}
                >
                  {active && (
                    <motion.div
                      layoutId="audio-mode-pill"
                      transition={{ type: "spring", visualDuration: 0.18, bounce: 0.08 }}
                      className="absolute inset-0 -z-10 rounded-[6px] border border-[var(--color-border-strong)] bg-[var(--color-elevated)]"
                    />
                  )}
                  {m === "WasapiExclusive" ? "WASAPI Exclusive" : "Multi-App"}
                </button>
              );
            })}
          </LayoutGroup>
        </div>

        <div className="flex items-center gap-2 font-mono text-[11px] text-[var(--color-ink-muted)] tabular-nums">
          <span data-testid="master-clock-readout" className="rounded bg-[var(--color-surface)] px-1.5 py-0.5 border border-[var(--color-border)]">
            CLK: {isRunning ? engine?.master_clock_label : "--"}
          </span>
          <span>
            {isRunning ? `${(engine.sample_rate / 1000).toFixed(0)}k / ${engine.buffer_frames}f` : "--"}
          </span>
          <span ref={rtlRef} data-testid="rtl-readout" className="text-[var(--color-ink)]">
            {isRunning ? `${engine.estimated_rtl_ms.toFixed(1)} ms` : "--"}
          </span>
          <span ref={cpuRef} className="text-[var(--color-ink-subtle)]">
            --
          </span>
          <button
            type="button"
            onClick={() => void resetCounters()}
            title="Reset XRun / Clip counter"
            className="rounded bg-[var(--color-surface)] px-1.5 py-0.5 border border-[var(--color-border)] hover:border-[var(--color-border-strong)]"
          >
            <span ref={xrunRef}>XRun 0</span>
          </button>
        </div>
      </div>

      {/* Right: Bus A/B status, REC WAV, Settings */}
      <div className="flex items-center gap-2">
        <span className="hidden lg:inline-flex items-center gap-1 font-mono text-[10px] text-[var(--color-ink-muted)]">
          <span>BUS A:</span>
          <span className={isRunning ? "text-[var(--color-signal-ok)]" : "text-[var(--color-ink-subtle)]"}>
            {isRunning ? "ON" : "OFF"}
          </span>
          <span className="ml-1">BUS B:</span>
          <span className={engine?.bus_b_active && isRunning ? "text-[var(--color-signal-ok)]" : "text-[var(--color-ink-subtle)]"}>
            {engine?.bus_b_active && isRunning ? "ON" : "OFF"}
          </span>
        </span>

        <button
          type="button"
          data-testid="rec-wav-btn"
          aria-pressed={Boolean(engine?.recording_active)}
          onClick={() => void toggleRecord()}
          disabled={!isRunning}
          className={`rounded-[6px] border px-2.5 py-1 font-mono text-[11px] font-semibold ${
            engine?.recording_active
              ? "border-[var(--color-signal-clip)] bg-[var(--color-signal-clip-bg)] text-[var(--color-signal-clip)]"
              : "border-[var(--color-border)] bg-[var(--color-surface)] text-[var(--color-ink)] hover:border-[var(--color-border-strong)] disabled:opacity-45"
          }`}
        >
          {engine?.recording_active ? "STOP REC" : "REC WAV (R)"}
        </button>

        <button
          type="button"
          data-testid="open-settings-drawer"
          onClick={() => setDrawer(activeDrawer === "settings" ? "none" : "settings")}
          className="rounded-[6px] border border-[var(--color-border)] bg-[var(--color-surface)] px-2.5 py-1 text-[12px] font-medium text-[var(--color-ink)] hover:border-[var(--color-border-strong)]"
        >
          Audio
        </button>
      </div>

      {showTooltip &&
        createPortal(
          <div
            role="tooltip"
            style={{ top: tooltipPos.top, left: tooltipPos.left }}
            className="fixed z-50 w-96 rounded-[10px] border border-[var(--color-border-strong)] bg-[var(--color-surface)] p-3 text-[12px] text-[var(--color-ink)] shadow-2xl"
          >
            <p className="font-semibold text-[var(--color-primary)] mb-1">
              {mode === "WasapiExclusive" ? "WASAPI Exclusive (Hybrid Mode)" : "Multi-App Shared Mode"}
            </p>
            <p className="text-[var(--color-ink-muted)] leading-relaxed">
              WASAPI Exclusive locks Bus A Speakers and Realtek Line In for ~9.0 ms honest RTL (144f @ 48 kHz). External apps cannot play to Bus A while locked (use Backing Track Player), while USB Mic and Bus B (Voicemeeter VAIO) remain active in Shared Low-Latency. Multi-App unlocks concurrent Windows audio, but OEM Realtek drivers lock Shared buffers to 480f (~25 to 35 ms RTL) unless switched to Microsoft inbox hdaudio.sys or a virtual bus.
            </p>
          </div>,
          document.body
        )}
    </header>
  );
}
