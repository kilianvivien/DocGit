// What a person keeps about a project on this device only: how far a review went, the agenda of a
// meeting and the order of the columns. It holds IDs, marks and the topics that the person typed,
// never the text. Nothing of it reaches the project, a copy, an export or the room.
import type { Review } from "./review.js";

export type Agenda = { order: string[]; topics: Record<string, string> };
export type Columns = { order: string[]; pin: string };
type Kept = {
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
/** A branch with another name keeps its agenda and its columns. */
export function renameLocal(file: string, from: string, to: string) {
  if (!Object.keys(kept(file)).length) return;
  keep(file, (all) => {
    for (const part of [all.agenda, all.columns] as Record<string, unknown>[])
      if (part?.[from]) {
        part[to] = part[from];
        delete part[from];
      }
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
