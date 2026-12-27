// A conversation with a model of a service for which the person has a key. The service only answers:
// the conversation, the tools and the questions to the person are all here.
import { type Kept, Talk, Failure } from "./chat.js";
import {
  type Call,
  complete,
  lookForService,
  type Model,
  models,
  service,
  Trouble,
} from "./service.js";
import { instructions } from "./skills.js";
import { descriptions } from "./tools.js";
import type { Access, Host } from "./work.js";

/** So many answers of the model for one message of the person. */
const STEPS = 40;
/** What a model takes when the service does not say. Counted in tokens. */
const USUAL = 60_000;
const GONE = "(Left out to save room. Read it again if you need it.)";

type Message = {
  role: "system" | "user" | "assistant" | "tool";
  content: string | null;
  tool_calls?: object[];
  tool_call_id?: string;
};
const size = (messages: Message[]) =>
  messages.reduce(
    (all, { content, tool_calls }) =>
      all +
      (content?.length ?? 0) +
      (tool_calls ? JSON.stringify(tool_calls).length : 0),
    0,
  );
/** The oldest answers of the tools go first, because they can be asked for again. */
export function shorten(messages: Message[], most: number) {
  let long = size(messages);
  for (const message of messages.slice(1, -1)) {
    if (long <= most) return true;
    const { role, content } = message;
    if (role !== "tool" || !content || content.length <= GONE.length) continue;
    long -= content.length - GONE.length;
    message.content = GONE;
  }
  return long <= most;
}

export class Api extends Talk {
  /** The service has asked to wait for so many seconds. */
  pause = 0;
  #messages: Message[] = [{ role: "system", content: instructions }];
  #tools = descriptions().map(({ name, description, inputSchema }: any) => ({
    type: "function",
    function: { name, description, parameters: inputSchema },
  }));
  #models: Model[] = [];
  #stop = new AbortController();

  constructor(access: Access, host: Host, earlier?: Kept) {
    super("api", access, host, earlier);
    // The person is in the same app, so a question can wait as long as they like.
    this.patience = 0;
  }

  async start() {
    try {
      await lookForService();
      if (!service.url) return this.end("missing");
      this.#models = await models(this.#stop.signal);
      if (!this.#models.length) return this.end("model");
    } catch (error) {
      return this.end(error instanceof Trouble ? error.message : "closed");
    }
    if ((this.state as string) === "ended") return;
    if (!this.#models.some(({ id }) => id === service.model))
      service.model = this.#models[0].id;
    this.#offer();
    this.state = "ready";
    this.host.changed();
    void this.next();
  }
  #offer() {
    const options = this.#models.map(({ id }) => ({ value: id, name: id }));
    this.choices = [{ id: "model", name: "", now: service.model, options }];
  }
  async choose(_: string, value: string) {
    service.model = value;
    this.#offer();
    this.host.changed();
  }

  protected async turn(parts: string[]) {
    const stop = (this.#stop = new AbortController());
    this.#messages.push({ role: "user", content: parts.join("\n\n") });
    try {
      for (let step = 0; step < STEPS; step++) {
        const model = this.#models.find(({ id }) => id === service.model);
        // Room for the answer, and about three letters for each token.
        const room = Math.max((model?.context ?? USUAL) - 6000, 2000) * 3;
        const tools = JSON.stringify(this.#tools).length;
        if (!shorten(this.#messages, room - tools)) throw new Trouble("long");
        const { text, calls, cut } = await complete(
          { messages: this.#messages, tools: this.#tools },
          (kind, part) => this.#heard(kind === "text" ? "agent" : kind, part),
          stop.signal,
          (seconds) => {
            this.pause = seconds;
            this.host.changed();
          },
        );
        this.pause = 0;
        if (text || calls.length)
          this.#messages.push({
            role: "assistant",
            content: text || null,
            ...(calls.length && {
              tool_calls: calls.map(({ id, name, arguments: args }) => ({
                ...{ id, type: "function" },
                function: { name, arguments: valid(args) ? args : "{}" },
              })),
            }),
          });
        if (!calls.length) return cut ? "max_tokens" : "end_turn";
        // Every call needs an answer, or the service refuses the conversation from then on.
        for (const call of calls)
          this.#messages.push({
            role: "tool",
            tool_call_id: call.id,
            content: stop.signal.aborted
              ? "The person stopped this. Nothing was done."
              : await this.#use(call),
          });
        if (stop.signal.aborted) return "cancelled";
        this.host.changed();
      }
      return "max_turn_requests";
    } catch (error) {
      if (stop.signal.aborted) return "cancelled";
      throw new Failure(error instanceof Trouble ? error.message : "closed");
    } finally {
      this.pause = 0;
    }
  }
  #heard(kind: "agent" | "thought", text: string) {
    this.pause = 0;
    const last = this.entries.at(-1);
    if (last?.kind === kind) last.text += text;
    // Models often begin with an empty line before they call a tool.
    else if (text.trim()) this.entries.push({ kind, text });
    else return;
    this.host.changed();
  }
  async #use({ name, arguments: args }: Call) {
    if (!valid(args))
      return "The arguments are not a JSON object. Nothing was done. Try again.";
    const { result } = await this.perform(name, JSON.parse(args || "{}"));
    return typeof result === "string" ? result : JSON.stringify(result);
  }
  /** Nobody else gives up here, so this is never said. */
  protected readonly unanswered = "The person has not answered.";
  protected told() {}

  protected interrupt() {
    this.#stop.abort();
  }
  protected leave() {
    this.#stop.abort();
  }
}
function valid(args: string) {
  try {
    const value = JSON.parse(args || "{}");
    return !!value && typeof value === "object" && !Array.isArray(value);
  } catch {
    return false;
  }
}
