// Whether something can correct, rephrase and explain words here. See `model.ts` for the asking.
import { atHand } from "./agent/service.js";
import { call } from "./native.js";

export type State = "ready" | "off" | "loading" | "service" | "";
/** Its memory holds about this much with the answer. */
export const longest = 4000;

let state: State = "";
/** Never the service in place of a model that this Mac has, even while that one is turned off. */
export const modelState = (): State => (!state && atHand() ? "service" : state);
/** Ask again, because the person can turn it on while DocGit is open. */
export async function lookForModel() {
  if (window.docgitHost?.platform !== "mac") return;
  state = (await call("model", { kind: "state" })).state ?? "";
}
