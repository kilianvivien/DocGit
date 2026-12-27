// How far somebody has read the changes between two versions. A mark says which change was read, so
// that a passage edited afterwards has to be read again while the others stay done.
import type { Change } from "./editor.js";
import { keep, kept } from "./local.js";
import type { History } from "./tracks.js";

export type Filters = {
  unshown: string[];
  person?: string;
  figure: string;
  discussed: boolean;
};
export type Review = {
  from: string;
  /** A commit, or "=" and the name of a branch with its uncommitted text. */
  to: string;
  /** The branch that is read, if `to` was its last version. */
  branch: string;
  /** The last commit behind `to`. */
  tip: string;
  /** The passage that was marked last. */
  at: string;
  time: number;
  total: number;
  done: Record<string, string>;
  filters: Filters;
};
const MOST = 20;

export const keyOf = (change: Change) => (change.page ? "page" : change.id);
/** A short mark of what a change says. It cannot be read back. */
export function markOf(change: Change) {
  const { runs, marks, was, style, moved, inside, size, page } = change;
  const text = JSON.stringify([
    ...[runs, marks, was, style, moved, inside, size, page],
  ]);
  // Two different 32-bit hashes (FNV-1a) of the same words.
  let [a, b] = [0x811c9dc5, 0x1234567];
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    a = Math.imul(a ^ code, 0x01000193);
    b = Math.imul(b ^ (code + i), 0x01000193);
  }
  return (a >>> 0).toString(36) + (b >>> 0).toString(36);
}

function tipOf(map: History, to: string) {
  const line = map.lines.find((l) => l.live && "=" + l.name === to);
  return line ? map.stations[line.head!].id : to;
}
function branchOf(map: History, to: string) {
  if (to.startsWith("=")) return to.slice(1);
  const line = map.lines.find(
    (l) => l.live && map.stations[l.head!]?.id === to,
  );
  return line?.name ?? "";
}
/** Whether `later` was made from `earlier`, or is the same. */
function follows(map: History, earlier: string, later: string) {
  const index = new Map(map.stations.map((s) => [s.id, s]));
  const seen = new Set<string>();
  const next = [later];
  while (next.length) {
    const id = next.pop()!;
    if (id === earlier) return true;
    if (seen.has(id)) continue;
    seen.add(id);
    next.push(...(index.get(id)?.parents ?? []));
  }
  return false;
}

/** The review of these two versions, or what an earlier one of the same line already did. */
export function reviewFor(
  file: string,
  map: History,
  from: string,
  to: string,
): Review | undefined {
  const all = (kept(file).reviews ?? []).filter((r) => r.from === from);
  const exact = all.find((r) => r.to === to);
  const tip = tipOf(map, to);
  if (exact && follows(map, exact.tip, tip)) return exact;
  const before = all
    .filter((r) => follows(map, r.tip, tip))
    .sort((a, b) => b.time - a.time)[0];
  return before && { ...before, to, tip, branch: branchOf(map, to) };
}
export const startReview = (
  map: History,
  from: string,
  to: string,
  filters: Filters,
): Review => ({
  ...{ from, to, branch: branchOf(map, to), tip: tipOf(map, to) },
  ...{ at: "", time: 0, total: 0, done: {}, filters },
});
export const keepReview = (file: string, review: Review) =>
  keep(file, (all) => {
    const others = (all.reviews ?? []).filter(
      (r) => r.from !== review.from || r.to !== review.to,
    );
    const some = Object.keys(review.done).length > 0;
    all.reviews = [...(some ? [review] : []), ...others].slice(0, MOST);
  });

/** What was read and is unchanged, and what was read and has changed since. */
export function progress(review: Review | undefined, changes: Change[]) {
  const done = new Set<Change>();
  const stale = new Set<Change>();
  for (const change of changes) {
    const mark = review?.done[keyOf(change)];
    if (mark) (mark === markOf(change) ? done : stale).add(change);
  }
  return { done, stale };
}

/** The last review that is not finished, with the versions to open for it. */
export function unfinished(file: string, map: History) {
  for (const review of kept(file).reviews ?? []) {
    const count = Object.keys(review.done).length;
    const known = (id: string) => map.stations.some((s) => s.id === id);
    if (count >= review.total || (review.from && !known(review.from))) continue;
    const line = map.lines.find((l) => l.live && l.name === review.branch);
    const head = line && map.stations[line.head!].id;
    // The branch may have moved on. If it was made anew, only the old version is left.
    const to =
      head && follows(map, review.tip, head)
        ? line.uncommitted
          ? "=" + line.name
          : head
        : known(review.tip)
          ? review.tip
          : "";
    if (to) return { from: review.from, to, count, total: review.total };
  }
}
