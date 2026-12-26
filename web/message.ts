// The message that the Commit dialog proposes. It is composed from the list of changes, in the
// language of the document. No model is involved, and nothing is committed by itself.
import type { Change } from "./editor.js";

/** Where a passage of the text stands. */
export type Place = {
  /** The article that holds it, or that it starts: `Article 2`, or its title in quotes. */
  article?: string;
  heading?: boolean;
};

const words = {
  en: /\b(the|of|and|to|in|is|for|that|shall|with|by|on)\b/gi,
  fr: /(?<!\p{L})(le|la|les|des|du|et|est|une|dans|pour|que|au|aux|par)(?!\p{L})/giu,
};
/** Whether a text is in French, or nothing when it is too short to tell. */
export function inFrench(text: string): boolean | undefined {
  const sample = text.slice(0, 20000);
  const [en, fr] = [words.en, words.fr].map(
    (all) => sample.match(all)?.length ?? 0,
  );
  if (en + fr < 3 || en === fr) return;
  return fr > en;
}

type Thing = "passage" | "table" | "image" | "note";
/** One and several, in English then in French. */
const things: Record<Thing | "article", [string, string][]> = {
  article: [
    ["article", "articles"],
    ["article", "articles"],
  ],
  passage: [
    ["passage", "passages"],
    ["passage", "passages"],
  ],
  table: [
    ["table", "tables"],
    ["tableau", "tableaux"],
  ],
  image: [
    ["image", "images"],
    ["image", "images"],
  ],
  note: [
    ["footnote", "footnotes"],
    ["note", "notes"],
  ],
};
/** In French, a participle agrees: one, several, one feminine, several feminine. */
const acts = {
  moved: ["moved", ["déplacé", "déplacés", "déplacée", "déplacées"]],
  added: ["added", ["ajouté", "ajoutés", "ajoutée", "ajoutées"]],
  deleted: ["deleted", ["supprimé", "supprimés", "supprimée", "supprimées"]],
  edited: ["edited", ["modifié", "modifiés", "modifiée", "modifiées"]],
  formatted: [
    "formatted",
    ["mis en forme", "mis en forme", "mise en forme", "mises en forme"],
  ],
} as const;
type Act = keyof typeof acts;

/** More articles than these are counted and not named. */
const NAMED = 3;
const shorten = (text: string) =>
  text.length > 40 ? text.slice(0, 39).trimEnd() + "…" : text;
export const quoted = (text: string, french: boolean) =>
  french ? `«\u00a0${shorten(text)}\u00a0»` : `“${shorten(text)}”`;

/**
 * `placeOf` knows the passages that are on the page. `common` holds those that the last commit
 * has too.
 */
export function propose(
  changes: Change[],
  placeOf: (id: string) => Place | undefined,
  common: Set<string>,
  french: boolean,
): string {
  const tallies = new Map<
    Act,
    {
      articles: string[];
      counts: Map<Thing, number>;
      within: Set<string | undefined>;
    }
  >();
  const add = (act: Act, change: Change, place?: Place, article?: string) => {
    let own = tallies.get(act);
    if (!own) {
      own = { articles: [], counts: new Map(), within: new Set() };
      tallies.set(act, own);
    }
    if (article) return void own.articles.push(article);
    const kind = change.style?.kind;
    const thing =
      kind === "table" || kind === "image" || kind === "note"
        ? kind
        : "passage";
    const n = act === "moved" ? (change.count ?? 1) : 1;
    own.counts.set(thing, (own.counts.get(thing) ?? 0) + n);
    own.within.add(place?.article);
  };

  let setup = false;
  const added = new Set<string>();
  /** The place of an article that is gone. Its text went from the same place. */
  let gone: { after?: string } | undefined;
  for (const change of changes) {
    if (change.page) {
      setup = true;
      continue;
    }
    const { id, style, runs, moved, inside, was, size } = change;
    const place = placeOf(id);
    const isNew =
      !common.has(id) && !moved && !inside && !was && !(size && size[0][0]);
    // Cells come and go with their table, which is counted.
    if (style?.kind === "cell" && (!place || isNew)) continue;
    if (!place) {
      const text = runs.map(([, words]) => words).join("");
      if (style?.kind === "heading" && text.trim()) {
        gone = { after: change.after };
        add("deleted", change, undefined, quoted(text.trim(), french));
      } else if (!gone || gone.after !== change.after) add("deleted", change);
      continue;
    }
    const { article, heading } = place;
    if (isNew) {
      if (heading && article) {
        added.add(article);
        add("added", change, place, article);
      } else if (!article || !added.has(article)) add("added", change, place);
      continue;
    }
    if (heading && article && (moved || inside))
      add("moved", change, place, article);
    else if (moved) add("moved", change, place);
    if (size || runs.some(([kind]) => kind !== "same"))
      add("edited", change, place);
    else if (was || change.marks) add("formatted", change, place);
  }

  const parts: string[] = [];
  for (const act of Object.keys(acts) as Act[]) {
    const own = tallies.get(act);
    if (!own) continue;
    const { articles, counts, within } = own;
    const count = (thing: Thing | "article", n: number) =>
      `${n} ${things[thing][french ? 1 : 0][n > 1 ? 1 : 0]}`;
    const all =
      articles.length > NAMED
        ? [count("article", articles.length)]
        : [...articles];
    for (const [thing, n] of counts) all.push(count(thing, n));
    const and = french ? " et " : " and ";
    const what =
      all.length > 1
        ? all.slice(0, -1).join(", ") + and + all[all.length - 1]
        : all[0];
    // Where it happened, when that is a single article.
    const [only] = within;
    let where = "";
    if (within.size === 1 && only && !articles.length)
      where = french
        ? ` dans ${only.startsWith("Article") ? "l’" : ""}${only}`
        : ` in ${only}`;
    const [verb, participles] = acts[act];
    if (french) {
      const total =
        articles.length + [...counts.values()].reduce((sum, n) => sum + n, 0);
      const feminine =
        !articles.length && !counts.has("passage") && !counts.has("table");
      const form = (feminine ? 2 : 0) + (total > 1 ? 1 : 0);
      parts.push(`${what} ${participles[form]}${where}`);
    } else parts.push(`${verb} ${what}${where}`);
  }
  if (setup) parts.push(french ? "mise en page" : "page setup");
  const text = parts.join(", ");
  return text && text[0].toUpperCase() + text.slice(1);
}
