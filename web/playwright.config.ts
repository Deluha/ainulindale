import { defineConfig } from "@playwright/test";

// Cloud sessions only have Chromium. The automatic checks run all three.
const browsers = process.env.CI ? (["chromium", "firefox", "webkit"] as const) : (["chromium"] as const);
// In a folder of its site, as on GitHub Pages.
const site = "http://127.0.0.1:4173/dist/";

const options = {
  chromium: {},
  // The machines that run the checks have no graphics card. Firefox then needs a screen and
  // some persuasion to draw.
  firefox: { headless: false, firefoxUserPrefs: { "webgl.force-enabled": true } },
  webkit: {},
};

export default defineConfig({
  testDir: "tests",
  forbidOnly: !!process.env.CI,
  // Songs are sung in real time.
  timeout: 200_000,
  fullyParallel: true,
  // Drawing without a graphics card keeps the machine busy, and singing can't wait.
  workers: process.env.CI ? 2 : 3,
  use: { baseURL: site, actionTimeout: 15_000 },
  webServer: {
    command: "node build.mjs --serve --root .",
    url: site,
    reuseExistingServer: false,
  },
  projects: browsers.map((browserName) => ({
    name: browserName,
    use: { browserName, launchOptions: options[browserName] },
    // One Firefox window would cover another, and a covered window stops drawing.
    workers: browserName === "firefox" ? 1 : undefined,
  })),
});
