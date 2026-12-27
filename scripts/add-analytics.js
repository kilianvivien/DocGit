// Add Vercel Web Analytics to the built page. Only vercel-build.sh runs this:
// the desktop apps take the same dist/ and must stay without it.
import { readFileSync, writeFileSync } from "node:fs";

// Vercel serves this path from the site itself, so the security rules allow it.
const tag = `<script defer src="/_vercel/insights/script.js"></script>`;

export function addAnalytics(html) {
  if (html.includes(tag)) return html;
  if (html.split("</head>").length !== 2)
    throw new Error("The page needs exactly one </head>");
  return html.replace("</head>", `  ${tag}\n  </head>`);
}

if (import.meta.main) {
  const page = new URL("../dist/index.html", import.meta.url);
  writeFileSync(page, addAnalytics(readFileSync(page, "utf8")));
}
