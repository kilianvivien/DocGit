// Apple's language model on a Mac corrects, rephrases and explains words of the text. The shell of
// the Mac runs it. Here its answer becomes something the person can look at before using it.
import type { Passage } from "./editor.js";
import { call } from "./native.js";

export type Task = "correct" | "rephrase" | "define";
export type State = "ready" | "off" | "loading" | "";
/** Its memory holds about this much with the answer. */
export const longest = 4000;

let state: State = "";
export const modelState = () => state;
/** Ask again, because the person can turn it on while DocGit is open. */
export async function lookForModel() {
  if (window.docgitHost?.platform !== "mac") return;
  state = (await call("model", { kind: "state" })).state ?? "";
}

/** The spaces around the words are not its business, and it can add quotation marks. */
export function tidy(answer: string, asked: string) {
  let text = answer.replace(/\s*[\r\n\u2028]+\s*/g, " ").trim();
  const [, inner] = /^["“«]\s*(.*?)\s*["”»]$/su.exec(text) ?? [];
  if (inner && !/^\s*["“«]/u.test(asked)) text = inner;
  const [start] = /^\s*/.exec(asked)!;
  const [end] = /\s*$/.exec(asked)!;
  return start + text + end;
}

export type Piece = { kind: "same" | "del" | "ins"; words: string };
const words = (text: string) =>
  text.match(/[\p{L}\p{M}\p{N}]+|\s+|[^\p{L}\p{M}\p{N}\s]/gu) ?? [];
/** What changed, by whole words, so that what stays keeps its form. */
export function difference(before: string, after: string): Piece[] {
  const [a, b] = [words(before), words(after)];
  let first = 0;
  while (first < a.length && first < b.length && a[first] === b[first]) first++;
  let last = 0;
  while (
    last < Math.min(a.length, b.length) - first &&
    a.at(-1 - last) === b.at(-1 - last)
  )
    last++;
  const [x, y] = [
    a.slice(first, a.length - last),
    b.slice(first, b.length - last),
  ];
  const wide = y.length + 1;
  const long = new Uint16Array((x.length + 1) * wide);
  for (let i = x.length - 1; i >= 0; i--)
    for (let j = y.length - 1; j >= 0; j--)
      long[i * wide + j] =
        x[i] === y[j]
          ? long[(i + 1) * wide + j + 1] + 1
          : Math.max(long[(i + 1) * wide + j], long[i * wide + j + 1]);
  const out: Piece[] = [];
  const add = (kind: Piece["kind"], words: string) => {
    if (!words) return;
    const end = out.at(-1);
    if (end?.kind === kind) end.words += words;
    else out.push({ kind, words });
  };
  add("same", a.slice(0, first).join(""));
  let [i, j] = [0, 0];
  while (i < x.length || j < y.length)
    if (i < x.length && j < y.length && x[i] === y[j])
      (add("same", x[i]), i++, j++);
    else if (
      i < x.length &&
      (j === y.length || long[(i + 1) * wide + j] >= long[i * wide + j + 1])
    )
      add("del", x[i++]);
    else add("ins", y[j++]);
  add("same", a.slice(a.length - last).join(""));
  return out;
}

const counted =
  "zero|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|(?:thir|four|fif|six|seven|eigh|nine)teen|" +
  "(?:twen|thir|for|fif|six|seven|eigh|nine)ty|hundreds?|thousands?|millions?|billions?|half|halves|quarters?|" +
  "twice|double|zéro|deux|trois|quatre|cinq|sept|huit|neuf|dix|onze|douze|treize|quatorze|quinze|seize|" +
  "vingts?|trente|quarante|cinquante|soixante|septante|huitante|nonante|cents?|mille|milliards?|" +
  "moitié|demie?s?|tiers|quarts?";
const number = new RegExp(
  `\\d+(?:[.,\\u00a0\\u202f ]\\d+)*|(?<!\\p{L})(?:${counted})(?!\\p{L})`,
  "giu",
);
/** A number that is gone, new or another one is easily missed in a smooth sentence. */
export function numbersMoved(before: string, after: string) {
  const all = (text: string) =>
    (text.toLowerCase().match(number) ?? []).sort().join("|");
  return all(before) !== all(after);
}

let turn = 0;
/** The answer to the last question. One that was asked before it is stopped. */
export async function ask(task: Task, passage: Passage, again: boolean) {
  const mine = ++turn;
  const reply = await call("model", {
    kind: task,
    text: passage.words.trim(),
    around: passage.around,
    again,
  });
  if (mine !== turn) return { error: "cancelled" };
  if (reply.error) return { error: reply.error as string };
  const text = String(reply.text ?? "").trim();
  if (!text) return { error: "modelFailed" };
  return { text: task === "define" ? text : tidy(text, passage.words) };
}
export function stop() {
  turn++;
  if (state) void call("model", { kind: "stop" });
}
