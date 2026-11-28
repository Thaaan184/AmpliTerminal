import React, { useRef, useState } from "react";

interface ChannelFaderProps {
  label: string;
  valueDb: number;
  disabled?: boolean;
  onChange: (nextDb: number) => void;
}

export function ChannelFader({ label, valueDb, disabled = false, onChange }: ChannelFaderProps) {
  const [dragging, setDragging] = useState(false);
  const trackRef = useRef<HTMLDivElement | null>(null);

  const MIN = -60;
  const MAX = 12;

  const updateFromClientY = (clientY: number) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = 1 - Math.min(1, Math.max(0, (clientY - rect.top) / rect.height));
    const raw = MIN + ratio * (MAX - MIN);
    // Gentle 0 dB unity detent snap within 0.6 dB
    const snapped = Math.abs(raw) < 0.6 ? 0.0 : Math.round(raw * 2) / 2;
    onChange(snapped);
  };

  const norm = (valueDb - MIN) / (MAX - MIN);
  const unityNorm = (0 - MIN) / (MAX - MIN);

  return (
    <div className="flex flex-col items-center gap-1 select-none">
      <div
        ref={trackRef}
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label={label}
        aria-orientation="vertical"
        aria-valuemin={MIN}
        aria-valuemax={MAX}
        aria-valuenow={valueDb}
        aria-valuetext={`${valueDb.toFixed(1)} dB`}
        onPointerDown={(e) => {
          if (disabled) return;
          e.preventDefault();
          e.currentTarget.setPointerCapture(e.pointerId);
          setDragging(true);
          updateFromClientY(e.clientY);
        }}
        onPointerMove={(e) => {
          if (!dragging || disabled) return;
          updateFromClientY(e.clientY);
        }}
        onPointerUp={(e) => {
          if (!dragging) return;
          setDragging(false);
          if (e.currentTarget.hasPointerCapture(e.pointerId)) {
            e.currentTarget.releasePointerCapture(e.pointerId);
          }
        }}
        onDoubleClick={() => {
          if (!disabled) onChange(0);
        }}
        onWheel={(e) => {
          if (disabled) return;
          e.preventDefault();
          const step = e.shiftKey ? 0.5 : 1.5;
          const next = Math.min(MAX, Math.max(MIN, valueDb + (e.deltaY < 0 ? step : -step)));
          onChange(Number(next.toFixed(1)));
        }}
        onKeyDown={(e) => {
          if (disabled) return;
          if (e.key === "ArrowUp" || e.key === "ArrowRight") {
            e.preventDefault();
            onChange(Math.min(MAX, valueDb + 1));
          } else if (e.key === "ArrowDown" || e.key === "ArrowLeft") {
            e.preventDefault();
            onChange(Math.max(MIN, valueDb - 1));
          } else if (e.key === "Enter" || e.key === "Delete") {
            e.preventDefault();
            onChange(0);
          }
        }}
        className={`relative h-24 w-6 rounded-[6px] border border-[var(--color-border)] bg-[var(--color-recessed)] ${
          disabled ? "opacity-45 cursor-not-allowed" : "cursor-ns-resize"
        }`}
      >
        {/* 0 dB unity detent tick */}
        <div
          className="pointer-events-none absolute left-0 right-0 h-[1px] bg-[var(--color-border-strong)]"
          style={{ bottom: `${unityNorm * 100}%` }}
        />
        {/* Fader cap */}
        <div
          className={`pointer-events-none absolute left-0.5 right-0.5 h-3 -translate-y-1/2 rounded-[4px] border ${
            valueDb === 0
              ? "border-[var(--color-primary)] bg-[var(--color-ink)]"
              : "border-[var(--color-border-strong)] bg-[var(--color-ink)]"
          }`}
          style={{ bottom: `calc(${norm * 100}% - 6px)` }}
        />
      </div>
      <span className="font-mono text-[10px] text-[var(--color-ink-muted)] tabular-nums">
        {valueDb > 0 ? `+${valueDb.toFixed(1)}` : valueDb.toFixed(1)}
      </span>
    </div>
  );
}
