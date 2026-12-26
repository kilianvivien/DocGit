// The numbers of headings and lists. The core counts in the same way for the pages and for Word:
// see src/numbers.rs. Both are checked against the same document in the tests.

export type Counted = {
  kind: string;
  level?: number;
  numbered?: boolean;
  ordered?: boolean;
  form?: string | null;
};
export type Label = {
  text: string;
  /** It stands under the headings, such as 1.2, and not in a list of its own. */
  clause: boolean;
};

const letters = (n: number) =>
  String.fromCharCode(97 + ((n - 1) % 26)).repeat(Math.floor((n - 1) / 26) + 1);
function roman(n: number) {
  const signs: [number, string][] = [
    [1000, "m"],
    [900, "cm"],
    [500, "d"],
    [400, "cd"],
    [100, "c"],
    [90, "xc"],
    [50, "l"],
    [40, "xl"],
    [10, "x"],
    [9, "ix"],
    [5, "v"],
    [4, "iv"],
    [1, "i"],
  ];
  let out = "";
  for (const [value, sign] of signs) for (; n >= value; n -= value) out += sign;
  return out;
}

/** Give each block its label, in order. */
export function counter() {
  let articles = 0;
  let article = false;
  let headings = [0, 0, 0];
  const items = [0, 0, 0, 0];
  const forms = ["", "", "", ""];
  const under = (depth: number) => {
    const clauses = items
      .slice(0, depth)
      .filter((_, i) => forms[i] === "decimal" || !forms[i]);
    const parts = [...headings, ...clauses].filter((n) => n);
    const text = parts.join(".");
    const alone = !depth && parts.length === 1 && article;
    return { text: alone ? `Article ${text}` : text, clause: true };
  };
  return (block: Counted): Label | undefined => {
    const form = block.form ?? "";
    const at = (block.level ?? 1) - 1;
    if (block.kind === "heading" && block.numbered) {
      items.fill(0);
      headings.fill(0, at + 1);
      if (form) {
        if (headings.slice(0, at).every((n) => !n)) article = false;
        headings[at]++;
      } else {
        headings = [0, 0, 0];
        headings[at] = ++articles;
        article = true;
      }
      return under(0);
    }
    if (block.kind === "item") {
      items.fill(0, block.ordered ? at + 1 : at);
      if (!block.ordered) return;
      if (forms[at] !== form) [items[at], forms[at]] = [0, form];
      const n = ++items[at];
      if (form === "decimal") return under(at + 1);
      if (form === "letter") return { text: letters(n) + ")", clause: false };
      if (form === "roman") return { text: roman(n) + ")", clause: false };
      return { text: n + ".", clause: false };
    }
    // A text between two clauses does not stop them, but any other list ends there.
    const last = items.findIndex((n, i) => !n || forms[i] !== "decimal");
    if (last >= 0) items.fill(0, last);
    return;
  };
}
