// What a person keeps about a project on this device only: how far a review went, the agenda of a
// meeting, the order of the columns, and the answers for a received file that was not taken in yet.
// It holds IDs, marks and the names and topics that the person typed, never the text. Nothing of it reaches the project, a copy, an export or the room.
import type { Review } from "./review.js";

export type Agenda = { order: string[]; topics: Record<string, string> };
export type Columns = { order: string[]; pin: string };
/** The answers for a received file. The person chooses the file again to go on. */
export type Unfinished = {
  /** The SHA-256 of the file. Neither its name nor its words are kept. */
  file: string;
  kind: string;
  from: string | null;
  reason: string;
  onto: string;
  source: string;
  branch: string;
  /** For a copy that came back: lines, and the original of each. */
  answers: [number, number | null][];
  /** For a separate contribution: a place, null to leave out, or "" while it is open. */
  places?: (number | null | "")[];
  manual: number[];
  page: number;
};
const MOST = 10;
type Kept = {
  unfinished?: Unfinished[];
  reviews?: Review[];
  agenda?: Record<string, Agenda>;
  columns?: Record<string, Columns>;
};
const place = (file: string) => "docgit-review:" + file;

export function kept(file: string): Kept {
  try {
    const all = JSON.parse(localStorage.getItem(place(file)) ?? "{}");
    return all && typeof all === "object" && !Array.isArray(all) ? all : {};
  } catch {
    return {};
  }
}
/** Whether it was kept. A browser can refuse, and then everything still works until it closes. */
export function keep(file: string, change: (all: Kept) => void) {
  const all = kept(file);
  change(all);
  try {
    localStorage.setItem(place(file), JSON.stringify(all));
    return true;
  } catch {
    return false;
  }
}
export const unfinishedOf = (project: string, file: string) =>
  (kept(project).unfinished ?? []).find((one) => one.file === file);
/** Keep these answers, or forget those of this file. */
export const keepUnfinished = (
  project: string,
  file: string,
  now?: Unfinished,
) =>
  keep(project, (all) => {
    const others = (all.unfinished ?? []).filter((one) => one.file !== file);
    all.unfinished = [...(now ? [now] : []), ...others].slice(0, MOST);
  });
/** A branch with another name keeps its agenda and its columns. */
export function renameLocal(file: string, from: string, to: string) {
  if (!Object.keys(kept(file)).length) return;
  keep(file, (all) => {
    for (const part of [all.agenda, all.columns] as Record<string, unknown>[])
      if (part?.[from]) {
        part[to] = part[from];
        delete part[from];
      }
    for (const one of all.unfinished ?? [])
      if (one.onto === "=" + from) one.onto = "=" + to;
    for (const review of all.reviews ?? []) {
      if (review.branch === from) review.branch = to;
      if (review.to === "=" + from) review.to = "=" + to;
    }
  });
}
export function forgetLocal(file: string) {
  try {
    localStorage.removeItem(place(file));
  } catch {}
}
