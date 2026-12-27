import type { Change } from "./editor.js";

export const figureNames = {
  amount: ["Amounts", "Montants"],
  date: ["Dates", "Dates"],
  percent: ["Percentages", "Pourcentages"],
  unit: ["Measurements", "Mesures"],
  number: ["Other numbers", "Autres nombres"],
  format: ["Number formatting", "Présentation des nombres"],
};
export type Figure = keyof typeof figureNames;
const month =
  "jan(?:uary|vier)?|feb(?:ruary)?|févr(?:ier)?|mar(?:ch|s)?|apr(?:il)?|avr(?:il)?|may|mai|juin|juill(?:et)?|jun(?:e)?|jul(?:y)?|aug(?:ust)?|août|sept(?:ember|embre)?|oct(?:ober|obre)?|nov(?:ember|embre)?|déc(?:embre)?|dec(?:ember)?";
const currency =
  "[$€£¥₹]|(?:EUR|USD|GBP|CAD|CHF|JPY|AUD|CNY|euros?|dollars?|pounds?|livres?|francs?)\\b";
const units =
  "kg|mg|g|t|km|cm|mm|m|ha|ml|cl|l|kwh|mw|kw|w|mph|km/h|m/s|°[cf]|hours?|heures?|h|minutes?|min|s|days?|jours?|months?|mois|weeks?|semaines?|years?|ans?|metres?|mètres?|meters?|litres?|liters?";
const token = new RegExp(
  String.raw`(?<date>\d{1,4}[-/.]\d{1,2}[-/.]\d{1,4}|\d{1,2}(?:er)?\s+(?:${month})\.?\s+\d{4}|(?:${month})\.?\s+\d{1,2},?\s+\d{4})|(?<prefix>(?:${currency})\s*)?(?<value>[-+−]?\d+(?:[ \u00a0\u202f'’]\d{3})*(?:[.,]\d+)*)(?:\s*(?:(?<money>${currency})|(?<percent>%|percent\b|pour cent\b)|(?<unit>(?:${units})\b[²³]?)))?`,
  "giu",
);

// Only collapse unambiguous presentation differences. A comma before three
// digits may be a decimal or thousands separator, so keep it significant.
function figures(words: string) {
  return Array.from(words.matchAll(token), (match) => {
    const g = match.groups!;
    const kind: Figure = g.date
      ? "date"
      : g.money || g.prefix
        ? "amount"
        : g.percent
          ? "percent"
          : g.unit
            ? "unit"
            : "number";
    const plain = match[0]
      .replace(/[\s'’]/gu, "")
      .replace(/,(?=\d{1,2}(?!\d))/g, ".")
      .replace("−", "-");
    return { kind, raw: match[0], plain };
  });
}
const cache = new WeakMap<Change, Set<Figure>>();
export function figureKinds(change: Change) {
  const known = cache.get(change);
  if (known) return known;
  const read = (exclude: string) =>
    figures(
      change.runs
        .filter(([kind]) => kind !== exclude)
        .map(([, s]) => s)
        .join(""),
    );
  const before = read("ins"),
    after = read("del");
  const result = new Set<Figure>();
  // Compare within categories so an inserted date doesn't flag an unchanged amount.
  for (const key of Object.keys(figureNames) as Figure[]) {
    const a = before.filter((f) => f.kind === key),
      b = after.filter((f) => f.kind === key);
    if (a.length === b.length && a.every((v, i) => v.raw === b[i].raw))
      continue;
    result.add(key);
    if (a.length === b.length && a.every((v, i) => v.plain === b[i].plain))
      result.add("format");
  }
  cache.set(change, result);
  return result;
}
