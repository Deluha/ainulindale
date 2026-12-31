import { defineConfig } from "@playwright/test";

// Cloud sessions only have Chromium. The automatic checks run all three.
const browsers = process.env.CI ? (["chromium", "firefox", "webkit"] as const) : (["chromium"] as const);

export default defineConfig({
  testDir: "tests",
  forbidOnly: !!process.env.CI,
  timeout: 120_000,
  projects: browsers.map((browserName) => ({ name: browserName, use: { browserName } })),
});
