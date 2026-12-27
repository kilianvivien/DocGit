// Serve dist/ with the headers of vercel.json, so that the tests run under the deployed rules.
import { createReadStream, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";

const root = new URL("../dist", import.meta.url).pathname;
const { headers } = JSON.parse(
  readFileSync(new URL("../vercel.json", import.meta.url)),
);
const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".ico": "image/x-icon",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
};
export const serve = () =>
  createServer((request, response) => {
    for (const { key, value } of headers[0].headers)
      response.setHeader(key, value);
    try {
      const path = normalize(new URL(request.url, "http://localhost").pathname);
      const file = join(root, path === "/" ? "index.html" : path);
      if (!statSync(file).isFile()) throw new Error("not a file");
      response.setHeader("Content-Type", types[extname(file)] ?? "text/plain");
      createReadStream(file).pipe(response);
    } catch {
      response.writeHead(404).end();
    }
  });

if (import.meta.main)
  serve().listen(Number(process.argv[2] ?? 4173), "127.0.0.1");
