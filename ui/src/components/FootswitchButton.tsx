import { motion } from "motion/react";

interface FootswitchButtonProps {
  active: boolean;
  label: string;
  onToggle: () => void;
}

export function FootswitchButton({ active, label, onToggle }: FootswitchButtonProps) {
  return (
    <motion.button
      type="button"
      aria-pressed={active}
      aria-label={`${label} bypass`}
      onTap={onToggle}
      whileTap={{ scale: 0.96, y: 1 }}
      transition={{ type: "spring", stiffness: 600, damping: 32, mass: 0.8 }}
      className={`flex min-h-11 w-full items-center justify-between rounded-[6px] border px-2.5 text-[11px] font-semibold tracking-wide transition-colors ${
        active
          ? "border-[var(--color-primary)] bg-[var(--color-signal-warn-bg)] text-[var(--color-primary)]"
          : "border-[var(--color-border)] bg-[var(--color-recessed)] text-[var(--color-ink-muted)] hover:border-[var(--color-border-strong)] hover:text-[var(--color-ink)]"
      }`}
    >
      <span
        className={`h-2 w-2 rounded-full ${
          active ? "bg-[var(--color-primary)]" : "bg-[var(--color-border-strong)]"
        }`}
        aria-hidden="true"
      />
      <span className="font-mono text-[10px]">{active ? "ON" : "BYPASS"}</span>
    </motion.button>
  );
}
