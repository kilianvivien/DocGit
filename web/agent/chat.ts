// One conversation with an agent of the person's computer, over the Agent Client Protocol. The host
// starts the process and moves the lines. Here they become a list of entries, and the calls of the
// tools of DocGit are checked, allowed and run.
import { service } from "./service.js";
import { instructions, skills } from "./skills.js";
import { descriptions, tools } from "./tools.js";
import { type Access, type Entry, type Host, LONGEST, Work } from "./work.js";

export const agents = {
  vibe: {
    name: "Mistral Vibe",
    from: "Mistral AI",
    install: "uv tool install mistral-vibe",
    login: "vibe",
    page: "https://docs.mistral.ai/vibe/code/",
  },
  codex: {
    name: "Codex",
    from: "OpenAI",
    install: "npm install -g @openai/codex @agentclientprotocol/codex-acp",
    login: "codex login",
    page: "https://developers.openai.com/codex/",
  },
  agy: {
    name: "Antigravity",
    from: "Google",
    install: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
    login: "agy login",
    page: "https://antigravity.google/docs/",
  },
  /** The person starts this one, and it connects to DocGit. See link.ts. */
  claude: {
    name: "Claude Code",
    from: "Anthropic",
    install: "npm install -g @anthropic-ai/claude-code",
    login: "claude",
    page: "https://code.claude.com/docs/",
  },
  /** No program, but a service that the person has a key for. See api.ts. */
  api: {
    get name(): string {
      return service.name;
    },
    get from(): string {
      return service.albert ? "DINUM" : service.name;
    },
    install: "",
    login: "",
    page: "https://guides.ia.numerique.gouv.fr/albert-api",
  },
} as const;
export type Agent = keyof typeof agents;
export const agentNames = Object.keys(agents) as Agent[];
export const outside = (agent: Agent) => agent === "claude";

export type Kept = {
  id: string;
  agent: Agent;
  title: string;
  time: number;
  entries: Entry[];
};
export type Choice = {
  id: string;
  name: string;
  now: string;
  options: { value: string; name: string }[];
};
type Method = { id: string; name: string; description?: string; type?: string };

const START = 60_000;
export class Failure extends Error {
  constructor(
    readonly what: string,
    readonly code = 0,
  ) {
    super(what);
  }
}

/** What every conversation in the pane has, whoever answers. */
export abstract class Talk extends Work {
  state: "starting" | "sign-in" | "ready" | "busy" | "ended" = "starting";
  /** Why it ended, as a short name. */
  error = "";
  /** Written while the agent was at work. Sent after that, in order. */
  queue: { text: string; about?: string; context?: string }[] = [];
  choices: Choice[] = [];
  id: string = crypto.randomUUID();
  time = Date.now();
  #before = "";

  constructor(
    readonly agent: Agent,
    access: Access,
    host: Host,
    /** An earlier conversation that goes on. The agent reads it again. */
    earlier?: Kept,
  ) {
    super(agents[agent].name, access, host);
    if (!earlier) return;
    this.id = earlier.id;
    this.entries = earlier.entries;
    const said = earlier.entries.flatMap((e) =>
      e.kind === "you"
        ? ["Person: " + e.text]
        : e.kind === "agent"
          ? ["You: " + e.text]
          : [],
    );
    this.#before = said.join("\n\n").slice(-12_000);
  }

  get title() {
    const first = this.entries.find((e) => e.kind === "you");
    return first ? first.text.replace(/\s+/g, " ").slice(0, 80) : "";
  }
  keep(): Kept {
    const { id, agent, title, time } = this;
    // An answer can no longer be given once the conversation is over.
    const entries = this.entries.map((e) =>
      e.kind === "ask" && (!e.answer || e.answer === "late")
        ? { ...e, answer: "gone" as const }
        : e,
    );
    return { id, agent, title, time, entries };
  }

  get open() {
    return this.state === "busy";
  }
  abstract start(): Promise<void>;
  /** Give the words to the agent, and wait for the end of its work. Answers why it ended. */
  protected abstract turn(parts: string[]): Promise<string>;
  /** Ask the agent to stop its work. */
  protected abstract interrupt(): void;
  /** The conversation is over: end the connection. */
  protected abstract leave(): void;
  abstract choose(id: string, value: string): Promise<void>;

  send(text: string, about?: string, context?: string) {
    this.deliver({ text, about, context });
  }
  protected deliver(message: Talk["queue"][number]) {
    this.queue.push(message);
    this.host.changed();
    void this.next();
  }
  protected async next() {
    if (this.state !== "ready" || !this.queue.length) return;
    const { text, about, context } = this.queue.shift()!;
    this.state = "busy";
    this.time = Date.now();
    if (text) this.entries.push({ kind: "you", text, ...(about && { about }) });
    this.host.changed();
    const parts = [
      this.#before &&
        `(DocGit: this goes on from an earlier conversation. It was:\n\n${this.#before})`,
      context,
      text,
    ].filter((part): part is string => !!part);
    this.#before = "";
    try {
      const stopReason = await this.turn(parts);
      if (stopReason === "cancelled")
        this.entries.push({ kind: "note", what: "stopped" });
      else if (
        stopReason === "max_tokens" ||
        stopReason === "max_turn_requests"
      )
        this.entries.push({ kind: "note", what: "limit" });
    } catch (error) {
      if ((this.state as string) === "ended") return;
      const text = error instanceof Failure ? error.what : "";
      this.entries.push({ kind: "note", what: "ended", text });
      if (error instanceof Failure && error.code === -32000)
        this.state = "sign-in";
    }
    if ((this.state as string) === "ended") return;
    if (this.state === "busy") this.state = "ready";
    this.still();
    this.host.changed();
    this.host.rest();
    void this.next();
  }
  /** End this turn. The conversation goes on. */
  stop() {
    this.queue = [];
    if (this.state === "busy") {
      this.decline();
      this.interrupt();
    }
    this.host.changed();
  }
  protected end(error: string) {
    if ((this.state as string) === "ended") return;
    this.state = "ended";
    this.error = error;
    this.leave();
    this.settle();
    this.host.changed();
    if (this.entries.length) this.host.rest();
  }
  close() {
    this.end("");
  }
}

export class Chat extends Talk {
  methods: Method[] = [];
  #cwd = "";
  #server = "docgit_" + crypto.randomUUID().slice(0, 8);
  #mcp: object[] = [];
  #session = "";
  #count = 0;
  #open = new Map<number, (message: any) => void>();
  /** What the agent said of its calls, by their IDs. */
  #calls = new Map<string, any>();

  // ---- The connection ----

  async start() {
    const tools = descriptions();
    const reply = await this.host.call("agentStart", {
      agent: this.agent,
      tools,
      instructions,
      skills: skills(),
    });
    if ((this.state as string) === "ended") {
      if (reply.chat) void this.host.call("agentStop", { chat: reply.chat });
      return;
    }
    if (reply.error) return this.end(reply.error);
    this.link = reply.chat;
    this.#cwd = reply.cwd;
    this.#mcp = [
      {
        type: "http",
        name: this.#server,
        url: reply.url,
        headers: [{ name: "Authorization", value: "Bearer " + reply.token }],
      },
    ];
    void this.#pump();
    try {
      const hello = await this.#ask(
        "initialize",
        {
          protocolVersion: 1,
          clientInfo: { name: "docgit", title: "DocGit", version: "1.0.0" },
          // No files and no terminal: the tools of DocGit are all it needs from here.
          clientCapabilities: {
            fs: { readTextFile: false, writeTextFile: false },
            terminal: false,
          },
        },
        START,
      );
      if (hello.protocolVersion !== 1) return this.end("version");
      if (!hello.agentCapabilities?.mcpCapabilities?.http)
        return this.end("tools");
      this.methods = (hello.authMethods ?? []).filter(
        (m: Method) => (m.type ?? "agent") === "agent" && !/key/i.test(m.id),
      );
      await this.#begin();
    } catch (error) {
      this.end(error instanceof Failure ? error.what : "closed");
    }
  }
  async #begin() {
    try {
      const { sessionId, configOptions, modes } = await this.#ask(
        "session/new",
        { cwd: this.#cwd, mcpServers: this.#mcp },
        START,
      );
      this.#session = sessionId;
      this.#options(configOptions);
      // Its own tools are not needed here, so it gets the most careful of its modes.
      if (this.agent === "codex")
        await this.#careful(modes, configOptions).catch(() => {});
      this.state = "ready";
      this.host.changed();
      void this.next();
    } catch (error) {
      if (!(error instanceof Failure) || error.code !== -32000) throw error;
      this.state = "sign-in";
      this.host.changed();
    }
  }
  async #careful(modes: any, options: any[] = []) {
    const wanted = "read-only";
    const option = options.find((o) => (o.category ?? o.id) === "mode");
    if (option && flat(option).some((o) => o.value === wanted))
      await this.#ask("session/set_config_option", {
        ...{ sessionId: this.#session, configId: option.id, value: wanted },
      });
    else if (modes?.availableModes?.some((m: any) => m.id === wanted))
      await this.#ask("session/set_mode", {
        ...{ sessionId: this.#session, modeId: wanted },
      });
  }
  /** Sign in in the way the agent offers, usually in the browser. */
  async signIn(methodId: string) {
    this.state = "starting";
    this.host.changed();
    try {
      await this.#ask("authenticate", { methodId }, 300_000);
      await this.#begin();
    } catch (error) {
      if ((this.state as string) === "ended") return;
      this.error =
        error instanceof Failure && error.what === "slow" ? "slow" : "sign-in";
      this.state = "sign-in";
      this.host.changed();
    }
  }
  async retry() {
    this.state = "starting";
    this.host.changed();
    await this.#begin().catch(() => this.end("closed"));
  }
  /** The model and how long it thinks, where the agent offers a choice. */
  #options(all: any[] | undefined) {
    if (!Array.isArray(all)) return;
    this.choices = all
      .filter(
        (o) =>
          o.type === "select" &&
          ["model", "thought_level"].includes(o.category),
      )
      .map((o) => ({
        id: o.id,
        name: String(o.name),
        now: String(o.currentValue),
        options: flat(o),
      }));
  }
  async choose(configId: string, value: string) {
    const sessionId = this.#session;
    const reply = await this.#ask("session/set_config_option", {
      ...{ sessionId, configId, value },
    }).catch(() => undefined);
    this.#options(reply?.configOptions);
    this.host.changed();
  }

  #tell(message: object) {
    return this.host.call("agentSend", {
      chat: this.link,
      message: { jsonrpc: "2.0", ...message },
    });
  }
  #ask(method: string, params: object, wait = 0) {
    const id = ++this.#count;
    return new Promise<any>((done, fail) => {
      const timer =
        wait &&
        setTimeout(
          () => (this.#open.delete(id), fail(new Failure("slow"))),
          wait,
        );
      this.#open.set(id, (message) => {
        clearTimeout(timer);
        this.#open.delete(id);
        const { error, result } = message;
        if (error)
          fail(new Failure(String(error.message ?? "error"), error.code));
        else done(result ?? {});
      });
      void this.#tell({ id, method, params }).then(({ error }) => {
        if (error) this.#open.get(id)?.({ error: { message: error } });
      });
    });
  }
  /** Collect what has arrived. A short pause between the parts of an answer is enough for the eye. */
  async #pump() {
    while (this.state !== "ended") {
      const { events, error } = await this.host.call("agentNext", {
        chat: this.link,
      });
      if ((this.state as string) === "ended") return;
      if (error) return this.end("closed");
      for (const event of events) {
        if (event.closed) return this.end("closed");
        if (event.call !== undefined) this.call(event);
        else if (event.message) this.#heard(event.message);
      }
      if (events.length) this.host.changed();
      const waits = this.state === "ready" || this.state === "sign-in";
      await new Promise((go) => setTimeout(go, waits ? 400 : 70));
    }
  }
  #heard(message: any) {
    const { id, method, params } = message;
    if (method === undefined) return this.#open.get(id)?.(message);
    if (method === "session/update") return this.#update(params?.update ?? {});
    if (id === undefined) return;
    if (method === "session/request_permission")
      return void this.#permission(id, params ?? {});
    void this.#tell({ id, error: { code: -32601, message: "Unknown method" } });
  }

  // ---- What the agent says ----

  #update(update: any) {
    const kind = update.sessionUpdate;
    if (kind === "agent_message_chunk" || kind === "agent_thought_chunk") {
      const text = update.content?.type === "text" ? update.content.text : "";
      if (!text || this.state !== "busy") return;
      const as = kind === "agent_message_chunk" ? "agent" : "thought";
      const last = this.entries.at(-1);
      if (last?.kind === as) last.text += text;
      else this.entries.push({ kind: as, text });
    } else if (kind === "tool_call" || kind === "tool_call_update") {
      const id = String(update.toolCallId);
      const old = this.#calls.get(id) ?? {};
      const call = {
        ...old,
        ...Object.fromEntries(
          Object.entries(update).filter(([, value]) => value != null),
        ),
        _meta: { ...old._meta, ...update._meta },
      };
      this.#calls.set(id, call);
      // The tools of DocGit are listed when they run, with their real names.
      if (this.#own(call)) return;
      const state =
        call.status === "completed"
          ? "done"
          : call.status === "failed"
            ? "failed"
            : "running";
      const known = this.entries.find((e) => e.kind === "tool" && e.id === id);
      const name = String(call.title || call.name || "…").slice(0, LONGEST);
      if (known?.kind === "tool") Object.assign(known, { state, name });
      // An agent that names its call later may still turn out to call one of ours.
      else if (call.title && !JSON.stringify(call).includes(this.#server))
        this.entries.push({ kind: "tool", id, own: false, name, state });
    } else if (kind === "plan") {
      const steps = (update.entries ?? []).map((e: any) => ({
        text: String(e.content),
        state: String(e.status),
      }));
      const last = [...this.entries]
        .reverse()
        .find((e) => e.kind === "plan" || e.kind === "you");
      if (last?.kind === "plan") last.steps = steps;
      else this.entries.push({ kind: "plan", steps });
    } else if (kind === "config_option_update")
      this.#options(update.configOptions);
  }
  /**
   * Whether this is a call of a tool of DocGit in this conversation. Only fields that the program
   * itself writes count, never a title or a command, which the model could make up.
   */
  #own(call: any) {
    const meta = call._meta ?? {};
    // Seen in Vibe 3.2.9, with its two ways of running tools.
    const names = (name: unknown) =>
      tools.some(
        (tool) =>
          name === `mcp_${this.#server}.${tool.name}` ||
          name === `${this.#server}_${tool.name}`,
      );
    if (this.agent === "vibe") return names(meta.tool_name);
    if (this.agent === "codex")
      return (
        meta.is_mcp_tool_call === true &&
        call.rawInput?.server === this.#server &&
        tools.some((tool) => tool.name === call.rawInput.tool)
      );
    return false;
  }

  // ---- What needs a yes ----

  /** The agent asks for one of its own tools, or for one of ours. */
  async #permission(id: unknown, params: any) {
    const asked = params.toolCall ?? {};
    const known = this.#calls.get(String(asked.toolCallId)) ?? {};
    const call = {
      ...known,
      ...asked,
      _meta: { ...known._meta, ...asked._meta },
    };
    const options: any[] = params.options ?? [];
    const pick = (kind: string) =>
      options.find((o) => o.kind === kind)?.optionId;
    // DocGit asks by itself where that is needed.
    const ours =
      this.#own(call) &&
      (this.agent !== "codex" || params._meta?.is_mcp_tool_approval === true);
    let yes = ours;
    if (!ours && this.state === "busy") {
      const input = call.rawInput?.command ?? call.rawInput;
      const detail =
        typeof input === "string" ? input : input ? JSON.stringify(input) : "";
      const name = String(call.title || call.name || "…").slice(0, LONGEST);
      yes =
        (await this.question(
          false,
          name,
          detail && detail !== name ? [{ text: detail.slice(0, 2000) }] : [],
          120_000,
        )) === "yes";
    }
    // Never for more than this one time.
    const optionId = pick(yes ? "allow_once" : "reject_once");
    void this.#tell({
      id,
      result: {
        outcome: optionId
          ? { outcome: "selected", optionId }
          : { outcome: "cancelled" },
      },
    });
  }
  // ---- What the person says ----

  /** The agent has stopped waiting, so it learns of the answer in a message. */
  protected told(news: string) {
    this.deliver({ text: "", context: `(DocGit: ${news} Go on from there.)` });
  }
  protected readonly unanswered =
    "The person has not answered yet, and nothing was changed. End your turn now with one short sentence. DocGit will tell you the answer in a message.";

  protected async turn(parts: string[]) {
    const { stopReason } = await this.#ask("session/prompt", {
      sessionId: this.#session,
      prompt: parts.map((text) => ({ type: "text", text })),
    });
    return String(stopReason);
  }
  protected interrupt() {
    void this.#tell({
      method: "session/cancel",
      params: { sessionId: this.#session },
    });
    // An agent that does not hear it is ended.
    const turn = this.#count;
    setTimeout(() => {
      if (this.state === "busy" && this.#count === turn) this.close();
    }, 10_000);
  }
  protected leave() {
    for (const open of [...this.#open.values()])
      open({ error: { message: "closed" } });
    if (this.link) void this.host.call("agentStop", { chat: this.link });
  }
}

/** The options of a choice, without the groups they may come in. */
function flat(option: any): { value: string; name: string }[] {
  return (option.options ?? [])
    .flatMap((o: any) => (Array.isArray(o.options) ? o.options : [o]))
    .map((o: any) => ({ value: String(o.value), name: String(o.name) }));
}
