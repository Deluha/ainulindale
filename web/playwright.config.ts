import { defineConfig } from "@playwright/test";

// Cloud sessions only have Chromium. The automatic checks run all three.
const browsers = process.env.CI ? (["chromium", "firefox", "webkit"] as const) : (["chromium"] as const);
const port = 4173;

const options = {
  chromium: {},
  // The machines that run the checks have no graphics card. Without this, Firefox won't draw.
  firefox: { firefoxUserPrefs: { "webgl.force-enabled": true, "webgl.disable-fail-if-major-performance-caveat": true } },
  webkit: {},
};

export default defineConfig({
  testDir: "tests",
  forbidOnly: !!process.env.CI,
  // Songs are sung in real time.
  timeout: 200_000,
  fullyParallel: true,
  workers: 3,
  use: { baseURL: `http://127.0.0.1:${port}/` },
  webServer: {
    command: `node build.mjs --serve --port ${port}`,
    url: `http://127.0.0.1:${port}/`,
    reuseExistingServer: false,
  },
  projects: browsers.map((browserName) => ({ name: browserName, use: { browserName, launchOptions: options[browserName] } })),
});
