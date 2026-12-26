// The answers of an agent use a little Markdown. This shows the usual part of it as elements of the
// page. Nothing in an answer can become HTML, load a picture or run.

const safe = /^(https?:\/\/|mailto:)[^\s]+$/i;
function inline(text: string): (Node | string)[] {
  const out: (Node | string)[] = [];
  const rule =
    /`([^`\n]+)`|\*\*([^\n]+?)\*\*|__([^\n]+?)__|\*([^*\n]+?)\*|(?<![\w])_([^_\n]+?)_(?![\w])|~~([^\n]+?)~~|\[([^\]\n]+)\]\(([^)\s]+)\)/;
  let rest = text;
  for (let hit; (hit = rule.exec(rest)); ) {
    if (hit.index) out.push(rest.slice(0, hit.index));
    rest = rest.slice(hit.index + hit[0].length);
    const [, code, strong, strong2, em, em2, gone, label, to] = hit;
    if (code !== undefined) out.push(make("code", [code]));
    else if (label !== undefined) {
      if (!safe.test(to)) out.push(...inline(label));
      else {
        const a = make("a", inline(label));
        Object.assign(a, { href: to, target: "_blank", title: to });
        a.rel = "noopener noreferrer";
        out.push(a);
      }
    } else if (gone !== undefined) out.push(make("del", inline(gone)));
    else if (strong ?? strong2)
      out.push(make("strong", inline(strong ?? strong2)));
    else out.push(make("em", inline(em ?? em2)));
  }
  if (rest) out.push(rest);
  return out;
}
function make<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  inside: (Node | string)[],
) {
  const element = document.createElement(tag);
  element.append(...inside);
  return element;
}
const cells = (line: string) =>
  line
    .trim()
    .replace(/^\||\|$/g, "")
    .split(/(?<!\\)\|/)
    .map((cell) => cell.trim());

export function markdown(text: string): HTMLElement[] {
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const out: HTMLElement[] = [];
  let at = 0;
  while (at < lines.length) {
    const line = lines[at];
    if (!line.trim()) {
      at++;
      continue;
    }
    const fence = /^\s*(```|~~~)/.exec(line);
    if (fence) {
      const code: string[] = [];
      while (++at < lines.length && !lines[at].trim().startsWith(fence[1]))
        code.push(lines[at]);
      at++;
      out.push(make("pre", [make("code", [code.join("\n")])]));
      continue;
    }
    const title = /^(#{1,6})\s+(.*)$/.exec(line);
    if (title) {
      out.push(make("h4", inline(title[2].replace(/\s#+$/, ""))));
      at++;
      continue;
    }
    if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) {
      out.push(make("hr", []));
      at++;
      continue;
    }
    if (line.includes("|") && /^[\s|:-]*-[\s|:-]*$/.test(lines[at + 1] ?? "")) {
      const table = document.createElement("table");
      const row = (line: string, tag: "th" | "td") =>
        make(
          "tr",
          cells(line).map((cell) => make(tag, inline(cell))),
        );
      table.append(row(line, "th"));
      at += 2;
      while (at < lines.length && lines[at].includes("|"))
        table.append(row(lines[at++], "td"));
      const wrap = make("div", [table]);
      wrap.className = "wide";
      out.push(wrap);
      continue;
    }
    if (/^\s*>/.test(line)) {
      const quote: string[] = [];
      while (at < lines.length && /^\s*>/.test(lines[at]))
        quote.push(lines[at++].replace(/^\s*>\s?/, ""));
      out.push(make("blockquote", markdown(quote.join("\n"))));
      continue;
    }
    const item = /^(\s*)([-*+]|\d+[.)])\s+/.exec(line);
    if (item) {
      const deep = item[1].length;
      const list = make(/\d/.test(item[2]) ? "ol" : "ul", []);
      if (list instanceof HTMLOListElement) list.start = parseInt(item[2]);
      while (at < lines.length) {
        const next = /^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(lines[at]);
        if (!next || next[1].length < deep) break;
        // What is further in belongs to this entry.
        const part = [next[3]];
        const inner = next[1].length + next[2].length + 1;
        while (
          ++at < lines.length &&
          (/^\s+\S/.test(lines[at])
            ? /^\s*/.exec(lines[at])![0].length > deep
            : false)
        )
          part.push(
            lines[at].slice(Math.min(inner, /^\s*/.exec(lines[at])![0].length)),
          );
        const parts = markdown(part.join("\n"));
        list.append(
          make(
            "li",
            parts.flatMap((p, i) =>
              !i && p.tagName === "P" ? [...p.childNodes] : [p],
            ),
          ),
        );
      }
      out.push(list);
      continue;
    }
    const words: string[] = [];
    while (
      at < lines.length &&
      lines[at].trim() &&
      (!words.length ||
        !/^\s*(```|~~~|#{1,6}\s|>|[-*+]\s|\d+[.)]\s)/.test(lines[at]))
    )
      words.push(lines[at++]);
    const p = document.createElement("p");
    words.forEach((line, i) => {
      if (i) p.append(document.createElement("br"));
      p.append(...inline(line));
    });
    out.push(p);
  }
  return out;
}
