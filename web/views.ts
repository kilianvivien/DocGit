// What the pane beside the text and the comparison can show.

export type View =
  | "points"
  | "comments"
  | "lens"
  | "agent"
  | "columns"
  | "changes"
  | "session";
export const paneViews: View[] = ["points", "comments", "lens", "agent"];
export const wideViews: View[] = ["columns", "changes", "session"];
