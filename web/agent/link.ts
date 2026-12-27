// The tools of DocGit, open to an agent that the person runs outside of it, such as Claude Code. The
// person talks to it in its own window. DocGit does not start it, sign it in or write to it: it only
// answers its calls, with the same questions and the same undo as for any other agent.
import { type Agent, agents } from "./chat.js";
import { introduction } from "./skills.js";
import { descriptions } from "./tools.js";
import { type Access, type Host, Work } from "./work.js";

const LONG = 400;

export class Link extends Work {
  state: "opening" | "open" | "ended" = "opening";
  /** Why it ended, as a short name. */
  error = "";
  /** What the person runs once, so that the agent finds DocGit. It holds the key to the tools. */
  command = "";
  /** The address is not the one that the agent may know. */
  moved = false;
  /** The agent has come. */
  met = false;
  #news: string[] = [];
  #tries = 0;

  constructor(
    readonly agent: Agent,
    access: Access,
    host: Host,
  ) {
    super(agents[agent].name, access, host);
  }

  /** With `fresh`, a new key. An agent that has only the old one is refused from then on. */
  async start(fresh = false) {
    const turn = ++this.#tries;
    this.settle();
    this.met = false;
    const reply = await this.host.call("agentLink", {
      ...{ tools: descriptions(), instructions: introduction, fresh },
    });
    if ((this.state as string) === "ended") {
      if (reply.chat) void this.host.call("agentStop", { chat: reply.chat });
      return;
    }
    if (reply.error) return this.#end("link");
    this.link = reply.chat;
    this.moved = reply.new;
    this.command = `claude mcp add --scope user --transport http docgit ${reply.url} --header "Authorization: Bearer ${reply.token}"`;
    this.state = "open";
    this.host.changed();
    void this.#pump(turn);
  }
  async #pump(turn: number) {
    while (this.state === "open" && turn === this.#tries) {
      const { events, error } = await this.host.call("agentNext", {
        chat: this.link,
      });
      if ((this.state as string) === "ended" || turn !== this.#tries) return;
      // Another window has opened its tools, or the host has started again.
      if (error) return this.#end("elsewhere");
      for (const event of events) {
        this.met = true;
        if (event.call !== undefined) this.call(event);
      }
      // A connection can stay open for days.
      const old = this.entries.length - LONG;
      if (old > 0) this.entries.splice(0, old + LONG / 4);
      if (events.length) this.host.changed();
      await new Promise((go) => setTimeout(go, events.length ? 70 : 250));
    }
  }

  get open() {
    return this.state === "open";
  }
  protected readonly unanswered =
    "The person has not answered yet, and nothing was changed. Tell them that DocGit waits for their answer, and end your turn. The next docgit tool that you call says what they answered.";
  protected told(news: string) {
    this.#news.push(news);
  }
  /** What happened since the last call goes along with the next answer. */
  protected override news() {
    return this.#news.splice(0);
  }

  #end(error: string) {
    if (this.state === "ended") return;
    this.state = "ended";
    this.error = error;
    this.settle();
    if (this.link) void this.host.call("agentStop", { chat: this.link });
    this.host.changed();
  }
  close() {
    this.#end("");
  }
}
