import React, { useRef, useState } from "react";

interface RotaryKnobProps {
  label: string;
  min: number;
  max: number;
  value: number;
  defaultValue: number;
  step?: number;
  unit?: string;
  disabled?: boolean;
  formatValue?: (v: number) => string;
  onChange: (next: number) => void;
}

export function RotaryKnob({
  label,
  min,
  max,
  value,
  defaultValue,
  step = 0.01,
  unit = "",
  disabled = false,
  formatValue,
  onChange,
}: RotaryKnobProps) {
  const [dragging, setDragging] = useState(false);
  const [resetFlash, setResetFlash] = useState(false);
  const dragStartRef = useRef<{ y: number; val: number } | null>(null);

  const clampAndSnap = (v: number) => {
    const clamped = Math.min(max, Math.max(min, v));
    const snapped = Math.round((clamped - min) / step) * step + min;
    return Number(Math.min(max, Math.max(min, snapped)).toFixed(4));
  };

  const norm = max === min ? 0 : (value - min) / (max - min);
  const angleDeg = -135 + norm * 270;
  const display = formatValue ? formatValue(value) : `${value.toFixed(step >= 1 ? 0 : 2)}${unit}`;

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (disabled) return;
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    dragStartRef.current = { y: e.clientY, val: value };
    setDragging(true);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragging || !dragStartRef.current || disabled) return;
    const dy = dragStartRef.current.y - e.clientY;
    const sweepPx = e.shiftKey ? 750 : 150;
    const delta = (dy / sweepPx) * (max - min);
    onChange(clampAndSnap(dragStartRef.current.val + delta));
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragging) return;
    setDragging(false);
    dragStartRef.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
  };

  const handleDoubleClick = () => {
    if (disabled) return;
    onChange(clampAndSnap(defaultValue));
    setResetFlash(true);
    window.setTimeout(() => setResetFlash(false), 250);
  };

  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    if (disabled) return;
    e.preventDefault();
    const dir = e.deltaY < 0 ? 1 : -1;
    const mult = e.shiftKey ? 0.25 : 1;
    onChange(clampAndSnap(value + dir * step * mult));
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (disabled) return;
    const fine = e.shiftKey ? 0.25 : 1;
    if (e.key === "ArrowUp" || e.key === "ArrowRight") {
      e.preventDefault();
      onChange(clampAndSnap(value + step * fine));
    } else if (e.key === "ArrowDown" || e.key === "ArrowLeft") {
      e.preventDefault();
      onChange(clampAndSnap(value - step * fine));
    } else if (e.key === "Home") {
      e.preventDefault();
      onChange(clampAndSnap(min));
    } else if (e.key === "End") {
      e.preventDefault();
      onChange(clampAndSnap(max));
    } else if (e.key === "Enter" || e.key === "Delete") {
      e.preventDefault();
      handleDoubleClick();
    }
  };

  return (
    <div className="flex flex-col items-center gap-1 select-none">
      <div
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label={label}
        aria-valuemin={min}
        aria-valuemax={max}
        aria-valuenow={value}
        aria-valuetext={display}
        aria-disabled={disabled}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onDoubleClick={handleDoubleClick}
        onWheel={handleWheel}
        onKeyDown={handleKeyDown}
        className={`relative flex h-[44px] w-[44px] min-h-[44px] min-w-[44px] shrink-0 items-center justify-center rounded-full border transition-colors ${
          disabled
            ? "border-[var(--color-border)] bg-[var(--color-recessed)] opacity-45 cursor-not-allowed"
            : dragging
              ? "border-[var(--color-primary)] bg-[var(--color-recessed)] cursor-ns-resize"
              : "border-[var(--color-border-strong)] bg-[var(--color-recessed)] hover:border-[var(--color-ink-muted)] cursor-pointer"
        }`}
      >
        <svg viewBox="0 0 44 44" className="h-10 w-10 pointer-events-none" aria-hidden="true">
          {/* Outer arc track */}
          <circle
            cx="22"
            cy="22"
            r="17"
            fill="none"
            stroke="#282A30"
            strokeWidth="2.5"
            strokeDasharray="80 107"
            strokeDashoffset="-13.5"
            transform="rotate(135 22 22)"
          />
          {/* Inner hardware cap */}
          <circle cx="22" cy="22" r="13" fill="#17181C" stroke="#3A3D46" strokeWidth="1" />
          {/* Pointer tick */}
          <g transform={`rotate(${angleDeg} 22 22)`}>
            <line
              x1="22"
              y1="22"
              x2="22"
              y2="10.5"
              stroke={resetFlash ? "#34D399" : "#F59E0B"}
              strokeWidth="2.2"
              strokeLinecap="round"
            />
          </g>
        </svg>
        {resetFlash && (
          <span
            className="pointer-events-none absolute -top-4 rounded bg-[var(--color-elevated)] px-1 font-mono text-[9px] text-[var(--color-signal-ok)] border border-[var(--color-border)]"
            aria-hidden="true"
          >
            RST
          </span>
        )}
      </div>
      <span className="text-[11px] font-medium text-[var(--color-ink-muted)] leading-none">
        {label}
      </span>
      <span className="font-mono text-[10px] text-[var(--color-ink-subtle)] tabular-nums leading-none">
        {display}
      </span>
    </div>
  );
}
