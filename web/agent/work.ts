// What an agent does with the tools of DocGit, whether DocGit started it or the person did: its calls
// are checked, allowed and run here, and become entries that the pane shows.
import { type Desk, type Line, misfit, Refusal, tools } from "./tools.js";

import {
  actions,
  replay,
  draft,
  propose,
  review,
  type Proposals,
} from "./proposals.js";

/** Read only, ask before each change, or make changes. */
export type Access = "read" | "ask" | "edit";
export const accesses: Access[] = ["read", "ask", "edit"];

type RowSet = {
  kind: "rows";
  branch: string;
  items: import("../board.js").RowProposal[];
  state?: "applied" | "discarded";
  problem?: boolean;
};
export type Entry =
  | RowSet
  | Proposals
  | {
      kind: "briefing";
      lines: {
        statement: string;
        commit?: string;
        passage?: string;
        quote?: string;
      }[];
    }
  | { kind: "you"; text: string; about?: string }
  | { kind: "agent" | "thought"; text: string }
  | {
      kind: "tool";
      id: string;
      /** One of the tools of DocGit. Others belong to the agent. */
      own: boolean;
      name: string;
      state: "running" | "done" | "failed" | "refused";
      lines?: Line[];
      why?: string;
    }
  | {
      kind: "ask";
      id: string;
      own: boolean;
      name: string;
      lines: Line[];
      changed?: boolean;
      /** `late`: the agent no longer waits, but the person can still answer. */
      answer?: "yes" | "no" | "late" | "gone";
    }
  | { kind: "plan"; steps: { text: string; state: string }[] }
  | {
      kind: "note";
      what: "stopped" | "late" | "ended" | "limit";
      text?: string;
    };

/** Agents give up on a tool after 60 seconds. The answer has to come before. */
const PATIENCE = 50_000;
export const LONGEST = 400;

export type Host = {
  desk: Desk;
  call(action: string, message?: any): Promise<any>;
  /** The project that this conversation is about is still the one on the page. */
  here(): boolean;
  /** The signature of what the agent does. */
  who(agent: string): string;
  changed(): void;
  /** A turn is over: a good time to keep the conversation. */
  rest(): void;
};
export abstract class Work {
  entries: Entry[] = [];
  /** The name that the desktop host gave to this connection. */
  protected link = "";
  /** How long a question waits. With 0 for as long as the person likes. */
  protected patience = PATIENCE;
  #answers = new Map<string, (yes: boolean) => void>();
  #work: Promise<unknown> = Promise.resolve();

  constructor(
    /** The agent, as the person and the history see it. */
    public name: string,
    public access: Access,
    protected host: Host,
  ) {}
  /** Whether the agent may call a tool now. */
  abstract get open(): boolean;
  /** What the agent hears when nobody has answered in time. */
  protected abstract readonly unanswered: string;
  /** An answer that came later, for the agent. */
  protected abstract told(news: string): void;
  /** What the agent has to know beside the answer of a tool. */
  protected news(): string[] {
    return [];
  }

  // ---- What needs a yes ----

  /** Show a card, and wait for the answer or until the agent would give up. */
  protected question(
    own: boolean,
    name: string,
    lines: Line[],
    wait: number,
    id: string = crypto.randomUUID(),
  ) {
    const entry: Entry & { kind: "ask" } = {
      kind: "ask",
      id,
      own,
      name,
      lines,
    };
    this.entries.push(entry);
    this.host.changed();
    return new Promise<"yes" | "no" | "late">((done) => {
      const timer =
        wait &&
        setTimeout(() => {
          this.#answers.delete(id);
          entry.answer = own ? "late" : "gone";
          this.host.changed();
          done("late");
        }, wait);
      this.#answers.set(id, (yes) => {
        clearTimeout(timer);
        this.#answers.delete(id);
        entry.answer = yes ? "yes" : "no";
        this.host.changed();
        done(yes ? "yes" : "no");
      });
    });
  }
  #checks = new Map<string, () => boolean>();
  #late = new Map<string, () => Promise<unknown>>();
  /** The person allows an action or not. With `always`, later changes need no question. */
  async answer(id: string, yes: boolean, always = false) {
    if (yes && this.#checks.get(id)?.() === false) {
      this.host.changed();
      return;
    }
    this.#checks.delete(id);
    if (always && this.#answers.has(id)) this.access = "edit";
    const now = this.#answers.get(id);
    if (now) return now(yes);
    const late = this.#late.get(id);
    const entry = this.entries.find((e) => e.kind === "ask" && e.id === id);
    if (!late || entry?.kind !== "ask") return;
    this.#late.delete(id);
    entry.answer = yes ? "yes" : "no";
    this.host.changed();
    if (!yes) return this.told(`the person did not allow ${entry.name}.`);
    const result = JSON.stringify(await late());
    this.told(
      `the person has now allowed ${entry.name}, and it was run. The answer: ${result}.`,
    );
  }

  #applying = false;
  async decide(set: Proposals | RowSet, apply: boolean) {
    if (
      set.state ||
      this.#applying ||
      !this.entries.includes(set) ||
      !this.host.here()
    )
      return;
    if (!apply) {
      set.state = "discarded";
      this.host.changed();
      this.host.rest();
      return;
    }
    const { desk } = this.host;
    this.#applying = true;
    set.problem = false;
    try {
      const selected = set.items.map((i) => !i.skip);
      const unchanged = () =>
        set.items.every((item, i) => !item.skip === selected[i]);
      if (set.kind === "rows") {
        if (
          this.access === "read" ||
          desk.now().branch !== set.branch ||
          (await desk.save())
        )
          throw new Refusal("Save before reviewing the table.");
        const revision = desk.revision();
        const allowed = () =>
          unchanged() &&
          revision === desk.revision() &&
          this.host.here() &&
          this.access !== "read" &&
          desk.now().branch === set.branch;
        if (
          !allowed() ||
          !(await desk.table({ applyRows: set.items, allowed }))
        )
          throw new Refusal("Review the table again.");
        set.state = "applied";
        return;
      }
      await desk.writing();
      if (
        !this.host.here() ||
        !unchanged() ||
        this.access === "read" ||
        desk.now().branch !== set.branch
      )
        throw new Refusal("branch");
      if (!review(desk.editor.doc, set)) return;
      if (!desk.editor.edit((tr) => replay(tr, set)))
        throw new Refusal("empty");
      set.state = "applied";
      if (await desk.save()) set.problem = true;
    } catch {
      set.problem = true;
    } finally {
      this.#applying = false;
      this.host.changed();
      this.host.rest();
    }
  }
  // ---- The tools ----

  protected call({ call, tool: name, arguments: args }: any) {
    // The numbers of the calls begin again with each connection.
    const chat = this.link;
    const answer = (result: unknown, failed = false) => {
      const news = this.news();
      if (news.length) result = { news, answer: result };
      void this.host.call("agentAnswer", { chat, call, result, failed });
    };
    // One after the other, in the order they came.
    this.#work = this.#work.then(() => this.#run(name, args, answer));
  }
  /** The same for an agent whose words arrive here. */
  protected perform(name: string, args: any) {
    return new Promise<{ result: unknown; failed: boolean }>((done) => {
      void this.#run(name, args, (result, failed = false) =>
        done({ result, failed }),
      );
    });
  }
  async #run(
    name: string,
    args: any,
    answer: (result: unknown, failed?: boolean) => void,
  ) {
    const tool = tools.find((tool) => tool.name === name);
    if (!tool || !this.open)
      return answer("The conversation is not waiting for this.", true);
    const wrong = misfit(tool.inputSchema, args);
    if (wrong) return answer(wrong, true);
    const { desk, here, who } = this.host;
    const pending = this.entries.find(
      (e): e is Proposals => e.kind === "proposals" && !e.state,
    );
    const rows = this.entries.find(
      (e): e is RowSet => e.kind === "rows" && !e.state,
    );
    if (
      name === "docgit_propose_row" &&
      this.access !== "read" &&
      (rows || args.draft)
    ) {
      const branch = desk.now().branch;
      const ready = () =>
        here() &&
        !this.#applying &&
        !rows?.state &&
        (!rows || rows.branch === branch) &&
        branch === desk.now().branch &&
        this.access !== "read";
      const item =
        ready() &&
        ((await desk.table({ ...args, draft: true })) as
          | RowSet["items"][number]
          | undefined);
      if (!item || !ready())
        return answer("Read the comparison row again before proposing.", true);
      const set: RowSet = rows ?? { kind: "rows", branch, items: [] };
      const old = set.items.find((p) => p.row === item.row);
      if (old?.skip) return answer("The person excluded this row.", true);
      if (old) Object.assign(old, item);
      else set.items.push(item);
      if (!rows) this.entries.push(set);
      this.host.changed();
      this.host.rest();
      return answer({ draft: true, rows: set.items.length, committed: false });
    }
    const edits = actions(name, args);
    if (
      edits &&
      this.access === "ask" &&
      (pending ||
        args.draft ||
        edits.length > 1 ||
        (name === "docgit_insert" && args.passages.length > 1))
    ) {
      try {
        if (!here() || this.#applying)
          throw new Refusal("Wait for the current review.");
        const set = propose(desk.editor.doc, desk.now().branch, edits, pending);
        if (pending) Object.assign(pending, set);
        else this.entries.push(set);
        this.host.changed();
        this.host.rest();
        return answer({
          draft: true,
          passages: set.items.length,
          applied: false,
        });
      } catch (e) {
        return answer(
          e instanceof Refusal ? e.message : "Could not prepare the draft.",
          true,
        );
      }
    }
    let lines: Line[] = [];
    try {
      lines = tool.kind === "read" ? [] : (tool.preview?.(args, desk) ?? []);
    } catch {}
    const entry: Entry & { kind: "tool" } = {
      ...{ kind: "tool", id: crypto.randomUUID(), own: true, name },
      state: "running",
      ...(lines.length && { lines: short(lines) }),
    };
    const act = async () => {
      if (!this.entries.includes(entry)) this.entries.push(entry);
      this.host.changed();
      try {
        if (!here())
          throw new Refusal(
            "The person has opened another project. This conversation is about the one before.",
          );
        const withDraft =
          pending &&
          pending.branch === desk.now().branch &&
          ["docgit_read", "docgit_find"].includes(name) &&
          !args.version;
        const result = await tool.run(
          args,
          withDraft
            ? { ...desk, draft: draft(desk.editor.doc, pending) }
            : desk,
          who(this.name),
        );
        if (name === "docgit_briefing" && Array.isArray(result) && here())
          this.entries.push({ kind: "briefing", lines: result });
        entry.state = "done";
        return { result, failed: false };
      } catch (error) {
        entry.state = "failed";
        entry.why =
          error instanceof Refusal ? error.message : "DocGit could not do it.";
        return { result: entry.why, failed: true };
      } finally {
        this.host.changed();
      }
    };
    if (tool.kind !== "read") {
      if (this.access === "read") {
        this.entries.push({ ...entry, state: "refused" });
        return answer(
          "This conversation is read only, so nothing was changed. The person can change that at the bottom of the Agent pane. Answer in words instead.",
          true,
        );
      }
      if (tool.always || this.access === "ask") {
        const id = crypto.randomUUID();
        // The editor document is immutable. Include unsaved typing as well as
        // changes to history, decisions, context, comments and branch names.
        const snapshot = () => {
          // Saving the very same editor document refreshes the computed diff.
          // That refresh is not another change for the person to approve.
          const {
            branch,
            branches,
            history,
            comments,
            page,
            context,
            undo,
            redo,
          } = desk.now();
          return JSON.stringify([
            desk.revision(),
            branch,
            branches,
            history[0]?.id,
            comments,
            page,
            context,
            undo,
            redo,
          ]);
        };
        let shown = snapshot();
        let doc = desk.editor.doc;
        this.#checks.set(id, () => {
          if (!here()) return false;
          const state = snapshot();
          if (state === shown && doc.eq(desk.editor.doc)) return true;
          const card = this.entries.find(
            (e) => e.kind === "ask" && e.id === id,
          );
          if (card?.kind === "ask") {
            card.changed = true;
            card.lines = [{ text: desk.now().branch }];
            try {
              card.lines.push(...(tool.preview?.(args, desk) ?? []));
            } catch {
              return false;
            }
            shown = state;
            doc = desk.editor.doc;
          }
          return false;
        });
        const said = await this.question(true, name, lines, this.patience, id);
        if (said === "late") {
          this.#late.set(id, act);
          return answer(this.unanswered, true);
        }
        if (said === "no")
          return answer(
            "The person did not allow this. Nothing was changed. Do not try it another way. Ask what they prefer.",
            true,
          );
      }
    }
    const { result, failed } = await act();
    answer(result, failed);
  }

  /** No question waits any more. */
  protected decline() {
    for (const answer of [...this.#answers.values()]) answer(false);
  }
  /** Nothing runs any more, whatever the agent said of it last. */
  protected still() {
    for (const entry of this.entries)
      if (entry.kind === "tool" && entry.state === "running")
        entry.state = "failed";
  }
  /** The connection is over. */
  protected settle() {
    this.decline();
    this.#late.clear();
    this.#checks.clear();
    for (const entry of this.entries)
      if (entry.kind === "ask" && entry.answer === "late")
        entry.answer = "gone";
    this.still();
  }
}

const short = (lines: Line[]) =>
  lines.slice(0, 20).map((line) => {
    const cut = (text?: string) =>
      text && text.length > LONGEST ? text.slice(0, LONGEST - 1) + "…" : text;
    return {
      ...line,
      text: cut(line.text),
      del: cut(line.del),
      ins: cut(line.ins),
    };
  });
