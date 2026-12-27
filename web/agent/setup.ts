// Where the person says which service answers, and with which key. The pane and the settings share it.
import { native } from "../native.js";
import { agents } from "./chat.js";
import {
  address,
  ALBERT,
  forgetService,
  type Model,
  models,
  service,
  setService,
  Trouble,
} from "./service.js";
import { words } from "./words.js";

let count = 0;
/** `done` runs when the service has answered and a model is chosen. */
export function setUpService(
  french: boolean,
  done: () => void,
  /** Go back without a change. Nothing where there is no way back. */
  cancel?: () => void,
) {
  const t = words(french);
  const id = "service" + ++count;
  const make = <K extends keyof HTMLElementTagNameMap>(
    tag: K,
    className = "",
    ...inside: (string | Node)[]
  ) => {
    const element = document.createElement(tag);
    if (className) element.className = className;
    element.append(...inside);
    return element;
  };
  const form = make("form", "serviceForm");
  form.noValidate = true;
  const which = make("div", "serviceKinds");
  which.setAttribute("role", "radiogroup");
  which.setAttribute("aria-label", t.service);
  const kind = (name: string, about: string, value: string) => {
    const input = make("input");
    Object.assign(input, { type: "radio", name: id, value });
    input.onchange = show;
    const label = make(
      "label",
      "",
      input,
      make("span", "", make("strong", "", name), make("small", "", about)),
    );
    which.append(label);
    return input;
  };
  const field = (label: string, type: string) => {
    const input = make("input");
    input.type = type;
    input.autocomplete = "off";
    input.spellcheck = false;
    const line = make("label", "line", make("span", "", label), input);
    return { input, line };
  };
  const albert = kind("Albert API", t.albertAbout, "albert");
  const other = kind(t.otherService, t.otherAbout, "other");
  const url = field(t.address, "text");
  url.input.inputMode = "url";
  url.input.placeholder = "https://api.example.com/v1";
  const key = field(t.key, "password");
  const stay = make("input");
  stay.type = "checkbox";
  const staying = make("label", "tick", stay, make("span", "", t.keyStays));
  const place = make("small", "", native ? t.keyPlace() : t.keyBrowser);
  const guide = make("a", "", t.albertGuide);
  guide.href = agents.api.page;
  guide.target = "_blank";
  guide.rel = "noreferrer";
  const about = make("small", "", t.albertWho + " ", guide);
  const web = make("p", "why", t.errors.albertWeb);
  const why = make("p", "why");
  why.setAttribute("role", "alert");
  const model = make("select");
  const chosen = make("label", "line", make("span", "", t.options), model);
  const go = make("button", "prime");
  const bar = make("div", "pointTools", go);
  const button = (label: string, run: () => void) => {
    const b = make("button", "plain", label);
    b.type = "button";
    b.onclick = run;
    return b;
  };
  if (cancel) bar.append(button(t.cancel, cancel));
  const forget = button(t.forgetKey, async () => {
    try {
      await forgetService();
      fill();
    } catch (error) {
      fail(error);
    }
  });
  bar.append(forget);
  form.append(which, about, web, url.line, key.line, staying, place);
  form.append(chosen, why, bar);

  let found: Model[] | undefined;
  let busy = false;
  const wanted = () => (albert.checked ? ALBERT : address(url.input.value));
  const same = () => wanted() === service.url && !key.input.value;
  function show() {
    const blocked = albert.checked && !native;
    url.line.hidden = albert.checked;
    about.hidden = !albert.checked;
    web.hidden = !blocked;
    for (const part of [key.line, place, go]) part.hidden = blocked;
    staying.hidden = blocked || native;
    const kept = service.hasKey && wanted() === service.url;
    key.input.placeholder = kept
      ? t.keyKept
      : albert.checked
        ? ""
        : t.keyOptional;
    if (!same()) found = undefined;
    chosen.hidden = !found;
    forget.hidden = !service.url || blocked;
    go.disabled = busy;
    form.setAttribute("aria-busy", String(busy));
    go.textContent = busy ? t.connecting : found ? t.useModel : t.connect;
  }
  function fail(error: unknown) {
    const name = error instanceof Trouble ? error.message : "closed";
    why.textContent = t.errors[name] ?? t.errors.refused;
    const at =
      name === "address" && !url.line.hidden
        ? url.input
        : name === "key"
          ? key.input
          : undefined;
    at?.setAttribute("aria-invalid", "true");
    at?.focus();
  }
  function fill() {
    found = undefined;
    const own = service.url && service.url !== ALBERT;
    // The web page cannot use Albert, so it does not begin there.
    (own || (!native && !service.url) ? other : albert).checked = true;
    url.input.value = own ? service.url! : "";
    key.input.value = "";
    stay.checked = service.stays;
    why.textContent = "";
    show();
  }
  url.input.oninput = key.input.oninput = () => {
    why.textContent = "";
    for (const { input } of [url, key]) input.removeAttribute("aria-invalid");
    show();
  };
  stay.onchange = () => {
    // Where it is kept can change without a new key.
    if (service.url && same())
      void setService(service.url, undefined, stay.checked).catch(fail);
  };
  model.onchange = () => (service.model = model.value);
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (busy) return;
    why.textContent = "";
    if (found && same()) return done();
    const to = wanted();
    if (!to) return fail(new Trouble("address"));
    const typed = key.input.value.trim();
    const kept = service.hasKey && to === service.url;
    if (albert.checked && !typed && !kept) return fail(new Trouble("keyless"));
    busy = true;
    show();
    try {
      if (!same()) await setService(to, typed || undefined, stay.checked);
      // It is kept from here on, so it does not have to stay in the page.
      key.input.value = "";
      const all = await models();
      if (!all.length) throw new Trouble("model");
      found = all;
      if (!all.some(({ id }) => id === service.model))
        service.model = all[0].id;
      model.replaceChildren(
        ...all.map(({ id }) => new Option(id, id, false, id === service.model)),
      );
    } catch (error) {
      fail(error);
    }
    busy = false;
    show();
    if (found && form.isConnected) model.focus();
  };
  fill();
  return form;
}
