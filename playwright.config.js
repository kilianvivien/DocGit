import { defineConfig } from "@playwright/test";
import { existsSync } from "node:fs";

const executablePath =
  process.env.DOCGIT_BROWSER ||
  (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
const url = "http://127.0.0.1:4174";
export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
  webServer: {
    command: "node tests/serve.js 4174",
    url,
  },
  use: {
    baseURL: url,
    // Without UTF-8, Chromium drops accented names of downloaded files.
    launchOptions: {
      executablePath,
      env: { ...process.env, LC_ALL: "C.UTF-8" },
    },
  },
});
