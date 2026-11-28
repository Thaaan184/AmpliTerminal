import { useEffect, useRef } from "react";
import { METER_FLAG_CLIPPED } from "../bridge/telemetryDecoder";
import { telemetryStore } from "../state/telemetryStore";

interface CanvasMeterProps {
  channelId: string;
  stripHash: number;
  label: string;
}

export function CanvasMeter({ channelId, stripHash, label }: CanvasMeterProps) {
  const wrapperRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const peakHoldRef = useRef<number>(-60);

  useEffect(() => {
    const updateAttrs = () => {
      const el = wrapperRef.current;
      if (!el) return;
      const m = telemetryStore.getMeter(stripHash);
      const peak = m ? Math.max(-60, Math.min(0, m.peakLDb)) : -60;
      const rms = m ? Math.max(-60, Math.min(0, m.rmsLDb)) : -60;
      const clipped = m ? (m.statusFlags & METER_FLAG_CLIPPED) !== 0 : false;
      el.setAttribute("aria-valuenow", peak.toFixed(1));
      el.setAttribute("data-peak-db", peak.toFixed(1));
      el.setAttribute("data-rms-db", rms.toFixed(1));
      el.setAttribute("data-clipped", clipped ? "true" : "false");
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
        const m = telemetryStore.getMeter(stripHash);
        const pkL = m ? Math.max(-60, Math.min(0, m.peakLDb)) : -60;
        const pkR = m ? Math.max(-60, Math.min(0, m.peakRDb)) : -60;

        const maxPk = Math.max(pkL, pkR);
        if (maxPk > peakHoldRef.current) {
          peakHoldRef.current = maxPk;
        } else {
          peakHoldRef.current = Math.max(-60, peakHoldRef.current - 0.35);
        }

        ctx.fillStyle = "#08090B";
        ctx.fillRect(0, 0, w, h);

        const normL = (pkL + 60) / 60;
        const normR = (pkR + 60) / 60;
        const barW = Math.floor((w - 3) / 2);

        const drawBar = (x: number, norm: number) => {
          const barH = Math.round(norm * h);
          const y = h - barH;
          if (barH <= 0) return;
          const grad = ctx.createLinearGradient(0, h, 0, 0);
          grad.addColorStop(0, "#34D399");
          grad.addColorStop(0.75, "#F59E0B");
          grad.addColorStop(0.95, "#F87171");
          ctx.fillStyle = grad;
          ctx.fillRect(x, y, barW, barH);
        };

        drawBar(0, normL);
        drawBar(barW + 3, normR);

        // Peak hold line
        const holdY = Math.round((1 - (peakHoldRef.current + 60) / 60) * h);
        if (peakHoldRef.current > -59) {
          ctx.fillStyle = peakHoldRef.current > -1 ? "#F87171" : "#F4F4F5";
          ctx.fillRect(0, Math.max(0, Math.min(h - 2, holdY)), w, 1.5);
        }
      }
      rafId = window.requestAnimationFrame(draw);
    };

    rafId = window.requestAnimationFrame(draw);
    return () => {
      unreg();
      window.cancelAnimationFrame(rafId);
    };
  }, [stripHash]);

  return (
    <div
      ref={wrapperRef}
      data-testid={`meter-${channelId}`}
      role="meter"
      aria-label={label}
      aria-valuemin={-60}
      aria-valuemax={0}
      aria-valuenow={-60}
      data-peak-db="-60.0"
      data-rms-db="-60.0"
      data-clipped="false"
      className="h-24 w-3.5 overflow-hidden rounded-[4px] border border-[var(--color-border)] bg-[var(--color-canvas)]"
    >
      <canvas ref={canvasRef} width={14} height={96} className="block h-full w-full" />
    </div>
  );
}
