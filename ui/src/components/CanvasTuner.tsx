import { useEffect, useRef } from "react";
import { telemetryStore } from "../state/telemetryStore";

const NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

function midiToNote(midi: number): string {
  if (midi < 0 || midi > 127) return "--";
  const name = NOTE_NAMES[midi % 12];
  const octave = Math.floor(midi / 12) - 1;
  return `${name}${octave}`;
}

export function CanvasTuner() {
  const wrapperRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const noteTextRef = useRef<HTMLSpanElement | null>(null);
  const centsTextRef = useRef<HTMLSpanElement | null>(null);

  useEffect(() => {
    const updateAttrs = () => {
      const el = wrapperRef.current;
      const t = telemetryStore.current?.tuner;
      if (!el) return;
      const locked = Boolean(t && t.locked === 1);
      const cents = locked && t ? Math.max(-50, Math.min(50, t.cents)) : 0;
      const note = locked && t ? midiToNote(t.midiNote) : "--";
      const freq = locked && t ? t.freqHz : 0;

      el.setAttribute("aria-valuenow", cents.toFixed(1));
      el.setAttribute("data-note", note);
      el.setAttribute("data-cents", cents.toFixed(1));
      el.setAttribute("data-freq-hz", freq.toFixed(2));
      if (noteTextRef.current) noteTextRef.current.textContent = note;
      if (centsTextRef.current) {
        centsTextRef.current.textContent = locked
          ? `${cents >= 0 ? "+" : ""}${cents.toFixed(1)}c (${freq.toFixed(1)} Hz)`
          : "Play a string...";
      }
    };

    const unreg = telemetryStore.registerDomHook(() => updateAttrs());
    updateAttrs();

    let rafId = 0;
    const draw = () => {
      const canvas = canvasRef.current;
      const ctx = canvas?.getContext("2d");
      if (canvas && ctx) {
        const w = canvas.width;
        const h = canvas.height;
        const t = telemetryStore.current?.tuner;
        const locked = Boolean(t && t.locked === 1);
        const cents = locked && t ? Math.max(-50, Math.min(50, t.cents)) : 0;
        const inTune = locked && Math.abs(cents) <= 3.0;

        ctx.fillStyle = "#08090B";
        ctx.fillRect(0, 0, w, h);

        // Center target tick
        const cx = w / 2;
        ctx.fillStyle = "#3A3D46";
        ctx.fillRect(cx - 1, 2, 2, h - 4);

        if (locked) {
          const x = cx + (cents / 50) * (w / 2 - 8);
          ctx.fillStyle = inTune ? "#34D399" : "#F59E0B";
          ctx.beginPath();
          ctx.arc(x, h / 2, 5, 0, Math.PI * 2);
          ctx.fill();
        }
      }
      rafId = window.requestAnimationFrame(draw);
    };

    rafId = window.requestAnimationFrame(draw);
    return () => {
      unreg();
      window.cancelAnimationFrame(rafId);
    };
  }, []);

  return (
    <div
      ref={wrapperRef}
      data-testid="tuner-display"
      role="status"
      aria-label="Chromatic Tuner"
      aria-valuemin={-50}
      aria-valuemax={50}
      aria-valuenow={0}
      data-note="--"
      data-cents="0.0"
      data-freq-hz="0.00"
      className="flex items-center gap-3 rounded-[6px] border border-[var(--color-border)] bg-[var(--color-recessed)] px-3 py-1.5"
    >
      <span
        ref={noteTextRef}
        className="w-8 font-mono text-base font-semibold text-[var(--color-ink)] tabular-nums"
      >
        --
      </span>
      <canvas
        ref={canvasRef}
        width={180}
        height={20}
        className="h-5 w-44 rounded-[4px] border border-[var(--color-border)]"
      />
      <span
        ref={centsTextRef}
        className="w-32 font-mono text-[11px] text-[var(--color-ink-muted)] tabular-nums"
      >
        Play a string...
      </span>
    </div>
  );
}
