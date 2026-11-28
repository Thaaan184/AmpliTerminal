import { useCallback, useEffect, useRef } from "react";
import { useAppStore } from "../state/appStore";

const TAP_RESET_MS = 2500;
const MIN_DELAY_MS = 40;
const MAX_DELAY_MS = 1200;

export function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
    return true;
  }
  if (target.isContentEditable) {
    return true;
  }
  return target.closest('[contenteditable="true"]') !== null;
}

export function useTapTempo() {
  const setRigParam = useAppStore((s) => s.setRigParam);
  const tapsRef = useRef<number[]>([]);

  return useCallback(
    (nowMs?: number) => {
      const now = nowMs ?? performance.now();
      const prev = tapsRef.current;
      if (prev.length > 0 && now - prev[prev.length - 1] > TAP_RESET_MS) {
        tapsRef.current = [now];
        return null;
      }
      const next = [...prev, now].slice(-5);
      tapsRef.current = next;
      if (next.length < 2) {
        return null;
      }
      let sum = 0;
      for (let i = 1; i < next.length; i += 1) {
        sum += next[i] - next[i - 1];
      }
      const avg = Math.round(sum / (next.length - 1));
      const clamped = Math.max(MIN_DELAY_MS, Math.min(MAX_DELAY_MS, avg));
      void setRigParam("delay_time_ms", "DelayTimeMs", clamped);
      return clamped;
    },
    [setRigParam],
  );
}

export function useHotkeys() {
  const triggerTap = useTapTempo();

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (isEditableElement(e.target)) return;

      const state = useAppStore.getState();
      const key = e.key.toLowerCase();

      if (e.key === "Escape") {
        if (state.activeDrawer !== "none") {
          e.preventDefault();
          state.setDrawer("none");
          return;
        }
        if (state.tunerOpen) {
          e.preventDefault();
          state.setTunerOpen(false);
        }
        return;
      }

      if (key === "t") {
        e.preventDefault();
        state.setTunerOpen(!state.tunerOpen);
        return;
      }

      if (e.code === "Space") {
        e.preventDefault();
        void state.backingTogglePlay();
        return;
      }

      if (key === "m") {
        e.preventDefault();
        const cur = state.engine?.guitar_routing;
        if (cur) {
          void state.setRouting("Guitar", { ...cur, mute: !cur.mute });
        }
        return;
      }

      if (key === "r") {
        e.preventDefault();
        void state.toggleRecord();
        return;
      }

      if (key === "d") {
        e.preventDefault();
        triggerTap();
        return;
      }

      if (e.key >= "1" && e.key <= "5") {
        const idx = Number(e.key) - 1;
        const preset = state.presets[idx];
        if (preset) {
          e.preventDefault();
          void state.loadPreset(preset.id);
        }
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [triggerTap]);
}
