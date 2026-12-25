// Serve only the fixture assets, in a disposable browser profile on loopback.
import { createServer } from "node:http";
import {
  readFileSync,
  readdirSync,
  mkdtempSync,
  rmSync,
  existsSync,
} from "node:fs";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { tmpdir } from "node:os";
import { join, extname } from "node:path";
import { chromium, firefox, webkit } from "@playwright/test";

const engine = process.argv[2] ?? "chromium";
const engines = { chromium, firefox, webkit };
if (!Object.hasOwn(engines, engine))
  throw Error("Choose chromium, firefox or webkit");
const sqlite = "node_modules/@sqlite.org/sqlite-wasm/dist";
const assets = new Map([
  [
    "/",
    Buffer.from(
      '<!doctype html><link rel="icon" href="data:,"><script type="module" src="./page.js"></script>',
    ),
  ],
]);
for (const name of ["worker.js", "page.js", "head.txt"])
  assets.set("/" + name, readFileSync("bench/" + name));
assets.set(
  "/storage.wasm",
  readFileSync("target/wasm32-unknown-unknown/release/examples/storage.wasm"),
);
for (const name of readdirSync(sqlite).filter(
  (n) => /\.(m?js|wasm)$/.test(n) && n !== "node.mjs",
)) {
  assets.set("/sqlite/" + name, readFileSync(join(sqlite, name)));
}
const sizes = new Map();
const report = Promise.withResolvers();
const server = createServer((req, res) => {
  if (
    req.method === "POST" &&
    req.url === "/result" &&
    req.headers.origin === url
  ) {
    let body = "";
    req.on("data", (chunk) => (body += chunk));
    req.on("end", () => {
      res.end();
      report.resolve(body);
    });
    return;
  }
  const asset = assets.get(req.url);
  if (!asset) {
    res.writeHead(404).end();
    return;
  }
  sizes.set(req.url, asset.length);
  const mime = {
    ".wasm": "application/wasm",
    ".js": "text/javascript",
    ".mjs": "text/javascript",
    ".txt": "text/plain",
  };
  res.setHeader("Content-Type", mime[extname(req.url)] ?? "text/html");
  res.setHeader("Cache-Control", "private, max-age=600");
  res.end(asset);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const url = "http://127.0.0.1:" + server.address().port;
const timeout = setTimeout(
  () => report.reject(Error("Benchmark timed out")),
  180000,
);
let browser, child, profile;
try {
  if (engine === "firefox" && process.env.DOCGIT_FIREFOX) {
    profile = mkdtempSync(join(tmpdir(), "docgit-firefox-"));
    child = spawn(
      process.env.DOCGIT_FIREFOX,
      ["-headless", "-no-remote", "-profile", profile, url],
      {
        stdio: "inherit",
        env: { ...process.env, HOME: profile, XDG_CACHE_HOME: profile },
      },
    );
    child.on("error", report.reject);
    child.on("exit", () =>
      report.reject(Error("Firefox exited before reporting")),
    );
  } else {
    const executablePath =
      engine === "chromium"
        ? process.env.DOCGIT_BROWSER ||
          (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined)
        : undefined;
    browser = await engines[engine].launchPersistentContext("", {
      executablePath,
    });
    const page = await browser.newPage();
    page.on("pageerror", report.reject);
    page.on("console", (m) => {
      if (m.type() === "error") console.error(m.text());
    });
    await page.goto(url);
  }
  const {
    commits,
    opens,
    error,
    browser: agent,
    sqlite: version,
    databaseBytes,
  } = JSON.parse(await report.promise);
  if (error) throw Error(error);
  if (
    commits.length !== 500 ||
    opens.length !== 30 ||
    ![...commits, ...opens].every((n) => Number.isFinite(n) && n >= 0)
  )
    throw Error("Incomplete benchmark");
  const p95 = (values) =>
    values.sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1];
  const commitMs = p95(commits),
    openMs = p95(opens);
  const appBytes = [
    "index.html",
    "style.css",
    "editor.css",
    "app.js",
    "projects-worker.js",
    "docgit_core.wasm",
  ].reduce((total, name) => total + readFileSync("dist/" + name).length, 0);
  const downloadBytes =
    appBytes + [...sizes.values()].reduce((a, b) => a + b, 0);
  const passed = commitMs < 200 && openMs <= 2000 && downloadBytes < 5000000;
  console.log(
    JSON.stringify(
      {
        agent,
        version,
        databaseBytes,
        commitP95Ms: Number(commitMs.toFixed(2)),
        openP95Ms: Number(openMs.toFixed(2)),
        downloadBytes,
        passed,
      },
      null,
      2,
    ),
  );
  if (!passed) process.exitCode = 1;
} finally {
  clearTimeout(timeout);
  if (child?.pid && child.exitCode === null && child.kill())
    await once(child, "exit");
  if (profile) rmSync(profile, { recursive: true, force: true });
  await browser?.close();
  server.close();
}
