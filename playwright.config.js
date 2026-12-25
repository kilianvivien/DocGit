import { defineConfig } from "@playwright/test";
import { existsSync } from "node:fs";

const url = "http://127.0.0.1:4174";
export default defineConfig({
  testDir: "./tests",
  webServer: {
    command: "python3 -m http.server 4174 --bind 127.0.0.1 --directory dist",
    url,
  },
  use: {
    baseURL: url,
    launchOptions: existsSync("/usr/bin/chromium")
      ? { executablePath: "/usr/bin/chromium" }
      : {},
  },
});
