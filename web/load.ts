/** Fetches the parts that the first page does not need. */
export type Later = typeof import("./later.js");
const build = "__DOCGIT_BUILD__";

let loading: Promise<Later> | undefined;
export function load(): Promise<Later> {
  return (loading ??= import("./later.js").then((later) => {
    if (later.build !== build) throw Error("Another build");
    return later;
  })).catch((error) => {
    // The next one who asks tries again.
    loading = undefined;
    throw error;
  });
}
