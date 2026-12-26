// The licences of what DocGit is made with, collected by scripts/licences.js. They are loaded only
// when someone opens them.
import all from "./licences.json";

export type Part = {
  name: string;
  version: string;
  licence: string;
  texts: number[];
};
export const parts = all.parts as Part[];
export const texts = all.texts as string[];
