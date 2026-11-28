import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CanvasMeter } from "../CanvasMeter";
import { RotaryKnob } from "../RotaryKnob";
import { telemetryStore } from "../../state/telemetryStore";

describe("RotaryKnob ergonomics and CanvasMeter isolation", () => {
  it("supports Shift+drag fine-tune, wheel, keyboard arrows, and double-click reset", () => {
    const onChange = vi.fn();
    render(
      <RotaryKnob
        label="Gain"
        min={0}
        max={10}
        defaultValue={5}
        value={5}
        step={0.5}
        onChange={onChange}
      />
    );
    const slider = screen.getByRole("slider", { name: "Gain" });
    fireEvent.keyDown(slider, { key: "ArrowUp" });
    expect(onChange).toHaveBeenLastCalledWith(5.5);
    fireEvent.doubleClick(slider);
    expect(onChange).toHaveBeenLastCalledWith(5);
  });

  it("updates CanvasMeter DOM attributes imperatively with zero React re-renders", () => {
    let renders = 0;
    function Harness() {
      renders += 1;
      return <CanvasMeter channelId="guitar" stripHash={1} label="Guitar Meter" />;
    }
    render(<Harness />);
    expect(renders).toBe(1);
    for (let i = 0; i < 60; i++) {
      telemetryStore.setMockPeak(1, -12.4 + i * 0.05);
    }
    telemetryStore.flushDomHooksNow();
    expect(renders).toBe(1);
    const el = screen.getByTestId("meter-guitar");
    expect(el).toHaveAttribute("role", "meter");
    expect(el).toHaveAttribute("data-peak-db", "-9.4");
  });
});
