// The conversation beside the text: choosing an agent, what was said and done, the questions it
// asks, and the message field.
import { iconButton, iconOf } from "../points.js";
import { readable } from "../editor.js";
import {
  type Access,
  accesses,
  type Agent,
  agentNames,
  agents,
  Chat,
  type Entry,
  type Kept,
} from "./chat.js";
import { markdown } from "./markdown.js";
import { type Desk, type Line, tools } from "./tools.js";
import { acting, wish, words } from "./words.js";

export type Installed = Record<
  Agent,
  { installed: boolean; program: string | null; chosen: boolean }
>;
type Host = {
  desk: Desk;
  /** In a browser there is nothing to start. */
  native: boolean;
  french(): boolean;
  /** The open project, or nothing. */
  file(): string | undefined;
  /** The name that the person signs with. */
  author(): string;
  call(action: string, message?: any): Promise<any>;
  /** Something waits for the person, or no longer does. */
  signal(): void;
};

/** A choice kept on this device. */
export function keep(key: string, value?: string) {
  try {
    if (value !== undefined) localStorage.setItem("docgit-agent-" + key, value);
    return localStorage.getItem("docgit-agent-" + key);
  } catch {
    return null;
  }
}
export const usualAgent = (): Agent => {
  const kept = keep("usual") as Agent;
  return agentNames.includes(kept) ? kept : "vibe";
};
export const usualAccess = (): Access => {
  const kept = keep("access") as Access;
  return accesses.includes(kept) ? kept : "ask";
};
export const turnedOn = () => keep("use") !== "off";

function node<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = "",
  ...inside: (string | Node)[]
) {
  const element = document.createElement(tag);
  element.className = className;
  element.append(...inside);
  return element;
}
function button(label: string, run: () => void, className = "plain") {
  const b = node("button", className, label);
  b.type = "button";
  b.onclick = run;
  return b;
}
/** A command for the terminal, with a button that copies it. */
export function command(text: string, french: boolean) {
  const t = words(french);
  const copy = button(t.copy, () => {
    void navigator.clipboard.writeText(text).then(
      () => {
        copy.textContent = t.copied;
        setTimeout(() => (copy.textContent = t.copy), 1600);
      },
      () => getSelection()?.selectAllChildren(line.firstElementChild!),
    );
  });
  const line = node("div", "command", node("code", "", text), copy);
  return line;
}

export type AgentPane = ReturnType<typeof createAgentPane>;
export function createAgentPane(host: Host) {
  const root = node("section", "agent");
  let french = host.french();
  let t = words(french);
  let file: string | undefined;
  let chat: Chat | undefined;
  let past: Kept[] | undefined;
  /** An earlier conversation that is only read. */
  let reading: Kept | undefined;
  let agent = usualAgent();
  let access = usualAccess();
  let installed: Installed | undefined;
  let view: "talk" | "past" = "talk";
  let asking = false;
  let draft = "";
  let dropped = "";
  let used = false;

  // The parts that stay while everything else is drawn again, so that nothing is lost while typing.
  const head = node("header", "agentHead");
  const log = node("div", "agentLog");
  log.setAttribute("role", "log");
  log.tabIndex = 0;
  const foot = node("footer", "agentFoot");
  const field = node("textarea");
  field.rows = 1;
  const chip = node("div", "chip");
  const row = node("div", "agentRow");
  const more = node("div", "agentMore");
  foot.append(chip, field, more, row);
  root.append(head, log, foot);

  const fit = () => {
    field.style.height = "auto";
    if (field.scrollHeight)
      field.style.height = Math.min(field.scrollHeight + 2, 180) + "px";
  };
  field.oninput = () => {
    draft = field.value;
    fit();
    buttons();
  };
  field.onkeydown = (event) => {
    if (event.isComposing || event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    send();
  };

  // ---- The project and its conversations ----

  function changed() {
    draw();
    host.signal();
  }
  async function store() {
    const about = chat?.keep();
    if (!about?.title || !file) return;
    await host.call("agentKeep", { file, chat: about });
    past = undefined;
  }
  function begin(earlier?: Kept) {
    chat?.close();
    reading = undefined;
    view = "talk";
    agent = earlier?.agent ?? agent;
    const own = file;
    chat = new Chat(
      agent,
      access,
      {
        desk: host.desk,
        call: host.call,
        here: () => host.file() === own,
        who: (name) => {
          const author = host.author();
          return author ? `${name} (${t.for} ${author})` : name;
        },
        changed: () => chat && changed(),
        rest: () => void store(),
      },
      earlier,
    );
    void chat.start();
    changed();
    field.focus();
  }
  const agreed = () => (keep("agreed") ?? "").split(",").includes(agent);
  /** Nothing starts before the person knows where the words go. */
  function start(earlier?: Kept) {
    agent = earlier?.agent ?? agent;
    if (agreed()) return begin(earlier);
    asking = true;
    goOn = earlier;
    draw();
    log.querySelector<HTMLElement>(".prime")?.focus();
  }
  let goOn: Kept | undefined;
  async function look(fresh = false) {
    if (!host.native || (installed && !fresh)) return;
    const reply = await host.call("agentList");
    if (reply.agents) installed = reply.agents;
    // The usual agent may not be here, while another one is.
    if (installed && !used && !installed[agent].installed)
      agent = agentNames.find((name) => installed![name].installed) ?? agent;
    draw();
  }

  // ---- Sending ----

  function selection() {
    const now = host.desk.editor.selection;
    if (!("words" in now) || !now.words?.trim()) return;
    const { screen } = host.desk;
    return screen().view === "write" ? now : undefined;
  }
  function send(text = draft) {
    if (!text.trim() || !chat || chat.state === "ended") return;
    const { desk } = host;
    const { branch, uncommitted } = desk.now();
    const chosen = selection();
    const taken = chosen && chosen.words !== dropped ? chosen : undefined;
    const { reading } = desk.screen();
    const facts = [
      `branch: ${JSON.stringify(branch)}`,
      `uncommitted changes: ${uncommitted ? "yes" : "no"}`,
      `the person sees: ${desk.screen().view}`,
      reading && `an old version is on screen: ${reading}`,
      taken
        ? `selected in the passages ${taken.passages!.slice(0, 20).join(", ")}: ${JSON.stringify(taken.words!.slice(0, 4000))}`
        : "nothing is selected",
    ].filter(Boolean);
    chat.send(
      text.trim(),
      taken?.words?.slice(0, 200),
      `(DocGit: ${facts.join("; ")})`,
    );
    if (text === draft) field.value = draft = "";
    dropped = "";
    fit();
    draw();
    log.scrollTop = log.scrollHeight;
  }

  // ---- Drawing ----

  const label = (name: string) =>
    tools.find((tool) => tool.name === name)?.label[Number(french)] ?? name;
  function changesOf(lines: Line[]) {
    return lines.map(({ act, text, del, ins }) => {
      const p = node("p", "proposal");
      if (act) p.append(node("small", "", acting(act, french)), " ");
      if (text) p.append(readable(text));
      if (del) p.append(node("del", "", readable(del)));
      if (del && ins) p.append(" ");
      if (ins) p.append(node("ins", "", readable(ins)));
      return p;
    });
  }
  function draught(entry: Entry): HTMLElement {
    switch (entry.kind) {
      case "you": {
        const said = node("div", "you", node("p", "", entry.text));
        if (entry.about)
          said.prepend(node("blockquote", "", readable(entry.about)));
        return said;
      }
      case "agent":
        return node("div", "answer", ...markdown(entry.text));
      case "thought":
        return node(
          "details",
          "aside",
          node("summary", "", t.thinking),
          node("p", "", entry.text.trim()),
        );
      case "tool": {
        const { name, own, state, lines, why } = entry;
        const mark = node("span", "mark");
        const title = own ? label(name) : name;
        const what = node("span", "", title);
        const line = [mark, what];
        // Colour alone says nothing to some people.
        if (state !== "done") line.push(node("small", "", t.states[state]));
        const detail = [...(lines ? changesOf(lines) : [])];
        if (why) detail.push(node("p", "why", why));
        const step = detail.length
          ? node("details", "step", node("summary", "", ...line), ...detail)
          : node("div", "step", ...line);
        step.dataset.state = state;
        return step;
      }
      case "ask": {
        const { id, own, name, lines, answer } = entry;
        const open = !answer || answer === "late";
        const by = agents[chat?.agent ?? reading?.agent ?? agent].name;
        const about = own
          ? `${by} ${t.wants} ${wish(name, french)}`
          : `${by} ${t.ownTool}`;
        const card = node("section", "wish", node("strong", "", about));
        card.setAttribute("aria-label", about);
        card.classList.toggle("open", open);
        if (!own)
          card.append(node("code", "", name), node("small", "", t.ownToolHint));
        const shown = node("div", "wishLines", ...changesOf(lines));
        if (lines.length) card.append(shown);
        if (answer) card.append(node("small", "", t.answers[answer]));
        if (!open || !chat) return card;
        const reply =
          (yes: boolean, always = false) =>
          () => {
            if (always) access = "edit";
            void chat?.answer(id, yes, always);
            field.focus();
          };
        const bar = node(
          "div",
          "pointTools",
          button(t.allow, reply(true), "prime"),
          button(t.refuse, reply(false)),
        );
        const always = tools.find((tool) => tool.name === name)?.always;
        if (own && !always && !answer)
          bar.append(button(t.allowAll, reply(true, true), "plain quiet"));
        card.append(bar);
        return card;
      }
      case "plan":
        return node(
          "section",
          "plan",
          node("small", "", t.plan),
          node(
            "ul",
            "",
            ...entry.steps.map(({ text, state }) => {
              const item = node("li", "", text);
              item.dataset.state = state;
              return item;
            }),
          ),
        );
      case "note": {
        const said = node("p", "remark", t.notes[entry.what]);
        if (entry.text && entry.what === "ended")
          said.append(node("small", "", " " + entry.text));
        return said;
      }
    }
  }
  /** Steps that follow each other and are done fold into one line. */
  function groups(entries: Entry[]) {
    const out: { key: string; make: () => HTMLElement }[] = [];
    for (let i = 0; i < entries.length; ) {
      let end = i;
      const quiet = (e?: Entry) =>
        (e?.kind === "tool" && e.state === "done") || e?.kind === "thought";
      while (quiet(entries[end])) end++;
      const live = end === entries.length && chat?.state === "busy";
      if (end - i > 2 && !live) {
        const part = entries.slice(i, end);
        const steps = part.filter((e) => e.kind === "tool").length;
        out.push({
          key: "steps " + JSON.stringify(part),
          make: () =>
            node(
              "details",
              "aside steps",
              node("summary", "", t.steps(steps || part.length)),
              ...part.map(draught),
            ),
        });
        i = end;
        continue;
      }
      const entry = entries[i++];
      out.push({ key: JSON.stringify(entry), make: () => draught(entry) });
    }
    return out;
  }
  let drawn: string[] = [];
  let mode = "";
  /** Only what is new or has changed is drawn, so opened parts and the reading place stay. */
  function entriesOf(entries: Entry[], end: HTMLElement[]) {
    const low = log.scrollHeight - log.scrollTop - log.clientHeight < 40;
    const all = groups(entries);
    if (mode !== "log") {
      log.replaceChildren();
      drawn = [];
      mode = "log";
    }
    for (const old of log.querySelectorAll(":scope > .tail")) old.remove();
    all.forEach(({ key, make }, i) => {
      if (drawn[i] === key) return;
      const made = make();
      const old = log.children[i] as HTMLElement | undefined;
      const open = old instanceof HTMLDetailsElement && old.open;
      if (made instanceof HTMLDetailsElement) made.open = open;
      if (old) old.replaceWith(made);
      else log.append(made);
      drawn[i] = key;
    });
    while (log.children.length > all.length) log.lastElementChild!.remove();
    drawn.length = all.length;
    for (const part of end) {
      part.classList.add("tail");
      log.append(part);
    }
    if (low) log.scrollTop = log.scrollHeight;
  }
  function page(...parts: HTMLElement[]) {
    const had = log.contains(document.activeElement);
    mode = "page";
    log.replaceChildren(...parts);
    if (had) log.querySelector<HTMLElement>("button, select")?.focus();
  }

  function heading() {
    const now = chat ?? reading;
    const title =
      view === "past"
        ? t.history
        : now
          ? now.title || agents[now.agent].name
          : t.title;
    const parts: HTMLElement[] = [];
    if (view === "past" || reading)
      parts.push(
        iconButton("left", t.close, () => {
          if (reading) {
            reading = undefined;
            view = "past";
          } else view = "talk";
          draw();
        }),
      );
    const name = node("strong", "", node("span", "", title));
    parts.push(name);
    if (now && view === "talk") {
      name.title = title;
      if (now.title) name.append(node("small", "", agents[now.agent].name));
    }
    if (host.native) {
      if (view === "talk" && !reading)
        parts.push(iconButton("history", t.history, () => void showPast()));
      if (chat || reading)
        parts.push(
          iconButton("plus", t.fresh, () => {
            chat?.close();
            chat = reading = undefined;
            view = "talk";
            installed = undefined;
            void look();
            changed();
          }),
        );
    }
    if (view === "talk" && !now)
      parts.push(
        iconButton("sliders", t.settings, () =>
          dispatchEvent(new Event("agentsettings")),
        ),
      );
    const key = parts.map((p) => p.outerHTML).join("");
    if (head.dataset.key === key) return;
    const label = head.contains(document.activeElement)
      ? document.activeElement!.getAttribute("aria-label")
      : "";
    head.dataset.key = key;
    head.replaceChildren(...parts);
    if (label)
      (
        [...head.querySelectorAll("button")].find(
          (b) => b.ariaLabel === label,
        ) ?? head.querySelector("button")
      )?.focus();
  }

  async function showPast() {
    view = "past";
    draw();
    if (!past && file) {
      const reply = await host.call("agentChats", { file });
      past = reply.chats ?? [];
      draw();
    }
  }
  function pastPage() {
    if (!past) return page();
    if (!past.length) return page(node("p", "remark", t.noHistory));
    const day = new Intl.DateTimeFormat(french ? "fr" : "en", {
      ...{ day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" },
    });
    const rows = past.map((kept) => {
      const open = button(
        "",
        () => {
          if (chat?.id === kept.id) reading = undefined;
          else {
            reading = kept;
            drawn = [];
            mode = "";
          }
          view = "talk";
          draw();
        },
        "pastRow",
      );
      open.append(
        node("span", "", kept.title),
        node(
          "small",
          "",
          `${agents[kept.agent]?.name ?? ""} · ${day.format(kept.time)}`,
        ),
      );
      const drop = iconButton("close", t.forget, () => void forget(kept.id));
      return node("div", "past", open, drop);
    });
    const all = button(t.forgetAll, () => {
      if (all.dataset.sure) return void forget(null);
      all.dataset.sure = "true";
      all.textContent = t.sure;
    });
    page(...rows, node("div", "pointTools", all));
  }
  async function forget(id: string | null) {
    if (!file) return;
    await host.call("agentForget", { file, chat: id });
    past = past?.filter((kept) => id !== null && kept.id !== id);
    draw();
  }

  /** The first page: who the agent is, and how to get one. */
  function welcome() {
    if (!host.native)
      return page(
        node(
          "div",
          "hello",
          iconOf("agent"),
          node("h3", "", t.browserTitle),
          node("p", "", t.browser),
        ),
      );
    const { name, from, install, login } = agents[agent];
    if (asking)
      return page(
        node(
          "div",
          "consent",
          node("h3", "", t.consentTitle(name)),
          ...t.consent(name, from).map((text) => node("p", "", text)),
          node(
            "div",
            "pointTools",
            button(
              t.agree,
              () => {
                keep("agreed", [keep("agreed"), agent].filter(Boolean).join());
                asking = false;
                begin(goOn);
              },
              "prime",
            ),
            button(t.cancel, () => {
              asking = false;
              draw();
            }),
          ),
        ),
      );
    const cards = agentNames.map((one) => {
      const about = installed?.[one];
      const card = button(
        "",
        () => {
          used = true;
          agent = one;
          keep("usual", one);
          draw();
          log.querySelector<HTMLElement>(`[data-agent="${one}"]`)?.focus();
        },
        "agentCard",
      );
      card.dataset.agent = one;
      card.setAttribute("aria-pressed", String(one === agent));
      card.append(
        node("strong", "", agents[one].name),
        node("small", "", agents[one].from),
        node(
          "small",
          "state",
          !about ? "…" : about.installed ? t.ready : t.missing,
        ),
      );
      if (about?.installed) card.classList.add("there");
      return card;
    });
    const group = node("div", "agentCards", ...cards);
    group.setAttribute("role", "group");
    group.setAttribute("aria-label", t.choose);
    const next = node("div", "agentNext");
    if (installed?.[agent].installed)
      next.append(button(t.start, () => start(), "prime"));
    else if (installed)
      next.append(
        node("p", "", t.setUpHint),
        node("small", "", t.installIt),
        command(install, french),
        node("small", "", t.signIn),
        command(login, french),
        node(
          "div",
          "pointTools",
          button(t.check, () => void look(true), "prime"),
          button(t.pick, () => void pickProgram(agent)),
        ),
      );
    page(
      node(
        "div",
        "hello",
        iconOf("agent"),
        node("h3", "", t.welcome),
        node("p", "", t.welcomeText),
      ),
      group,
      next,
      node("p", "remark", t.experimental),
    );
  }
  async function pickProgram(of: Agent, usual = false) {
    const reply = await host.call("agentProgram", { agent: of, usual });
    if (reply.agents) installed = reply.agents;
    draw();
    return reply.error as string | undefined;
  }

  function signIn(): HTMLElement {
    const { name, login } = agents[chat!.agent];
    const part = node(
      "section",
      "wish open",
      node("strong", "", t.signInTitle),
      node("p", "", t.signInText(name)),
    );
    const bar = node("div", "pointTools");
    chat!.methods.forEach((method, i) =>
      bar.append(
        button(
          chat!.methods.length > 1 ? method.name : t.signIn,
          () => void chat!.signIn(method.id),
          i ? "plain" : "prime",
        ),
      ),
    );
    if (chat!.methods.length) part.append(bar);
    part.append(
      node("small", "", t.signInTerminal),
      command(login, french),
      node(
        "div",
        "pointTools",
        button(t.retry, () => void chat!.retry()),
      ),
    );
    if (chat!.error) part.append(node("p", "why", t.errors[chat!.error] ?? ""));
    return part;
  }
  function conversation(chat: Chat) {
    const end: HTMLElement[] = [];
    const waits = chat.entries.some(
      (e) => e.kind === "ask" && !e.answer && chat.state === "busy",
    );
    if (chat.state === "starting")
      end.push(node("p", "busy", t.starting(agents[chat.agent].name)));
    else if (chat.state === "busy")
      end.push(
        node("p", waits ? "remark" : "busy", waits ? t.waiting : t.working),
      );
    else if (chat.state === "sign-in") end.push(signIn());
    else if (chat.state === "ended")
      end.push(
        node(
          "div",
          "over",
          node(
            "p",
            "remark",
            chat.error ? (t.errors[chat.error] ?? t.errors.closed) : t.ended,
          ),
          button(
            t.again,
            () => start(chat.entries.length ? chat.keep() : undefined),
            "prime",
          ),
        ),
      );
    else if (!chat.entries.length) end.push(ideas());
    for (const { text } of chat.queue)
      if (text)
        end.push(
          node(
            "div",
            "you later",
            node("small", "", t.queued),
            node("p", "", text),
          ),
        );
    entriesOf(chat.entries, end);
  }
  function ideas() {
    const list = node("div", "ideas");
    for (const [title, prompt, icon] of t.prompts) {
      const idea = button("", () => send(prompt), "idea");
      idea.append(iconOf(icon), title);
      list.append(idea);
    }
    return list;
  }

  /** The line under the message: what the agent may do, its model, and send or stop. */
  function buttons() {
    const on = !!chat && chat.state !== "ended" && view === "talk" && !reading;
    foot.hidden = !on;
    if (!on) return;
    const busy = chat!.state === "busy";
    const key = [busy, chat!.access, !!chat!.choices.length, french].join();
    if (row.dataset.key !== key) {
      row.dataset.key = key;
      const allowed = node("select");
      allowed.setAttribute("aria-label", t.access);
      for (const one of accesses)
        allowed.add(
          new Option(t.accesses[one], one, false, one === chat!.access),
        );
      allowed.title = t.accessHints[chat!.access];
      allowed.onchange = () => {
        access = chat!.access = allowed.value as Access;
        draw();
        row.querySelector("select")?.focus();
      };
      const parts: HTMLElement[] = [allowed];
      if (chat!.choices.length) {
        const open = iconButton("sliders", t.options, () => {
          more.hidden = !more.hidden;
          open.setAttribute("aria-expanded", String(!more.hidden));
        });
        open.setAttribute("aria-expanded", String(!more.hidden));
        parts.push(open);
      }
      parts.push(node("span", "gap"));
      const act = busy
        ? iconButton("square", t.stop, () => chat?.stop())
        : iconButton("send", t.send, () => send());
      act.classList.add(busy ? "halt" : "send");
      parts.push(act);
      const had = row.contains(document.activeElement);
      row.replaceChildren(...parts);
      if (had) field.focus();
    }
    const go = row.querySelector<HTMLButtonElement>(".send");
    if (go) go.disabled = !draft.trim();
    const about = JSON.stringify(chat!.choices);
    if (more.dataset.key !== about) {
      more.dataset.key = about;
      more.replaceChildren(
        ...chat!.choices.map(({ id, name, now, options }) => {
          const select = node("select");
          for (const { value, name } of options)
            select.add(new Option(name, value, false, value === now));
          select.onchange = () => void chat?.choose(id, select.value);
          return node("label", "", name, select);
        }),
      );
    }
  }
  function selected() {
    const words = chat && selection()?.words;
    const show = !!words && words !== dropped;
    chip.hidden = !show;
    if (!show || chip.dataset.key === words) return;
    chip.dataset.key = words;
    chip.replaceChildren(
      node("small", "", t.selection),
      node("span", "", words.length > 120 ? words.slice(0, 119) + "…" : words),
      iconButton("close", t.dropSelection, () => {
        dropped = words;
        chip.dataset.key = "";
        selected();
        field.focus();
      }),
    );
  }
  let soon = false;
  function draw() {
    // Many parts of an answer can arrive together.
    if (soon) return;
    soon = true;
    queueMicrotask(() => {
      soon = false;
      heading();
      if (view === "past") pastPage();
      else if (reading) {
        entriesOf(reading.entries, [
          node(
            "div",
            "pointTools",
            button(t.goOn, () => start(reading), "prime"),
          ),
        ]);
      } else if (chat && !asking) conversation(chat);
      else welcome();
      buttons();
      selected();
    });
  }
  function texts() {
    root.setAttribute("aria-label", t.title);
    field.placeholder = t.ask;
    field.setAttribute("aria-label", t.ask);
    log.setAttribute("aria-label", t.title);
  }
  more.hidden = true;
  texts();
  draw();

  return {
    element: root,
    /** Whether the person has to answer something. */
    waits: () =>
      chat?.state === "busy" &&
      chat.entries.some((e) => e.kind === "ask" && !e.answer),
    /** The language, the project or the selection may have changed. */
    refresh() {
      const now = host.file();
      if (host.french() !== french) {
        french = host.french();
        t = words(french);
        drawn = [];
        mode = "";
        for (const part of [row, more, chip, head]) part.dataset.key = "";
        texts();
        draw();
      }
      if (now !== file) {
        chat?.close();
        chat = reading = past = undefined;
        view = "talk";
        asking = false;
        file = now;
        access = usualAccess();
        field.value = draft = "";
        draw();
        host.signal();
      }
      if (!root.hidden && root.isConnected && !installed) void look();
      selected();
    },
    /** Open the message field with these words in it, or with an empty one. */
    focus() {
      if (!foot.hidden) field.focus();
      else log.querySelector<HTMLElement>("button")?.focus();
    },
    /** The settings have changed. */
    settle() {
      if (!chat) {
        agent = usualAgent();
        access = usualAccess();
      }
      installed = undefined;
      void look();
    },
    pickProgram,
    /** Which agents are on this computer. Nothing in a browser. */
    async installed(fresh = false) {
      await look(fresh);
      return installed;
    },
    /** Forget the conversation on the page as well. */
    reset() {
      const old = chat;
      chat = reading = past = undefined;
      old?.close();
      view = "talk";
      draw();
      host.signal();
    },
    /** End the conversation, for example because it is turned off. */
    close() {
      chat?.close();
    },
  };
}
