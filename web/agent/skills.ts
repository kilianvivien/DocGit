// The instructions of the agent. It gets them as skills, in the folder where it looks for them, and
// can ask for them again with a tool, because not every agent reads that folder.
/// <reference path="./text.d.ts" />
import basics from "./skills/basics.md";
import edit from "./skills/edit.md";
import review from "./skills/review.md";
import compare from "./skills/compare.md";
import versions from "./skills/versions.md";
import settle from "./skills/settle.md";

const all: Record<string, string> = {
  basics,
  edit,
  review,
  compare,
  versions,
  settle,
};
export const topics = Object.keys(all);
/** Without the lines at the top, which are for the agent's own list of skills. */
export const guide = (topic: string): string | undefined =>
  all[topic]?.replace(/^---\n[\s\S]*?\n---\n+/, "");
export const skills = () =>
  topics.map((topic) => ({ name: "docgit-" + topic, text: all[topic] }));
/** What every agent reads first. */
export const instructions = guide("basics")!;
