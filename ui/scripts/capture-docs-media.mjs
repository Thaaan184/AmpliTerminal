import { chromium } from "@playwright/test";
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const uiDir = path.resolve(__dirname, "..");
const repoDir = path.resolve(uiDir, "..");
const mediaDir = path.join(repoDir, "docs", "media");
const tempVideoDir = path.join(uiDir, "test-results", "walkthrough-video");

fs.mkdirSync(mediaDir, { recursive: true });
fs.mkdirSync(tempVideoDir, { recursive: true });

async function waitForServer(url, timeoutMs = 15000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    try {
      const res = await fetch(url);
      if (res.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error(`Timed out waiting for ${url}`);
}

const viteBin = path.join(uiDir, "node_modules", "vite", "bin", "vite.js");
const server = spawn(process.execPath, [viteBin, "preview", "--port", "4174", "--host", "127.0.0.1"], {
  cwd: uiDir,
  stdio: "ignore",
});

try {
  const url = "http://127.0.0.1:4174";
  await waitForServer(url);

  const browser = await chromium.launch({ headless: true });

  // 1. Capture 1280x720 main rig + interactive walkthrough video
  const videoCtx = await browser.newContext({
    viewport: { width: 1280, height: 720 },
    recordVideo: { dir: tempVideoDir, size: { width: 1280, height: 720 } },
  });
  const page = await videoCtx.newPage();
  await page.goto(url);
  await page.waitForSelector('[data-testid="engine-status-badge"]');
  await page.waitForTimeout(450);

  // Start engine (EXCL)
  await page.getByTestId("engine-power-btn").click();
  await page.waitForTimeout(500);

  // Dismiss Direct Monitor Check
  await page.getByTestId("dismiss-direct-monitor-hint").click();
  await page.waitForTimeout(350);

  // Toggle Tuner (T)
  await page.keyboard.press("t");
  await page.waitForTimeout(700);
  await page.screenshot({ path: path.join(mediaDir, "01-main-rig-1280.png") });

  // Switch Oversampling 4x
  await page.getByTestId("os-X4").click();
  await page.waitForTimeout(450);

  // Switch Preset [2]
  await page.keyboard.press("2");
  await page.waitForTimeout(500);

  // Close Tuner
  await page.keyboard.press("Escape");
  await page.waitForTimeout(350);

  // Add SystemLoopback line -> PAUSED (EXCL)
  await page.getByLabel("Line Type").selectOption("SystemLoopback");
  await page.getByTestId("add-line-btn").click();
  await page.waitForTimeout(600);

  // Toggle REC WAV (R)
  await page.keyboard.press("r");
  await page.waitForTimeout(650);
  await page.keyboard.press("r");
  await page.waitForTimeout(400);

  // Open Preset & Cab IR Drawer
  await page.getByTestId("open-preset-drawer").click();
  await page.waitForTimeout(550);
  await page.screenshot({ path: path.join(mediaDir, "03-preset-ir-drawer.png") });
  await page.getByTestId("close-preset-drawer").click();
  await page.waitForTimeout(350);

  // Open Audio Settings Drawer
  await page.getByTestId("open-settings-drawer").click();
  await page.waitForTimeout(550);
  await page.screenshot({ path: path.join(mediaDir, "04-audio-settings.png") });
  await page.getByTestId("close-settings-drawer").click();
  await page.waitForTimeout(400);

  const videoPath = await page.video()?.path();
  await videoCtx.close();

  if (videoPath && fs.existsSync(videoPath)) {
    fs.copyFileSync(videoPath, path.join(mediaDir, "ampliterminal-walkthrough.webm"));
  }

  // 2. Capture 1440x900 full dual-workspace rig + mixer
  const wideCtx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const widePage = await wideCtx.newPage();
  await widePage.goto(url);
  await widePage.getByTestId("engine-power-btn").click();
  await widePage.getByTestId("dismiss-direct-monitor-hint").click();
  await widePage.keyboard.press("t");
  await widePage.waitForTimeout(500);
  await widePage.screenshot({ path: path.join(mediaDir, "02-wide-1440.png") });
  await wideCtx.close();

  // 3. Capture 768x900 narrow viewport switched to Mixer tab
  const narrowCtx = await browser.newContext({ viewport: { width: 768, height: 900 } });
  const narrowPage = await narrowCtx.newPage();
  await narrowPage.goto(url);
  await narrowPage.getByTestId("engine-power-btn").click();
  await narrowPage.getByRole("tab", { name: "Mixer" }).click();
  await narrowPage.waitForTimeout(450);
  await narrowPage.screenshot({ path: path.join(mediaDir, "05-narrow-mixer.png") });
  await narrowCtx.close();

  await browser.close();
  console.log("Captured 5 screenshots and walkthrough video in docs/media/");
} finally {
  server.kill();
}
