import { useRef } from "react";
import { motion } from "motion/react";
import { useAppStore } from "../state/appStore";
import { useTapTempo } from "../hooks/useHotkeys";
import type { AmpModel, OversamplingFactor } from "../bridge/types";
import { RotaryKnob } from "./RotaryKnob";
import { FootswitchButton } from "./FootswitchButton";
import { CanvasTuner } from "./CanvasTuner";

const FACTORY_IRS = [
  { id: "factory:1x12_american", label: "1x12 American" },
  { id: "factory:2x12_british", label: "2x12 British" },
  { id: "factory:4x12_modern", label: "4x12 Modern" },
  { id: "factory:4x12_vintage", label: "4x12 Vintage" },
  { id: "factory:1x15_bass", label: "1x15 Bass" },
];

export function SignalChainDeck() {
  const rig = useAppStore((s) => s.rig);
  const engine = useAppStore((s) => s.engine);
  const tunerOpen = useAppStore((s) => s.tunerOpen);
  const setRigParam = useAppStore((s) => s.setRigParam);
  const setRigBool = useAppStore((s) => s.setRigBool);
  const toggleModuleBypass = useAppStore((s) => s.toggleModuleBypass);
  const setAmpModel = useAppStore((s) => s.setAmpModel);
  const setOversampling = useAppStore((s) => s.setOversampling);
  const loadCabIr = useAppStore((s) => s.loadCabIr);
  const dismissDirectMonitorHint = useAppStore((s) => s.dismissDirectMonitorHint);

  const triggerTap = useTapTempo();

  const inputRef = useRef<HTMLDivElement>(null);
  const stompRef = useRef<HTMLDivElement>(null);
  const ampRef = useRef<HTMLDivElement>(null);
  const cabRef = useRef<HTMLDivElement>(null);
  const postRef = useRef<HTMLDivElement>(null);

  const jumpTo = (ref: React.RefObject<HTMLDivElement | null>) => {
    ref.current?.scrollIntoView({ behavior: "smooth", inline: "start", block: "nearest" });
  };

  const showDirectHint = engine !== null && !engine.direct_monitor_hint_dismissed;

  return (
    <section
      aria-label="Guitar Signal Chain"
      data-testid="signal-chain-deck"
      className="flex flex-col gap-2 bg-surface border border-border rounded-md p-3"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <h2 className="text-[12px] font-semibold uppercase tracking-[0.06em] text-ink">
            Signal Chain
          </h2>
          <span className="text-[11px] font-mono text-ink-subtle">
            Input -&gt; Stomps -&gt; Amp -&gt; Cab IR -&gt; Post FX
          </span>
        </div>

        {/* Stage quick-jump buttons for 1024px-1439px horizontal rack */}
        <div className="flex items-center gap-1 2xl:hidden" role="navigation" aria-label="Rack Stage Jump">
          {[
            { label: "Input", ref: inputRef },
            { label: "Stomp", ref: stompRef },
            { label: "Amp", ref: ampRef },
            { label: "Cab", ref: cabRef },
            { label: "Post", ref: postRef },
          ].map((s) => (
            <button
              key={s.label}
              type="button"
              onClick={() => jumpTo(s.ref)}
              className="px-2 py-0.5 text-[11px] rounded border border-border bg-elevated text-ink-muted hover:text-ink hover:border-border-strong transition-colors"
            >
              {s.label}
            </button>
          ))}
        </div>
      </div>

      {showDirectHint && (
        <div
          data-testid="direct-monitor-hint"
          className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded border border-primary/40 bg-signal-warn-bg text-[12px] text-ink"
        >
          <p className="m-0">
            <strong className="text-primary">Direct Monitor Check:</strong> Pastikan{" "}
            <span className="font-mono">Listen to this device</span> di Windows Sound dan playback volume{" "}
            <span className="font-mono">Line In</span> di Realtek Audio Console dalam posisi mute agar gitar
            clean mentah tidak bocor dobel dengan output DSP.
          </p>
          <button
            type="button"
            data-testid="dismiss-direct-monitor-hint"
            onClick={() => void dismissDirectMonitorHint()}
            className="px-2.5 py-1 text-[11px] font-medium rounded border border-border-strong bg-elevated text-ink hover:bg-recessed shrink-0"
          >
            Dismiss
          </button>
        </div>
      )}

      {tunerOpen && <CanvasTuner />}

      <motion.div
        layoutScroll
        data-testid="signal-chain-rack"
        className="flex items-stretch gap-2.5 overflow-x-auto pb-1.5"
      >
        {/* 1. Input Hi-Z */}
        <div
          ref={inputRef}
          className="shrink-0 w-[142px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Input Hi-Z</span>
            <span className="text-[10px] font-mono text-signal-ok">ACTIVE</span>
          </div>
          <div className="flex justify-center">
            <RotaryKnob
              label="Gain"
              min={-24}
              max={24}
              step={0.5}
              defaultValue={0}
              value={rig.input_gain_db}
              unit="dB"
              formatValue={(v) => `${v >= 0 ? "+" : ""}${v.toFixed(1)} dB`}
              onChange={(v) => void setRigParam("input_gain_db", "InputGainDb", v)}
            />
          </div>
          <div className="grid grid-cols-2 gap-1">
            <button
              type="button"
              aria-pressed={rig.input_bright_eq}
              onClick={() => void setRigBool("input_bright_eq", "InputBrightEq", !rig.input_bright_eq)}
              className={`px-1.5 py-1 text-[10px] font-mono rounded border ${
                rig.input_bright_eq
                  ? "bg-primary/15 border-primary text-primary"
                  : "bg-recessed border-border text-ink-muted"
              }`}
            >
              BRIGHT
            </button>
            <button
              type="button"
              aria-pressed={rig.input_phase_invert}
              onClick={() =>
                void setRigBool("input_phase_invert", "InputPhaseInvert", !rig.input_phase_invert)
              }
              className={`px-1.5 py-1 text-[10px] font-mono rounded border ${
                rig.input_phase_invert
                  ? "bg-primary/15 border-primary text-primary"
                  : "bg-recessed border-border text-ink-muted"
              }`}
            >
              PHASE
            </button>
          </div>
        </div>

        {/* 2. Noise Gate */}
        <div
          ref={stompRef}
          className="shrink-0 w-[170px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Noise Gate</span>
            <FootswitchButton
              active={!rig.gate_bypass}
              label="Noise Gate"
              onToggle={() => void toggleModuleBypass("gate_bypass", "NoiseGate")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Thresh"
              min={-80}
              max={0}
              step={1}
              defaultValue={-55}
              value={rig.gate_threshold_db}
              unit="dB"
              formatValue={(v) => `${v.toFixed(0)}dB`}
              onChange={(v) => void setRigParam("gate_threshold_db", "GateThresholdDb", v)}
            />
            <RotaryKnob
              label="Attack"
              min={0.5}
              max={50}
              step={0.5}
              defaultValue={2}
              value={rig.gate_attack_ms}
              unit="ms"
              formatValue={(v) => `${v.toFixed(1)}ms`}
              onChange={(v) => void setRigParam("gate_attack_ms", "GateAttackMs", v)}
            />
            <RotaryKnob
              label="Release"
              min={20}
              max={500}
              step={5}
              defaultValue={120}
              value={rig.gate_release_ms}
              unit="ms"
              formatValue={(v) => `${v.toFixed(0)}ms`}
              onChange={(v) => void setRigParam("gate_release_ms", "GateReleaseMs", v)}
            />
          </div>
        </div>

        {/* 3. Compressor */}
        <div className="shrink-0 w-[170px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Compressor</span>
            <FootswitchButton
              active={!rig.comp_bypass}
              label="Compressor"
              onToggle={() => void toggleModuleBypass("comp_bypass", "Compressor")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Thresh"
              min={-60}
              max={0}
              step={1}
              defaultValue={-22}
              value={rig.comp_threshold_db}
              unit="dB"
              formatValue={(v) => `${v.toFixed(0)}dB`}
              onChange={(v) => void setRigParam("comp_threshold_db", "CompThresholdDb", v)}
            />
            <RotaryKnob
              label="Ratio"
              min={1}
              max={20}
              step={0.5}
              defaultValue={4}
              value={rig.comp_ratio}
              formatValue={(v) => `${v.toFixed(1)}:1`}
              onChange={(v) => void setRigParam("comp_ratio", "CompRatio", v)}
            />
            <RotaryKnob
              label="Makeup"
              min={0}
              max={24}
              step={0.5}
              defaultValue={3}
              value={rig.comp_makeup_db}
              unit="dB"
              formatValue={(v) => `+${v.toFixed(1)}`}
              onChange={(v) => void setRigParam("comp_makeup_db", "CompMakeupDb", v)}
            />
          </div>
        </div>

        {/* 4. Overdrive */}
        <div className="shrink-0 w-[164px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Overdrive</span>
            <FootswitchButton
              active={!rig.od_bypass}
              label="Overdrive"
              onToggle={() => void toggleModuleBypass("od_bypass", "Overdrive")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Drive"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.45}
              value={rig.od_drive}
              onChange={(v) => void setRigParam("od_drive", "OdDrive", v)}
            />
            <RotaryKnob
              label="Tone"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.55}
              value={rig.od_tone}
              onChange={(v) => void setRigParam("od_tone", "OdTone", v)}
            />
            <RotaryKnob
              label="Level"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.65}
              value={rig.od_level}
              onChange={(v) => void setRigParam("od_level", "OdLevel", v)}
            />
          </div>
        </div>

        {/* 5. Distortion */}
        <div className="shrink-0 w-[164px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Distortion</span>
            <FootswitchButton
              active={!rig.dist_bypass}
              label="Distortion"
              onToggle={() => void toggleModuleBypass("dist_bypass", "Distortion")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Gain"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.65}
              value={rig.dist_gain}
              onChange={(v) => void setRigParam("dist_gain", "DistGain", v)}
            />
            <RotaryKnob
              label="Tone"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.55}
              value={rig.dist_tone}
              onChange={(v) => void setRigParam("dist_tone", "DistTone", v)}
            />
            <RotaryKnob
              label="Level"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.65}
              value={rig.dist_level}
              onChange={(v) => void setRigParam("dist_level", "DistLevel", v)}
            />
          </div>
        </div>

        {/* 6. Amp Head (Focal Block) */}
        <div
          ref={ampRef}
          data-testid="amp-head-module"
          className="shrink-0 w-[348px] bg-recessed border border-border-strong rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-wide text-primary">
                Amp Head
              </span>
              <select
                aria-label="Amp Model"
                data-testid="amp-model-select"
                value={rig.amp_model}
                onChange={(e) => void setAmpModel(e.target.value as AmpModel)}
                className="px-1.5 py-0.5 text-[11px] rounded bg-surface border border-border text-ink"
              >
                <option value="Clean">Clean</option>
                <option value="Crunch">Crunch</option>
                <option value="HighGain">HighGain</option>
              </select>
            </div>

            <div className="flex items-center gap-1.5">
              <div
                className="inline-flex rounded border border-border bg-surface p-0.5"
                role="group"
                aria-label="Amp Oversampling"
              >
                {(["X1", "X2", "X4"] as OversamplingFactor[]).map((os) => (
                  <button
                    key={os}
                    type="button"
                    data-testid={`os-${os}`}
                    aria-pressed={rig.amp_oversampling === os}
                    onClick={() => void setOversampling(os)}
                    className={`px-1.5 py-0.5 text-[10px] font-mono rounded ${
                      rig.amp_oversampling === os
                        ? "bg-primary text-on-primary font-semibold"
                        : "text-ink-muted hover:text-ink"
                    }`}
                  >
                    {os.replace("X", "")}x
                  </button>
                ))}
              </div>

              <FootswitchButton
                active={!rig.amp_bypass}
                label="Amp Head"
                onToggle={() => void toggleModuleBypass("amp_bypass", "AmpHead")}
              />
            </div>
          </div>

          <div className="grid grid-cols-6 gap-1">
            <RotaryKnob
              label="Gain"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.5}
              value={rig.amp_gain}
              onChange={(v) => void setRigParam("amp_gain", "AmpGain", v)}
            />
            <RotaryKnob
              label="Bass"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.5}
              value={rig.amp_bass}
              onChange={(v) => void setRigParam("amp_bass", "AmpBass", v)}
            />
            <RotaryKnob
              label="Mid"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.5}
              value={rig.amp_mid}
              onChange={(v) => void setRigParam("amp_mid", "AmpMid", v)}
            />
            <RotaryKnob
              label="Treble"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.55}
              value={rig.amp_treble}
              onChange={(v) => void setRigParam("amp_treble", "AmpTreble", v)}
            />
            <RotaryKnob
              label="Pres"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.5}
              value={rig.amp_presence}
              onChange={(v) => void setRigParam("amp_presence", "AmpPresence", v)}
            />
            <RotaryKnob
              label="Master"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.7}
              value={rig.amp_master}
              onChange={(v) => void setRigParam("amp_master", "AmpMaster", v)}
            />
          </div>
        </div>

        {/* 7. Cab IR */}
        <div
          ref={cabRef}
          className="shrink-0 w-[184px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Cab IR</span>
            <FootswitchButton
              active={!rig.cab_bypass}
              label="Cab IR"
              onToggle={() => void toggleModuleBypass("cab_bypass", "CabIr")}
            />
          </div>
          <select
            aria-label="Cabinet Impulse Response"
            value={
              FACTORY_IRS.some((i) => i.id === rig.cab_ir_id) ? rig.cab_ir_id : "__custom__"
            }
            onChange={(e) => {
              if (e.target.value !== "__custom__") {
                void loadCabIr("BuiltIn", e.target.value);
              }
            }}
            className="w-full px-1.5 py-1 text-[11px] rounded bg-surface border border-border text-ink"
          >
            {FACTORY_IRS.map((ir) => (
              <option key={ir.id} value={ir.id}>
                {ir.label}
              </option>
            ))}
            {!FACTORY_IRS.some((i) => i.id === rig.cab_ir_id) && (
              <option value="__custom__">Custom WAV</option>
            )}
          </select>
          <div className="grid grid-cols-2 gap-1">
            <RotaryKnob
              label="LoCut"
              min={20}
              max={300}
              step={5}
              defaultValue={80}
              value={rig.cab_lo_cut_hz}
              unit="Hz"
              formatValue={(v) => `${v.toFixed(0)}Hz`}
              onChange={(v) => void setRigParam("cab_lo_cut_hz", "CabLoCutHz", v)}
            />
            <RotaryKnob
              label="HiCut"
              min={2000}
              max={16000}
              step={100}
              defaultValue={7500}
              value={rig.cab_hi_cut_hz}
              unit="Hz"
              formatValue={(v) => `${(v / 1000).toFixed(1)}k`}
              onChange={(v) => void setRigParam("cab_hi_cut_hz", "CabHiCutHz", v)}
            />
          </div>
        </div>

        {/* 8. Chorus */}
        <div
          ref={postRef}
          className="shrink-0 w-[164px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2"
        >
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Chorus</span>
            <FootswitchButton
              active={!rig.chorus_bypass}
              label="Chorus"
              onToggle={() => void toggleModuleBypass("chorus_bypass", "Chorus")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Rate"
              min={0.1}
              max={5}
              step={0.1}
              defaultValue={1.1}
              value={rig.chorus_rate_hz}
              unit="Hz"
              formatValue={(v) => `${v.toFixed(1)}Hz`}
              onChange={(v) => void setRigParam("chorus_rate_hz", "ChorusRateHz", v)}
            />
            <RotaryKnob
              label="Depth"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.45}
              value={rig.chorus_depth}
              onChange={(v) => void setRigParam("chorus_depth", "ChorusDepth", v)}
            />
            <RotaryKnob
              label="Mix"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.3}
              value={rig.chorus_mix}
              onChange={(v) => void setRigParam("chorus_mix", "ChorusMix", v)}
            />
          </div>
        </div>

        {/* 9. Delay */}
        <div className="shrink-0 w-[186px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between gap-1">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Delay</span>
            <div className="flex items-center gap-1">
              <button
                type="button"
                data-testid="delay-tap-btn"
                title="Tap Tempo (Shortcut: D)"
                onClick={() => triggerTap()}
                className="px-1.5 py-0.5 text-[10px] font-mono rounded border border-border bg-recessed text-ink-muted hover:text-primary hover:border-primary"
              >
                TAP
              </button>
              <FootswitchButton
                active={!rig.delay_bypass}
                label="Delay"
                onToggle={() => void toggleModuleBypass("delay_bypass", "Delay")}
              />
            </div>
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Time"
              min={40}
              max={1200}
              step={5}
              defaultValue={360}
              value={rig.delay_time_ms}
              unit="ms"
              formatValue={(v) => `${v.toFixed(0)}ms`}
              onChange={(v) => void setRigParam("delay_time_ms", "DelayTimeMs", v)}
            />
            <RotaryKnob
              label="Fdbk"
              min={0}
              max={0.95}
              step={0.01}
              defaultValue={0.35}
              value={rig.delay_feedback}
              onChange={(v) => void setRigParam("delay_feedback", "DelayFeedback", v)}
            />
            <RotaryKnob
              label="Mix"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.25}
              value={rig.delay_mix}
              onChange={(v) => void setRigParam("delay_mix", "DelayMix", v)}
            />
          </div>
        </div>

        {/* 10. Reverb */}
        <div className="shrink-0 w-[164px] bg-elevated border border-border rounded p-2.5 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-semibold uppercase tracking-wide text-ink">Reverb</span>
            <FootswitchButton
              active={!rig.reverb_bypass}
              label="Reverb"
              onToggle={() => void toggleModuleBypass("reverb_bypass", "Reverb")}
            />
          </div>
          <div className="grid grid-cols-3 gap-1">
            <RotaryKnob
              label="Size"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.5}
              value={rig.reverb_size}
              onChange={(v) => void setRigParam("reverb_size", "ReverbSize", v)}
            />
            <RotaryKnob
              label="Damp"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.45}
              value={rig.reverb_damping}
              onChange={(v) => void setRigParam("reverb_damping", "ReverbDamping", v)}
            />
            <RotaryKnob
              label="Mix"
              min={0}
              max={1}
              step={0.01}
              defaultValue={0.22}
              value={rig.reverb_mix}
              onChange={(v) => void setRigParam("reverb_mix", "ReverbMix", v)}
            />
          </div>
        </div>
      </motion.div>
    </section>
  );
}
