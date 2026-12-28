// The instructions of the agent. It gets them as skills, in the folder where it looks for them, and
// can ask for them again with a tool, because not every agent reads that folder.
/// <reference path="./text.d.ts" />
import basics from "./skills/basics.md";
import edit from "./skills/edit.md";
import review from "./skills/review.md";
import compare from "./skills/compare.md";
import versions from "./skills/versions.md";
import settle from "./skills/settle.md";
import context from "./skills/context.md";
import outside from "./skills/outside.md";

const all: Record<string, string> = {
  basics,
  edit,
  review,
  compare,
  versions,
  settle,
  context,
};
export const topics = Object.keys(all);
/** Without the lines at the top, which are for the agent's own list of skills. */
const plain = (text?: string) => text?.replace(/^---\n[\s\S]*?\n---\n+/, "");
export const guide = (topic: string): string | undefined => plain(all[topic]);
export const skills = () =>
  topics.map((topic) => ({ name: "docgit-" + topic, text: all[topic] }));
/** What every agent reads first. */
export const instructions = guide("basics")!;
/** For an agent that the person started. It has other work and tools, and reads only a short text. */
export const introduction = plain(outside)!;
