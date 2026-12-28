// The part of the settings about the agent.
import { type Agent, agents, outside } from "./chat.js";
import {
  type AgentPane,
  command,
  keep,
  offered,
  turnedOn,
  usualAccess,
  chosenAgent,
} from "./pane.js";
import { native } from "../native.js";
import { service } from "./service.js";
import { setUpService } from "./setup.js";
import { words } from "./words.js";
import { accesses } from "./work.js";

let turn = 0;
export function drawSettings(
  root: HTMLElement,
  french: boolean,
  pane: AgentPane,
  changed: () => void,
) {
  const t = words(french);
  const now = ++turn;
  const make = <K extends keyof HTMLElementTagNameMap>(
    tag: K,
    ...inside: (string | Node)[]
  ) => {
    const element = document.createElement(tag);
    element.append(...inside);
    return element;
  };
  const title = make("h3", t.title);
  const use = make("input");
  use.type = "checkbox";
  use.id = "agentUse";
  use.checked = turnedOn();
  use.onchange = () => {
    keep("use", use.checked ? "on" : "off");
    changed();
  };
  const choice = (
    label: string,
    id: string,
    options: [string, string][],
    value: string,
    kept: string,
  ) => {
    const select = make("select");
    select.id = id;
    for (const [value, name] of options) select.add(new Option(name, value));
    select.value = value;
    select.onchange = () => {
      keep(kept, select.value);
      changed();
    };
    return make("label", make("span", label), select);
  };
  const list = make("div");
  list.className = "agentList";
  const draw = async (fresh = false) => {
    const installed = await pane.installed(fresh);
    if (now !== turn || !installed) return;
    list.replaceChildren(...offered.map((name) => row(name, installed[name])));
  };
  const button = (label: string, run: () => void) => {
    const b = make("button", label);
    b.type = "button";
    b.className = "plain";
    b.onclick = run;
    return b;
  };
  const row = (
    name: Agent,
    {
      installed,
      program,
      chosen,
    }: { installed: boolean; program: string | null; chosen: boolean },
  ) => {
    const { from, install, login } = agents[name];
    const api = name === "api";
    const said = installed
      ? api
        ? t.keyReady
        : t.ready
      : api
        ? t.keyMissing
        : t.missing;
    const state = make("small", said);
    state.className = "state" + (installed ? " there" : "");
    const part = make(
      "details",
      make(
        "summary",
        make(
          "strong",
          api && !native && !service.url ? t.serviceNone : agents[name].name,
        ),
        make("small", api ? t.serviceFrom() : from),
        state,
      ),
    );
    part.dataset.agent = name;
    if (api) {
      part.append(setUpService(french, () => (part.open = false)));
      part.open = !native;
      return part;
    }
    if (program) part.append(make("code", program));
    const error = make("p");
    error.className = "why";
    const pick = async (usual: boolean) => {
      const wrong = await pane.pickProgram(name, usual);
      if (wrong) error.textContent = t.errors[wrong] ?? t.errors.program;
      else await draw();
    };
    if (outside(name)) part.append(make("p", t.outsideText(agents[name].name)));
    part.append(
      make("small", t.installIt),
      command(install, french),
      make("small", t.signIn),
      command(login, french),
      make(
        "div",
        // DocGit never starts it, so it needs no program.
        ...(outside(name) ? [] : [button(t.pick, () => void pick(false))]),
        ...(chosen ? [button(t.usual, () => void pick(true))] : []),
        button(t.check, () => void draw(true)),
      ),
      error,
    );
    return part;
  };
  root.replaceChildren(
    title,
    make("p", native ? t.settingsHint : t.settingsBrowser),
    make("label", use, make("span", t.use)),
    ...(native
      ? [
          choice(
            t.defaultAgent,
            "agentUsual",
            [
              ...(chosenAgent() ? [] : [["", t.noDefault] as [string, string]]),
              ...offered.map((name): [string, string] => [
                name,
                agents[name].name,
              ]),
            ],
            chosenAgent() ?? "",
            "usual",
          ),
        ]
      : []),
    choice(
      t.defaultAccess,
      "agentAccess",
      accesses.map((access) => [access, t.accesses[access]]),
      usualAccess(),
      "access",
    ),
    make("h3", t.installed),
    list,
    make("p", t.experimental),
  );
  void draw();
}
