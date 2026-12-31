/**
 * What the first page does not need. It is fetched as one file just after the page shows, or as
 * soon as something asks for it: see `load.ts`.
 */
export { createAgentPane } from "./agent/pane.js";
export { drawSettings } from "./agent/settings.js";
export { words as agentWords } from "./agent/words.js";
export { drawAbout } from "./about.js";
export { createBoard } from "./board.js";
export { preflight } from "./checks.js";
export { Clip } from "./clip.js";
export * as model from "./model.js";
export { openCommands } from "./commands.js";
export { createTalk, hasCommentDrafts } from "./comments.js";
export { explore } from "./explore.js";
export { openGuide } from "./guide.js";
export { comparePages, Pages, printPages, setupPages } from "./pages.js";
export { blankRoom, createPoints, hasPointDrafts } from "./points.js";
export { buildSample } from "./samples.js";
export { createSources } from "./sources.js";
export { drawBackups, drawStored } from "./storage.js";
export { cancelRestart, drawUpdates, startUpdates } from "./updates.js";
/** A page of an earlier build must not run it. */
export const build = "__DOCGIT_BUILD__";
