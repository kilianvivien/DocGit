// Store only presentation preferences. Never repeat permission to disclose
// comments or leave content out of the next copy.
function preference(key: string, value?: string) {
  try {
    if (value !== undefined)
      localStorage.setItem("docgit-export-" + key, value);
    return localStorage.getItem("docgit-export-" + key);
  } catch {
    return null;
  }
}
export const textFormat = (next?: string) =>
  preference("text", next) === "txt" ? "txt" : "md";
/** Whether the names of this format hold the version. One choice used to stand for them all. */
export function versioned(format: string, on?: boolean) {
  const saved = preference(format, on === undefined ? on : on ? "on" : "off");
  if (saved !== null) return saved === "on";
  try {
    return localStorage.getItem("docgit-versionNames") === "on";
  } catch {
    return false;
  }
}
