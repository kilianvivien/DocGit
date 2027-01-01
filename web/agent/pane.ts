import { formatLabel } from "../toolbar.js";
import { upgradeDraft } from "./proposals.js";
// The conversation beside the text: choosing an agent, what was said and done, the questions it
// asks, and the message field.
import { iconButton, iconOf } from "../icons.js";
import { readable } from "../editor.js";
import {
  type Agent,
  agentNames,
  agents,
  Chat,
  type Kept,
  outside,
  type Talk,
} from "./chat.js";
import { Api } from "./api.js";
import { Link } from "./link.js";
import { native } from "../native.js";
import { menuUnder } from "../context.js";
import { consent, lookForService, service, watchService } from "./service.js";
import { setUpService } from "./setup.js";
import { markdown } from "./markdown.js";
import { type Desk, type Line, tools } from "./tools.js";
import { acting, wish, words } from "./words.js";
import { type Access, accesses, type Entry } from "./work.js";

export type Installed = Record<
  Agent,
  { installed: boolean; program: string | null; chosen: boolean }
>;
type Host = {
  desk: Desk;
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
export const offered: Agent[] = native ? agentNames : ["api"];
/** The agent that the person chose, which starts by itself. Nothing before the first time. */
export const chosenAgent = (): Agent | undefined => {
  const kept = keep("usual") as Agent;
  // A web page can start no program.
  return offered.includes(kept) ? kept : undefined;
};
export const usualAgent = (): Agent =>
  chosenAgent() ?? (native ? "vibe" : "api");
export const usualAccess = (): Access => {
  const kept = keep("access") as Access;
  return accesses.includes(kept) ? kept : "ask";
};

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

const REMOVE = "claude mcp remove --scope user docgit";

export type AgentPane = ReturnType<typeof createAgentPane>;
export function createAgentPane(host: Host) {
  const root = node("section", "agent");
  let french = host.french();
  let t = words(french);
  let file: string | undefined;
  let chat: Talk | undefined;
  /** The tools are open to an agent that the person runs. Never beside a conversation. */
  let link: Link | undefined;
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
  /** The agent that was just chosen here. It becomes the usual one when it starts. */
  let picked: Agent | undefined;
  /** The person stopped or left something here, so nothing starts by itself. */
  let held = false;
  /** The message field is wanted as soon as there is one. */
  let eager = false;
  /** What to ask once the agent is there. */
  let pending = "";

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
    const about = (chat ?? link)?.keep();
    if (!about?.title || !file) return;
    await host.call("agentKeep", { file, chat: about });
    past = undefined;
  }
  function end() {
    const [talk, tie] = [chat, link];
    chat = link = undefined;
    talk?.close();
    tie?.close();
  }
  function begin(earlier?: Kept) {
    // A resumed review has the same words but now belongs to a live agent.
    // Replace the disabled controls and bind them to this conversation.
    drawn = [];
    chat?.close();
    link?.close();
    reading = undefined;
    view = "talk";
    agent = earlier?.agent ?? agent;
    if (picked === agent || !chosenAgent()) keep("usual", agent);
    picked = undefined;
    held = false;
    // One that starts by itself does not take the keys away from the text.
    const near = eager || root.contains(document.activeElement);
    eager = false;
    const own = file;
    const lent = {
      desk: host.desk,
      call: host.call,
      here: () => host.file() === own,
      who: (name: string) => {
        const author = host.author();
        return author ? `${name} (${t.for} ${author})` : name;
      },
      changed: () => (chat || link) && changed(),
      rest: () => void store(),
    };
    chat = link = undefined;
    if (outside(agent)) {
      link = new Link(agent, access, lent, earlier);
      void link.start();
      changed();
      if (near) log.focus();
      return;
    }
    chat =
      agent === "api"
        ? new Api(access, lent, earlier)
        : new Chat(agent, access, lent, earlier);
    void chat.start();
    const words = pending;
    pending = "";
    if (words) send(words);
    changed();
    foot.hidden = false;
    if (near) field.focus();
  }
  /** On screen, and nothing lies over it. */
  const seen = () =>
    !root.hidden &&
    !!root.offsetParent &&
    !document.querySelector("dialog[open]");
  /** The usual agent starts as soon as its pane is opened. */
  function arrive() {
    const one = chosenAgent();
    if (!one || !file || !installed || !seen()) return;
    if (held || chat || link || reading || asking || changing) return;
    if (view !== "talk") return;
    agent = one;
    // DocGit does not start an agent outside, and may not know where it is.
    if (installed[one].installed || keep("met-" + one) === "yes") start();
    else draw();
  }
  /** Another agent from now on. Its conversation takes the place of this one, which is kept. */
  function turnTo(one: Agent) {
    if ((chat ?? link)?.agent === one && (chat ?? link)?.state !== "ended")
      return field.focus();
    end();
    reading = undefined;
    asking = changing = false;
    goOn = undefined;
    view = "talk";
    agent = picked = one;
    eager = held = true;
    if (installed?.[one].installed || keep("met-" + one) === "yes") start();
    else changed();
  }
  /** Another service is asked about again. */
  const about = () => (agent === "api" ? consent() : agent);
  const agreed = () => (keep("agreed") ?? "").split(",").includes(about());
  /** Nothing starts before the person knows where the words go. */
  function start(earlier?: Kept) {
    agent = earlier?.agent ?? agent;
    if (agent === "api" && !service.url) {
      changing = true;
      end();
      reading = undefined;
      return draw();
    }
    if (agreed()) return begin(earlier);
    asking = true;
    goOn = earlier;
    const near = eager || root.contains(document.activeElement);
    draw();
    // It is drawn in a moment.
    if (near)
      queueMicrotask(() => log.querySelector<HTMLElement>(".prime")?.focus());
  }
  let goOn: Kept | undefined;
  async function look(fresh = false) {
    if (installed && !fresh) return;
    await lookForService();
    const reply = native ? await host.call("agentList") : { agents: {} };
    if (reply.agents) installed = withService(reply.agents);
    // Before the first choice, one that is here comes first. A choice is never changed.
    if (installed && !picked && !chosenAgent() && !installed[agent].installed)
      agent = offered.find((name) => installed![name].installed) ?? agent;
    draw();
    arrive();
  }

  const withService = (agents: object) =>
    ({
      ...agents,
      api: { installed: !!service.url, program: null, chosen: false },
    }) as Installed;
  /** The person is choosing a service, or another one. */
  let changing = false;
  let form: HTMLElement | undefined;
  function serviceForm() {
    // One form for all drawings, so that nothing typed is lost.
    return (form ??= setUpService(
      french,
      () => {
        changing = false;
        form = undefined;
        start(goOn);
      },
      native || service.url
        ? () => {
            changing = false;
            form = undefined;
            draw();
          }
        : undefined,
    ));
  }
  watchService(() => {
    if (installed) installed = withService(installed);
    // The conversation belongs to the service that it began with.
    if (chat?.agent === "api") chat.close();
    if (!form?.isConnected) form = undefined;
    draw();
  });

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
    const { branch, uncommitted, context } = desk.now();
    const chosen = selection();
    const taken = chosen && chosen.words !== dropped ? chosen : undefined;
    const { reading } = desk.screen();
    const facts = [
      `branch: ${JSON.stringify(branch)}`,
      `uncommitted changes: ${uncommitted ? "yes" : "no"}`,
      context && `context documents: ${context}`,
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
      case "briefing": {
        const box = node("section", "answer");
        const plain = [];
        for (const { statement, commit, passage, quote } of entry.lines) {
          const source =
            commit && passage
              ? commit.slice(0, 10) + " · " + passage
              : french
                ? "Source non vérifiée"
                : "Unverified source";
          box.append(node("p", "", statement));
          if (commit && passage) {
            box.append(
              node("blockquote", "", quote ?? ""),
              button(
                source,
                () => void host.desk.jump(commit, passage),
                "plain",
              ),
            );
          } else box.append(node("strong", "why", source));
          plain.push(
            statement + "\n" + source + (commit ? " “" + quote + "”" : ""),
          );
        }
        const text = plain.join("\n\n");
        box.append(
          button(
            french ? "Enregistrer le compte rendu…" : "Save briefing…",
            () => host.desk.saveBriefing(text),
            "plain",
          ),
          button(
            french ? "Copier le compte rendu" : "Copy briefing",
            () =>
              void navigator.clipboard
                .writeText(text)
                .catch(() => box.append(node("pre", "", text))),
            "plain",
          ),
        );
        return box;
      }
      case "rows":
      case "proposals": {
        const tr = (en: string, fr: string) => (french ? fr : en);
        const work = reading ? undefined : (chat ?? link);
        const box = node(
          "section",
          "wish proposals",
          node(
            "strong",
            "",
            (entry.kind === "rows"
              ? tr("Proposed final text", "Texte final proposé")
              : tr("Proposed edits", "Modifications proposées")) +
              " · " +
              entry.branch,
          ),
        );
        if (entry.problem)
          box.append(
            node(
              "p",
              "why",
              entry.state
                ? tr("Check the save status.", "Vérifiez l’enregistrement.")
                : tr(
                    "Check the branch and what the agent may do, or leave out the passages that conflict.",
                    "Vérifiez la branche et ce que l’agent peut faire, ou écartez les passages en conflit.",
                  ),
            ),
          );
        let article;
        for (const item of entry.items) {
          if ("article" in item && item.article !== article) {
            article = item.article;
            if (article) box.append(node("h4", "", article));
          }
          const check = node("input");
          check.type = "checkbox";
          check.checked = !item.skip;
          check.disabled = !!entry.state || !work;
          check.onchange = () => {
            item.skip = !check.checked;
            if (entry.kind === "rows") host.desk.previewRows(entry.items);
            void store();
          };
          box.append(
            node(
              "label",
              "",
              check,
              ...("reason" in item
                ? [node("strong", "", item.reason)]
                : item.operations.flatMap(({ action: a }) => {
                    let label = "";
                    switch (a.kind) {
                      case "move":
                        label =
                          tr("Move", "Déplacer") +
                          (a.section ? tr(" section", " la section") : "") +
                          (a.before
                            ? tr(" before", " avant")
                            : tr(" after", " après"));
                        break;
                      case "insert":
                        label =
                          tr("Insert", "Insérer") +
                          " · " +
                          a.passages
                            .map((p) =>
                              p.style ? acting(p.style, french) : "¶",
                            )
                            .join(", ");
                        break;
                      case "delete":
                        label = tr("Delete", "Supprimer");
                        break;
                      case "style":
                        label =
                          tr("Style", "Style") +
                          " · " +
                          acting(a.style, french) +
                          " " +
                          (a.level ?? "");
                        break;
                      case "format": {
                        const f = a.format;
                        label = [
                          tr("Format", "Mise en forme"),
                          f.words,
                          f.mark &&
                            (f.remove ? "− " : "+ ") +
                              formatLabel(f.mark, french),
                          f.value,
                          f.align && formatLabel(f.align, french),
                          f.new_page === undefined
                            ? ""
                            : (f.new_page ? "+ " : "− ") +
                              tr("page break", "saut de page"),
                        ]
                          .filter(Boolean)
                          .join(" · ");
                        break;
                      }
                      case "table":
                        label = acting(a.action, french);
                        break;
                    }
                    return label ? [node("strong", "", label)] : [];
                  })),
              ...changesOf(
                item.words === item.after
                  ? [{ text: item.words }]
                  : [{ del: item.words, ins: item.after }],
              ),
            ),
          );
          if (item.changed && !entry.state)
            box.append(
              node(
                "p",
                "why",
                tr(
                  "Passage changed. Review it again.",
                  "Passage modifié. Vérifiez-le à nouveau.",
                ),
              ),
            );
        }
        if (entry.state)
          box.append(
            node(
              "small",
              "",
              entry.state === "applied"
                ? tr("Applied selection", "Sélection appliquée")
                : tr("Discarded", "Abandonné"),
            ),
          );
        else if (work)
          box.append(
            node(
              "div",
              "pointTools",
              button(
                tr("Apply selected", "Appliquer la sélection"),
                () => void work.decide(entry, true),
                "prime",
              ),
              button(
                tr("Discard all", "Tout abandonner"),
                () => void work.decide(entry, false),
              ),
            ),
          );
        else
          box.append(
            node(
              "small",
              "",
              tr(
                "Resume the conversation to review.",
                "Reprenez la conversation pour examiner les propositions.",
              ),
            ),
          );
        return box;
      }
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
        const by = agents[(chat ?? link ?? reading)?.agent ?? agent].name;
        const about = own
          ? `${by} ${t.wants} ${wish(name, french)}`
          : `${by} ${t.ownTool}`;
        const card = node("section", "wish", node("strong", "", about));
        card.setAttribute("aria-label", about);
        card.classList.toggle("open", open);
        if (!own)
          card.append(node("code", "", name), node("small", "", t.ownToolHint));
        if (entry.changed && open)
          card.append(
            node(
              "p",
              "why",
              french
                ? "Le projet a changé. Relisez cette demande avant de l’autoriser."
                : "The project has changed. Read this request again before you allow it.",
            ),
          );
        const shown = node("div", "wishLines", ...changesOf(lines));
        if (lines.length) card.append(shown);
        if (answer) card.append(node("small", "", t.answers[answer]));
        const work = chat ?? link;
        if (!open || !work) return card;
        const reply =
          (yes: boolean, always = false) =>
          () => {
            void work.answer(id, yes, always);
            access = work.access;
            if (chat) field.focus();
            else log.focus();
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
          said.append(
            node("small", "", " " + (t.errors[entry.text] ?? entry.text)),
          );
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
      const live = end === entries.length && (chat ?? link)?.open;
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
    const at = document.activeElement as HTMLElement | null;
    mode = "page";
    log.replaceChildren(...parts);
    if (had && at?.isConnected) at.focus();
    else if (had) log.querySelector<HTMLElement>("button, select")?.focus();
  }

  function heading() {
    const now = chat ?? link ?? reading;
    const about = now && "title" in now ? now.title : "";
    const title =
      view === "past"
        ? t.history
        : now
          ? about || agents[now.agent].name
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
    const many = offered.length > 1 && !!chosenAgent();
    if (view === "talk" && !reading && many) {
      // The agent, and the way to another one.
      const pick = node(
        "button",
        "agentPick",
        agents[now?.agent ?? agent].name,
      );
      pick.type = "button";
      pick.append(iconOf("down"));
      pick.title = t.switchAgent;
      pick.setAttribute(
        "aria-label",
        `${agents[now?.agent ?? agent].name} · ${t.switchAgent}`,
      );
      pick.setAttribute("aria-haspopup", "menu");
      pick.onclick = () => choices(pick);
      name.replaceChildren(pick);
      if (about) name.append(node("small", "", about));
    } else if (now && view === "talk" && about)
      name.append(node("small", "", agents[now.agent].name));
    if (now && view === "talk") name.title = title;
    parts.push(name);
    {
      if (view === "talk" && !reading)
        parts.push(iconButton("history", t.history, () => void showPast()));
      if (now)
        parts.push(
          iconButton("plus", t.fresh, () => {
            const one = reading ? usualAgent() : now.agent;
            end();
            reading = goOn = undefined;
            view = "talk";
            agent = one;
            eager = true;
            start();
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

  /** The agents, the one in use marked. Those that are not here lead to how to get them. */
  function choices(from: HTMLElement) {
    const now = (chat ?? link)?.agent ?? agent;
    menuUnder(from, t.choose, [
      ...offered.map((one) => ({
        label: agents[one].name,
        icon: one === now ? "check" : undefined,
        on: one === now,
        note: installed?.[one].installed
          ? one === chosenAgent()
            ? t.isUsual
            : undefined
          : one === "api"
            ? t.keyMissing
            : t.missing,
        run: () => turnTo(one),
      })),
      "line",
      {
        label: t.settings + "…",
        icon: "sliders",
        run: () => void dispatchEvent(new Event("agentsettings")),
      },
    ]);
  }

  async function showPast() {
    view = "past";
    draw();
    if (!past && file) {
      const reply = await host.call("agentChats", { file });
      past = reply.chats ?? [];
      for (const saved of past ?? [])
        for (const entry of saved.entries) {
          if (entry.kind === "proposals") upgradeDraft(entry);
        }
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
          if ((chat ?? link)?.id === kept.id) reading = undefined;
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
    const { name, from, install, login } = agents[agent];
    if (changing && agent === "api") {
      const had = form?.contains(document.activeElement);
      const own = serviceForm();
      if (!had || !own.isConnected)
        page(node("div", "consent", node("h3", "", t.serviceTitle), own));
      return;
    }
    if (asking)
      return page(
        node(
          "div",
          "consent",
          node("h3", "", t.consentTitle(name)),
          ...(agent === "api"
            ? t.consentService
            : outside(agent)
              ? t.consentOutside
              : t.consent)(name, from).map((text) => node("p", "", text)),
          node(
            "div",
            "pointTools",
            button(
              t.agree,
              () => {
                keep(
                  "agreed",
                  [keep("agreed"), about()].filter(Boolean).join(),
                );
                asking = false;
                begin(goOn);
              },
              "prime",
            ),
            button(t.cancel, () => {
              asking = false;
              held = true;
              pending = "";
              draw();
            }),
          ),
        ),
      );
    const cards = offered.map((one) => {
      const about = installed?.[one];
      const card = button(
        "",
        () => {
          agent = picked = one;
          held = true;
          if (service.url) form = undefined;
          draw();
          log.querySelector<HTMLElement>(`[data-agent="${one}"]`)?.focus();
        },
        "agentCard",
      );
      card.dataset.agent = one;
      card.setAttribute("aria-pressed", String(one === agent));
      card.append(
        node("strong", "", agents[one].name),
        node("small", "", one === "api" ? t.serviceFrom() : agents[one].from),
        node(
          "small",
          "state",
          !about
            ? "…"
            : one === "api"
              ? about.installed
                ? t.keyReady
                : t.keyMissing
              : about.installed
                ? t.ready
                : t.missing,
        ),
      );
      if (about?.installed) card.classList.add("there");
      return card;
    });
    const group = node("div", "agentCards", ...cards);
    group.setAttribute("role", "group");
    group.setAttribute("aria-label", t.choose);
    const next = node("div", "agentNext");
    // The usual one is gone. Another one never takes its place by itself.
    const lost =
      native &&
      agent === chosenAgent() &&
      installed?.[agent].installed === false &&
      agent !== "api" &&
      !outside(agent);
    if (lost) next.append(node("p", "why", t.lostAgent(name)));
    if (agent === "api") {
      // On a web page there is nothing else to choose. The form stays until a model is chosen.
      if (!native && installed && (form || !service.url))
        next.append(serviceForm());
      else if (installed && !service.url)
        next.append(
          node("p", "", t.serviceAbout),
          button(
            t.setUpService,
            () => {
              changing = true;
              form = undefined;
              draw();
              log.querySelector<HTMLElement>("input")?.focus();
            },
            "prime",
          ),
        );
      else if (installed)
        next.append(
          ...(service.model
            ? [node("p", "", t.serviceText(name, service.model))]
            : []),
          node(
            "div",
            "pointTools",
            button(t.start, () => start(), "prime"),
            button(t.change, () => {
              changing = true;
              form = undefined;
              draw();
              log.querySelector<HTMLElement>("input:checked")?.focus();
            }),
          ),
        );
    } else if (outside(agent) && installed)
      next.append(
        node("p", "", t.outsideText(name)),
        button(t.connect, () => start(), "prime"),
        // It can also run where DocGit does not look for it, such as in another app.
        ...(installed[agent].installed
          ? []
          : [
              node("small", "", t.outsideMissing(name)),
              command(install, french),
            ]),
      );
    else if (installed?.[agent].installed)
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
      ...(native ? [group] : []),
      next,
      ...(native
        ? chosenAgent()
          ? []
          : [node("p", "remark", t.staysUsual)]
        : [node("p", "remark", t.browserMore)]),
      node("p", "remark", t.experimental),
    );
  }
  async function pickProgram(of: Agent, usual = false) {
    const reply = await host.call("agentProgram", { agent: of, usual });
    if (reply.agents) installed = withService(reply.agents);
    draw();
    return reply.error as string | undefined;
  }

  function signIn(chat: Chat): HTMLElement {
    const { name, login } = agents[chat.agent];
    const part = node(
      "section",
      "wish open",
      node("strong", "", t.signInTitle),
      node("p", "", t.signInText(name)),
    );
    const bar = node("div", "pointTools");
    chat.methods.forEach((method, i) =>
      bar.append(
        button(
          chat.methods.length > 1 ? method.name : t.signIn,
          () => void chat.signIn(method.id),
          i ? "plain" : "prime",
        ),
      ),
    );
    if (chat.methods.length) part.append(bar);
    part.append(
      node("small", "", t.signInTerminal),
      command(login, french),
      node(
        "div",
        "pointTools",
        button(t.retry, () => void chat.retry()),
      ),
    );
    if (chat.error) part.append(node("p", "why", t.errors[chat.error] ?? ""));
    return part;
  }
  /** How the agent finds DocGit, until it has come. */
  function setUp(link: Link): HTMLElement {
    const { name, login } = agents[link.agent];
    const met = keep("met-" + link.agent) === "yes";
    const part = node("section", "wish setUp");
    const first = [
      node("p", "", t.runOnce),
      ...(met && link.moved ? [command(REMOVE, french)] : []),
      command(link.command, french),
      node("small", "", t.keyHint),
    ];
    if (met && !link.moved) {
      // The agent knows the way already.
      const more = node("details", "aside", node("summary", "", t.setUpAgain));
      more.append(command(REMOVE, french), ...first);
      part.append(
        node("p", "", t.thenStart(name)),
        command(login, french),
        more,
      );
    } else
      part.append(
        node("strong", "", met && link.moved ? t.movedTitle : t.connectTitle),
        ...first,
        node("p", "", t.thenStart(name)),
        command(login, french),
      );
    part.append(
      node(
        "div",
        "pointTools",
        button(t.newKey, () => {
          void link.start(true);
        }),
      ),
    );
    return part;
  }
  function connection(link: Link) {
    const { name } = agents[link.agent];
    const end: HTMLElement[] = [];
    if (link.met) keep("met-" + link.agent, "yes");
    if (link.state === "opening") end.push(node("p", "busy", t.opening));
    else if (link.state === "ended")
      end.push(
        node(
          "div",
          "over",
          node(
            "p",
            "remark",
            link.error ? t.errors[link.error] : t.disconnected(name),
          ),
          button(t.connect, () => start(), "prime"),
        ),
      );
    else if (link.met)
      end.push(
        node("p", "remark", waiting(link) ? t.waiting : t.connected(name)),
      );
    else end.push(node("p", "busy", t.waitsFor(name)), setUp(link));
    // DocGit cannot write to it, so the person does.
    if (pending && link.open)
      end.push(node("small", "", t.askThere(name)), command(pending, french));
    entriesOf(link.entries, end);
  }
  const waiting = (work: Talk | Link) =>
    work.open && work.entries.some((e) => e.kind === "ask" && !e.answer);
  /** Another service, key or model, and then this conversation again. */
  function change(chat: Talk) {
    goOn = chat.entries.length ? chat.keep() : undefined;
    end();
    changing = true;
    form = undefined;
    draw();
  }
  function conversation(chat: Talk) {
    const end: HTMLElement[] = [];
    const waits = waiting(chat);
    if (chat.state === "starting")
      end.push(node("p", "busy", t.starting(agents[chat.agent].name)));
    else if (chat.state === "busy")
      end.push(
        node(
          "p",
          waits ? "remark" : "busy",
          waits
            ? t.waiting
            : chat instanceof Api && chat.pause
              ? t.pause(chat.pause)
              : t.working,
        ),
      );
    else if (chat.state === "sign-in") end.push(signIn(chat as Chat));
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
          ...(chat.agent === "api"
            ? [button(t.change, () => change(chat))]
            : []),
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
    const { context } = host.desk.now();
    for (const [title, prompt, icon] of [
      ...t.prompts,
      ...(context ? t.contextPrompts : []),
    ]) {
      const idea = button("", () => send(prompt), "idea");
      idea.append(iconOf(icon), title);
      list.append(idea);
    }
    return list;
  }

  /** The line under the message: what the agent may do, its model, and send or stop. */
  function buttons() {
    const work = chat ?? link;
    const on = !!work && work.state !== "ended" && view === "talk" && !reading;
    foot.hidden = !on;
    if (!on) return;
    // The person writes to an agent of their own in its window, and not here.
    field.hidden = !chat;
    const choices = chat?.choices ?? [];
    const busy = chat?.state === "busy";
    const key = [busy, !!link, work.access, !!choices.length, french].join();
    if (row.dataset.key !== key) {
      row.dataset.key = key;
      const allowed = node("select");
      allowed.setAttribute("aria-label", t.access);
      for (const one of accesses)
        allowed.add(
          new Option(t.accesses[one], one, false, one === work.access),
        );
      allowed.title = t.accessHints[work.access];
      allowed.onchange = () => {
        access = work.access = allowed.value as Access;
        draw();
        row.querySelector("select")?.focus();
      };
      const parts: HTMLElement[] = [allowed];
      if (choices.length) {
        const open = iconButton("sliders", t.options, () => {
          more.hidden = !more.hidden;
          open.setAttribute("aria-expanded", String(!more.hidden));
        });
        open.setAttribute("aria-expanded", String(!more.hidden));
        parts.push(open);
      }
      parts.push(node("span", "gap"));
      if (link) {
        const leave = button(t.disconnect, () => link?.close());
        row.replaceChildren(...parts, leave);
        more.hidden = true;
        return;
      }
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
    const about = JSON.stringify(choices);
    if (more.dataset.key !== about) {
      more.dataset.key = about;
      more.replaceChildren(
        ...choices.map(({ id, name, now, options }) => {
          const select = node("select");
          for (const { value, name } of options)
            select.add(new Option(name, value, false, value === now));
          select.onchange = () => void chat?.choose(id, select.value);
          return node("label", "", name || t.options, select);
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
      const pending = (chat ?? link)?.entries.find(
        (e) => e.kind === "rows" && !e.state,
      );
      host.desk.previewRows(pending?.kind === "rows" ? pending.items : []);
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
      else if (link && !asking) connection(link);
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
    waits: () => !!(chat ?? link) && waiting((chat ?? link)!),
    /** The tools are open to an agent outside of DocGit: "waits" for it, or it is "here". */
    link: () => (link?.open ? (link.met ? "here" : "waits") : ""),
    /** The language, the project or the selection may have changed. */
    refresh() {
      const now = host.file();
      if (host.french() !== french) {
        french = host.french();
        t = words(french);
        drawn = [];
        mode = "";
        for (const part of [row, more, chip, head]) part.dataset.key = "";
        form = undefined;
        texts();
        draw();
      }
      if (now !== file) {
        end();
        reading = past = undefined;
        view = "talk";
        asking = false;
        file = now;
        held = eager = false;
        picked = undefined;
        pending = "";
        agent = usualAgent();
        access = usualAccess();
        field.value = draft = "";
        draw();
        host.signal();
      }
      if (!root.hidden && root.isConnected && !installed) void look();
      else arrive();
      selected();
    },
    /** The person opened the pane, which is a new chance for the usual agent. */
    enter() {
      if (chat || link || asking || changing || !chosenAgent()) return;
      picked = undefined;
      held = false;
      agent = usualAgent();
    },
    /** Ask the usual agent something, now or as soon as it is there. */
    say(text: string) {
      if (chat && chat.state !== "ended") return send(text);
      pending = text;
      if (link?.open) return draw();
      end();
      held = false;
      eager = true;
      arrive();
      draw();
    },
    /** Open the message field with these words in it, or with an empty one. */
    focus() {
      if (!foot.hidden && chat) return field.focus();
      eager = !!chosenAgent() && !held;
      log.querySelector<HTMLElement>("button")?.focus();
    },
    /** The settings have changed. */
    settle() {
      if (!chat && !link) {
        agent = usualAgent();
        picked = undefined;
        held = false;
        access = usualAccess();
      }
      installed = undefined;
      void look();
    },
    pickProgram,
    /** The import dialog cannot host the consent screen or an outside agent's window. */
    connected() {
      const work = chat ?? (link?.met && link.open ? link : undefined);
      return work && work.state !== "ended"
        ? {
            id: work.id,
            name: agents[work.agent].name,
            external: work === link,
          }
        : undefined;
    },
    /** The name of the agent that would do a new task, if one can. */
    usual() {
      const one = (chat ?? link)?.agent ?? chosenAgent();
      if (!one) return;
      if (installed && !installed[one].installed && !outside(one)) return;
      return one === "api" && !service.url ? undefined : agents[one].name;
    },
    /** Which agents are on this computer. Nothing in a browser. */
    async installed(fresh = false) {
      await look(fresh);
      return installed;
    },
    /** Forget the conversation on the page as well. */
    reset() {
      end();
      reading = past = undefined;
      view = "talk";
      draw();
      host.signal();
    },
    /** End the conversation, for example because it is turned off. */
    close() {
      chat?.close();
      link?.close();
    },
  };
}
