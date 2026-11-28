import { expect, test } from "@playwright/test";

test.describe("AmpliTerminal Desktop UI E2E", () => {
  test("boots Idle, starts engine, switches to WASAPI Exclusive, verifies Canvas telemetry, hotkeys, and zero console errors", async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));
    page.on("console", (msg) => {
      if (msg.type() === "error") {
        errors.push(`console.error: ${msg.text()}`);
      }
    });

    await page.goto("/");

    // 1. Cold start boots Idle
    await expect(page.getByTestId("engine-status-badge")).toHaveText("IDLE");
    await expect(page.getByTestId("direct-monitor-hint")).toBeVisible();
    await page.getByTestId("dismiss-direct-monitor-hint").click();
    await expect(page.getByTestId("direct-monitor-hint")).toHaveCount(0);

    // 2. Start engine -> EXCL or SHARED
    await page.getByTestId("engine-power-btn").click();
    await expect(page.getByTestId("engine-status-badge")).toHaveText(/EXCL|SHARED/);

    // 3. Add SystemLoopback strip, then switch to WASAPI Exclusive
    await page.getByLabel("Line Type").selectOption("SystemLoopback");
    await page.getByTestId("add-line-btn").click();
    await expect(page.getByTestId("mixer-deck")).toContainText("ASRC");

    await page.getByRole("button", { name: "Multi-App" }).click();
    await expect(page.getByTestId("engine-status-badge")).toHaveText("SHARED");

    await page.getByRole("button", { name: "WASAPI Exclusive" }).click();
    await expect(page.getByTestId("engine-status-badge")).toHaveText("EXCL");
    await expect(page.getByTestId("mixer-deck")).toContainText("PAUSED (EXCL)");
    await expect(page.getByTestId("bus-b-master")).toContainText("ACTIVE");

    // 4. Canvas metering & tuner numeric telemetry hooks
    const guitarMeter = page.getByTestId("meter-guitar");
    await expect(guitarMeter).toBeVisible();
    await expect(guitarMeter).toHaveAttribute("aria-valuenow", /.+/);
    await expect(guitarMeter).toHaveAttribute("data-peak-db", /.+/);

    // 5. Hotkeys: T opens tuner, R toggles REC, D tap tempo, 1-5 presets, ignored inside input
    await page.keyboard.press("t");
    const tuner = page.getByTestId("tuner-display");
    await expect(tuner).toBeVisible();
    await expect(tuner).toHaveAttribute("data-cents", /.+/);

    await page.keyboard.press("r");
    await expect(page.getByTestId("rec-wav-btn")).toContainText("STOP REC");
    await page.keyboard.press("r");
    await expect(page.getByTestId("rec-wav-btn")).toContainText("REC WAV");

    // Focus text input and press 't' -> tuner must stay open (not toggled)
    const backingInput = page.getByLabel("Backing Track WAV Path");
    await backingInput.focus();
    await page.keyboard.press("t");
    await expect(tuner).toBeVisible();
    await backingInput.blur();

    // Escape closes tuner
    await page.keyboard.press("Escape");
    await expect(tuner).toHaveCount(0);

    // 6. Open Audio Settings drawer and verify mode honesty text
    await page.getByTestId("open-settings-drawer").click();
    const settingsDrawer = page.getByTestId("audio-settings-drawer");
    await expect(settingsDrawer).toBeVisible();
    await expect(settingsDrawer).toContainText("Shared ASRC");
    await page.getByTestId("close-settings-drawer").click();

    // 7. Oversampling selector X4
    await page.getByTestId("os-X4").click();
    await expect(page.getByTestId("os-X4")).toHaveAttribute("aria-pressed", "true");

    expect(errors).toEqual([]);
  });

  for (const vp of [
    { width: 1440, height: 900 },
    { width: 1280, height: 720 },
    { width: 1024, height: 768 },
    { width: 768, height: 900 },
  ]) {
    test(`zero document horizontal overflow and >=44x44px rotary knobs at ${vp.width}x${vp.height}`, async ({
      page,
    }) => {
      await page.setViewportSize(vp);
      await page.goto("/");
      await expect(page.getByTestId("signal-chain-deck")).toBeVisible();

      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      expect(overflow.scrollWidth).toBeLessThanOrEqual(overflow.innerWidth);

      const firstKnob = page.locator('[role="slider"][aria-label="Gain"]').first();
      const box = await firstKnob.boundingBox();
      expect(box).not.toBeNull();
      expect(box!.width).toBeGreaterThanOrEqual(44);
      expect(box!.height).toBeGreaterThanOrEqual(44);
    });
  }
});
