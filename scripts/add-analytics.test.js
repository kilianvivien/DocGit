import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { addAnalytics } from "./add-analytics.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const page = read("../web/index.html");

test("only the Vercel build adds analytics, once and from the site itself", () => {
  assert.doesNotMatch(page, /_vercel/);
  assert.doesNotMatch(read("../package.json"), /add-analytics/);
  assert.match(
    read("../vercel-build.sh"),
    /npm run build\n(#.*\n)*node scripts\/add-analytics\.js/,
  );
  const built = addAnalytics(page);
  assert.equal(built.split('src="/_vercel/insights/script.js"').length, 2);
  assert.ok(built.indexOf("_vercel") < built.indexOf("</head>"));
  assert.equal(addAnalytics(built), built);
});

test("a page without a head stops the build", () => {
  assert.throws(() => addAnalytics("<p>"), /<\/head>/);
});
