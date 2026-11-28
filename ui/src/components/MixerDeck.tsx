import { useState } from "react";
import { useAppStore } from "../state/appStore";
import type { DynamicLineKind, StripId, StripRouting } from "../bridge/types";
import { ChannelFader } from "./ChannelFader";
import { CanvasMeter } from "./CanvasMeter";
import { RotaryKnob } from "./RotaryKnob";

interface StripButtonsProps {
  routing: StripRouting;
  onChange: (next: StripRouting) => void;
}

function StripButtons({ routing, onChange }: StripButtonsProps) {
  return (
    <div className="flex flex-col gap-1 w-full">
      <div className="grid grid-cols-2 gap-1">
        <button
          type="button"
          aria-pressed={routing.mute}
          onClick={() => onChange({ ...routing, mute: !routing.mute })}
          className={`px-1 py-0.5 text-[10px] font-mono rounded border ${
            routing.mute
              ? "bg-signal-clip-bg border-signal-clip text-signal-clip font-semibold"
              : "bg-recessed border-border text-ink-muted hover:text-ink"
          }`}
        >
          M
        </button>
        <button
          type="button"
          aria-pressed={routing.solo}
          onClick={() => onChange({ ...routing, solo: !routing.solo })}
          className={`px-1 py-0.5 text-[10px] font-mono rounded border ${
            routing.solo
              ? "bg-signal-warn-bg border-primary text-primary font-semibold"
              : "bg-recessed border-border text-ink-muted hover:text-ink"
          }`}
        >
          S
        </button>
      </div>
      <div className="grid grid-cols-2 gap-1">
        <button
          type="button"
          aria-pressed={routing.send_bus_a}
          onClick={() => onChange({ ...routing, send_bus_a: !routing.send_bus_a })}
          className={`px-1 py-0.5 text-[10px] font-mono rounded border ${
            routing.send_bus_a
              ? "bg-signal-ok-bg border-signal-ok text-signal-ok font-semibold"
              : "bg-recessed border-border text-ink-subtle hover:text-ink"
          }`}
        >
          A
        </button>
        <button
          type="button"
          aria-pressed={routing.send_bus_b}
          onClick={() => onChange({ ...routing, send_bus_b: !routing.send_bus_b })}
          className={`px-1 py-0.5 text-[10px] font-mono rounded border ${
            routing.send_bus_b
              ? "bg-primary/15 border-primary text-primary font-semibold"
              : "bg-recessed border-border text-ink-subtle hover:text-ink"
          }`}
        >
          B
        </button>
      </div>
    </div>
  );
}

export function MixerDeck() {
  const engine = useAppStore((s) => s.engine);
  const devices = useAppStore((s) => s.devices);
  const vocal = useAppStore((s) => s.vocal);
  const backing = useAppStore((s) => s.backing);
  const busAGainDb = useAppStore((s) => s.busAGainDb);
  const busAMute = useAppStore((s) => s.busAMute);
  const busBGainDb = useAppStore((s) => s.busBGainDb);
  const busBMute = useAppStore((s) => s.busBMute);

  const setRouting = useAppStore((s) => s.setRouting);
  const setVocal = useAppStore((s) => s.setVocal);
  const setBusMaster = useAppStore((s) => s.setBusMaster);
  const addLine = useAppStore((s) => s.addLine);
  const removeLine = useAppStore((s) => s.removeLine);
  const backingLoad = useAppStore((s) => s.backingLoad);
  const backingTogglePlay = useAppStore((s) => s.backingTogglePlay);
  const backingSetSpeed = useAppStore((s) => s.backingSetSpeed);
  const backingSetLoop = useAppStore((s) => s.backingSetLoop);

  const [vocalOpen, setVocalOpen] = useState(false);
  const [addKind, setAddKind] = useState<DynamicLineKind>("HardwareCapture");
  const [addDeviceId, setAddDeviceId] = useState<string>("");
  const [backingPathInput, setBackingPathInput] = useState("");

  if (!engine) return null;

  const updateRouting = (strip: StripId, next: StripRouting) => {
    void setRouting(strip, next);
  };

  // Exclude active Bus A and Bus B from SystemLoopback options to uphold feedback safety.
  const candidateDevices =
    addKind === "HardwareCapture"
      ? devices.capture
      : devices.render.filter(
          (d) => d.id !== engine.bus_a_device_id && d.id !== engine.bus_b_device_id,
        );
  const resolvedAddDeviceId =
    candidateDevices.find((d) => d.id === addDeviceId)?.id ?? candidateDevices[0]?.id ?? "";

  return (
    <section
      aria-label="Multi-Line Mixer"
      data-testid="mixer-deck"
      className="flex flex-1 min-h-[260px] bg-surface border border-border rounded-md overflow-hidden"
    >
      {/* Left/Center Scrollable Channels */}
      <div className="flex-1 min-w-0 flex items-stretch gap-2 p-3 overflow-x-auto">
        {/* CH 1 Guitar */}
        <div
          data-testid="strip-guitar"
          className="shrink-0 w-[124px] bg-elevated border border-border rounded p-2 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between gap-1">
            <span className="text-[11px] font-semibold text-ink truncate">CH 1 Guitar</span>
            <span className="text-[10px] font-mono text-signal-ok">
              {engine.mode === "WasapiExclusive" ? "EXCL" : "SHRD"}
            </span>
          </div>
          <div className="flex-1 flex items-center justify-center gap-2 min-h-[120px]">
            <ChannelFader
              label="CH 1 Guitar"
              valueDb={engine.guitar_routing.gain_db}
              onChange={(db) =>
                updateRouting("Guitar", { ...engine.guitar_routing, gain_db: db })
              }
            />
            <CanvasMeter channelId="guitar" stripHash={1} label="CH 1 Guitar" />
          </div>
          <StripButtons
            routing={engine.guitar_routing}
            onChange={(next) => updateRouting("Guitar", next)}
          />
        </div>

        {/* CH 2 Mic */}
        <div
          data-testid="strip-mic"
          className="relative shrink-0 w-[132px] bg-elevated border border-border rounded p-2 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between gap-1">
            <span className="text-[11px] font-semibold text-ink truncate">CH 2 Mic</span>
            <span
              title="Asynchronous Sample Rate Converter active for non-master clock"
              data-testid="mic-asrc-badge"
              className="px-1 py-0.5 text-[9px] font-mono rounded bg-recessed border border-border text-ink-muted"
            >
              ASRC
            </span>
          </div>

          <button
            type="button"
            data-testid="vocal-strip-toggle"
            onClick={() => setVocalOpen((v) => !v)}
            className="w-full px-1.5 py-0.5 text-[10px] font-mono rounded border border-border bg-recessed text-ink-muted hover:text-ink"
          >
            {vocalOpen ? "Close Vocal" : vocal.bypass ? "Vocal (Bypass)" : "Vocal Strip"}
          </button>

          {vocalOpen && (
            <div
              data-testid="vocal-strip-popover"
              className="absolute left-full top-0 ml-2 z-20 w-[230px] bg-recessed border border-border-strong rounded p-2.5 shadow-lg flex flex-col gap-2"
            >
              <div className="flex items-center justify-between">
                <span className="text-[11px] font-semibold text-ink">Vocal Strip</span>
                <button
                  type="button"
                  onClick={() => void setVocal({ ...vocal, bypass: !vocal.bypass })}
                  className={`px-2 py-0.5 text-[10px] font-mono rounded border ${
                    !vocal.bypass
                      ? "bg-signal-ok-bg border-signal-ok text-signal-ok"
                      : "bg-surface border-border text-ink-muted"
                  }`}
                >
                  {vocal.bypass ? "BYPASSED" : "ACTIVE"}
                </button>
              </div>
              <div className="grid grid-cols-3 gap-1">
                <RotaryKnob
                  label="Gate"
                  min={-80}
                  max={-10}
                  step={1}
                  defaultValue={-55}
                  value={vocal.gate_threshold_db}
                  formatValue={(v) => `${v.toFixed(0)}`}
                  onChange={(v) => void setVocal({ ...vocal, gate_threshold_db: v })}
                />
                <RotaryKnob
                  label="Low"
                  min={-12}
                  max={12}
                  step={0.5}
                  defaultValue={0}
                  value={vocal.low_db}
                  formatValue={(v) => `${v.toFixed(1)}`}
                  onChange={(v) => void setVocal({ ...vocal, low_db: v })}
                />
                <RotaryKnob
                  label="High"
                  min={-12}
                  max={12}
                  step={0.5}
                  defaultValue={1.5}
                  value={vocal.high_db}
                  formatValue={(v) => `${v.toFixed(1)}`}
                  onChange={(v) => void setVocal({ ...vocal, high_db: v })}
                />
              </div>
              <div className="grid grid-cols-2 gap-1">
                <RotaryKnob
                  label="Comp"
                  min={-48}
                  max={0}
                  step={1}
                  defaultValue={-18}
                  value={vocal.comp_threshold_db}
                  formatValue={(v) => `${v.toFixed(0)}dB`}
                  onChange={(v) => void setVocal({ ...vocal, comp_threshold_db: v })}
                />
                <RotaryKnob
                  label="Verb"
                  min={0}
                  max={1}
                  step={0.01}
                  defaultValue={0.12}
                  value={vocal.reverb_send}
                  onChange={(v) => void setVocal({ ...vocal, reverb_send: v })}
                />
              </div>
            </div>
          )}

          <div className="flex-1 flex items-center justify-center gap-2 min-h-[100px]">
            <ChannelFader
              label="CH 2 Mic"
              valueDb={engine.mic_routing.gain_db}
              onChange={(db) => updateRouting("Mic", { ...engine.mic_routing, gain_db: db })}
            />
            <CanvasMeter channelId="mic" stripHash={2} label="CH 2 Mic" />
          </div>
          <StripButtons
            routing={engine.mic_routing}
            onChange={(next) => updateRouting("Mic", next)}
          />
        </div>

        {/* CH 3 Backing Track */}
        <div
          data-testid="strip-backing"
          className="shrink-0 w-[166px] bg-elevated border border-border rounded p-2 flex flex-col justify-between gap-1.5"
        >
          <div className="flex items-center justify-between gap-1">
            <span className="text-[11px] font-semibold text-ink truncate">CH 3 Backing</span>
            <span className="text-[10px] font-mono tabular-nums text-ink-muted">
              {backing.position_sec.toFixed(1)}s
            </span>
          </div>

          <div className="flex items-center gap-1">
            <input
              type="text"
              aria-label="Backing Track WAV Path"
              placeholder="C:\...\track.wav"
              value={backingPathInput}
              onChange={(e) => setBackingPathInput(e.target.value)}
              className="flex-1 min-w-0 px-1.5 py-0.5 text-[10px] rounded bg-surface border border-border text-ink"
            />
            <button
              type="button"
              onClick={() => {
                if (backingPathInput.trim()) void backingLoad(backingPathInput.trim());
              }}
              className="px-1.5 py-0.5 text-[10px] rounded border border-border bg-recessed text-ink-muted hover:text-ink"
            >
              Load
            </button>
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              data-testid="backing-play-btn"
              onClick={() => void backingTogglePlay()}
              className={`flex-1 px-1.5 py-0.5 text-[10px] font-mono rounded border ${
                backing.playing
                  ? "bg-primary text-on-primary border-primary font-semibold"
                  : "bg-recessed border-border text-ink hover:border-border-strong"
              }`}
            >
              {backing.playing ? "PAUSE" : "PLAY"}
            </button>
            <select
              aria-label="Backing Speed"
              value={backing.speed}
              onChange={(e) => void backingSetSpeed(Number(e.target.value))}
              className="px-1 py-0.5 text-[10px] font-mono rounded bg-surface border border-border text-ink"
            >
              <option value={0.75}>0.75x</option>
              <option value={0.85}>0.85x</option>
              <option value={1}>1.0x</option>
            </select>
          </div>

          <div className="grid grid-cols-3 gap-1">
            <button
              type="button"
              onClick={() => void backingSetLoop(backing.position_sec, backing.loop_b_sec)}
              className="px-1 py-0.5 text-[9px] font-mono rounded border border-border bg-recessed text-ink-muted hover:text-ink"
            >
              Loop A
            </button>
            <button
              type="button"
              onClick={() => void backingSetLoop(backing.loop_a_sec, backing.position_sec)}
              className="px-1 py-0.5 text-[9px] font-mono rounded border border-border bg-recessed text-ink-muted hover:text-ink"
            >
              Loop B
            </button>
            <button
              type="button"
              onClick={() => void backingSetLoop(null, null)}
              className="px-1 py-0.5 text-[9px] font-mono rounded border border-border bg-recessed text-ink-muted hover:text-ink"
            >
              Clear
            </button>
          </div>

          <div className="flex-1 flex items-center justify-center gap-2 min-h-[82px]">
            <ChannelFader
              label="CH 3 Backing"
              valueDb={engine.backing_routing.gain_db}
              onChange={(db) =>
                updateRouting("Backing", { ...engine.backing_routing, gain_db: db })
              }
            />
            <CanvasMeter channelId="backing" stripHash={3} label="CH 3 Backing" />
          </div>
          <StripButtons
            routing={engine.backing_routing}
            onChange={(next) => updateRouting("Backing", next)}
          />
        </div>

        {/* Dynamic Strips (Lines 4+) */}
        {engine.mixer_strips.map((strip) => {
          const paused = strip.paused_exclusive || strip.paused_feedback;
          return (
            <div
              key={strip.id}
              data-testid={`dynamic-strip-${strip.id}`}
              className={`shrink-0 w-[132px] bg-elevated border rounded p-2 flex flex-col justify-between gap-2 ${
                paused ? "border-signal-clip/50 opacity-85" : "border-border"
              }`}
            >
              <div className="flex items-center justify-between gap-1">
                <span className="text-[11px] font-semibold text-ink truncate" title={strip.label}>
                  {strip.label}
                </span>
                <button
                  type="button"
                  aria-label={`Remove ${strip.label}`}
                  onClick={() => void removeLine(strip.id)}
                  className="px-1 text-[11px] text-ink-muted hover:text-signal-clip"
                >
                  x
                </button>
              </div>

              <div className="flex items-center justify-between gap-1">
                <span className="px-1 py-0.5 text-[9px] font-mono rounded bg-recessed border border-border text-ink-muted">
                  ASRC
                </span>
                {strip.paused_exclusive && (
                  <span className="px-1 py-0.5 text-[9px] font-mono rounded bg-signal-warn-bg text-primary">
                    PAUSED (EXCL)
                  </span>
                )}
                {!strip.paused_exclusive && strip.paused_feedback && (
                  <span className="px-1 py-0.5 text-[9px] font-mono rounded bg-signal-clip-bg text-signal-clip">
                    PAUSED (FB)
                  </span>
                )}
              </div>

              <div className="flex-1 flex items-center justify-center gap-2 min-h-[100px]">
                <ChannelFader
                  label={strip.label}
                  disabled={paused}
                  valueDb={strip.routing.gain_db}
                  onChange={(db) =>
                    updateRouting({ Dynamic: strip.id }, { ...strip.routing, gain_db: db })
                  }
                />
              </div>

              <StripButtons
                routing={strip.routing}
                onChange={(next) => updateRouting({ Dynamic: strip.id }, next)}
              />
            </div>
          );
        })}

        {/* + Add Line Builder */}
        <div
          data-testid="add-line-card"
          className="shrink-0 w-[156px] bg-recessed/60 border border-dashed border-border-strong rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <span className="text-[11px] font-semibold text-ink">+ Add Line</span>
          <div className="flex flex-col gap-1.5">
            <select
              aria-label="Line Type"
              value={addKind}
              onChange={(e) => setAddKind(e.target.value as DynamicLineKind)}
              className="w-full px-1.5 py-1 text-[11px] rounded bg-surface border border-border text-ink"
            >
              <option value="HardwareCapture">Hardware Capture</option>
              <option value="SystemLoopback">System Loopback</option>
            </select>

            <select
              aria-label="Line Endpoint"
              value={resolvedAddDeviceId}
              onChange={(e) => setAddDeviceId(e.target.value)}
              className="w-full px-1.5 py-1 text-[11px] rounded bg-surface border border-border text-ink"
            >
              {candidateDevices.length === 0 ? (
                <option value="">No safe endpoint</option>
              ) : (
                candidateDevices.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                  </option>
                ))
              )}
            </select>
          </div>
          <button
            type="button"
            data-testid="add-line-btn"
            disabled={!resolvedAddDeviceId}
            onClick={() => {
              if (resolvedAddDeviceId) void addLine(addKind, resolvedAddDeviceId);
            }}
            className="w-full py-1.5 text-[11px] font-semibold rounded bg-elevated border border-border-strong text-ink hover:border-primary disabled:opacity-40"
          >
            Add Strip
          </button>
        </div>
      </div>

      {/* Right-Pinned Bus A & Bus B Master Section */}
      <div className="shrink-0 flex items-stretch gap-2 p-3 border-l border-border bg-canvas/40">
        {/* Bus A Master */}
        <div
          data-testid="bus-a-master"
          className="w-[120px] bg-elevated border border-border-strong rounded p-2 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold text-primary">Bus A</span>
            <span className="text-[9px] font-mono text-signal-ok">SPEAKERS</span>
          </div>
          <div className="flex-1 flex items-center justify-center gap-2 min-h-[120px]">
            <ChannelFader
              label="Bus A Master"
              valueDb={busAGainDb}
              onChange={(db) => void setBusMaster("BusA", db, busAMute)}
            />
            <CanvasMeter channelId="bus-a" stripHash={4} label="Bus A Master" />
          </div>
          <button
            type="button"
            aria-pressed={busAMute}
            onClick={() => void setBusMaster("BusA", busAGainDb, !busAMute)}
            className={`w-full py-1 text-[10px] font-mono rounded border ${
              busAMute
                ? "bg-signal-clip-bg border-signal-clip text-signal-clip font-semibold"
                : "bg-recessed border-border text-ink-muted hover:text-ink"
            }`}
          >
            {busAMute ? "MUTED" : "MUTE"}
          </button>
        </div>

        {/* Bus B Master */}
        <div
          data-testid="bus-b-master"
          className="w-[120px] bg-elevated border border-border rounded p-2 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold text-ink">Bus B</span>
            <span
              className={`text-[9px] font-mono ${
                engine.bus_b_active ? "text-signal-ok" : "text-ink-subtle"
              }`}
            >
              {engine.bus_b_active ? "ACTIVE" : "OFF"}
            </span>
          </div>
          <div className="flex-1 flex items-center justify-center gap-2 min-h-[120px]">
            <ChannelFader
              label="Bus B Master"
              valueDb={busBGainDb}
              onChange={(db) => void setBusMaster("BusB", db, busBMute)}
            />
            <CanvasMeter channelId="bus-b" stripHash={5} label="Bus B Master" />
          </div>
          <button
            type="button"
            aria-pressed={busBMute}
            onClick={() => void setBusMaster("BusB", busBGainDb, !busBMute)}
            className={`w-full py-1 text-[10px] font-mono rounded border ${
              busBMute
                ? "bg-signal-clip-bg border-signal-clip text-signal-clip font-semibold"
                : "bg-recessed border-border text-ink-muted hover:text-ink"
            }`}
          >
            {busBMute ? "MUTED" : "MUTE"}
          </button>
        </div>
      </div>
    </section>
  );
}
