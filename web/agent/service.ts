// A service with the API of OpenAI, such as Albert API, for which the person has a key. The desktop
// host keeps the key and sends the requests. In a browser the page does both, as far as the service
// allows calls from a web page.
import { call as host, native } from "../native.js";

export const ALBERT = "https://albert.api.etalab.gouv.fr/v1";
export type Model = { id: string; context?: number };
type Now = { url: string | null; key: boolean };
/** The short name of what went wrong. Each has a sentence in words.ts. */
export class Trouble extends Error {}

const PLACE = "docgit-agent-service";
const stores = () => [sessionStorage, localStorage];
function own(): { url: string; key: string } | undefined {
  for (const store of stores())
    try {
      const { url, key } = JSON.parse(store.getItem(PLACE) ?? "null") ?? {};
      if (address(url) === url) return { url, key: String(key ?? "") };
    } catch {}
}
const setting = (key: string, value?: string) => {
  try {
    if (value !== undefined) localStorage.setItem("docgit-agent-" + key, value);
    return localStorage.getItem("docgit-agent-" + key);
  } catch {
    return null;
  }
};

/** The address without what does not belong to it. Only this computer is reached without encryption. */
export function address(text: unknown): string | undefined {
  try {
    let typed = String(text ?? "").trim();
    if (!typed) return;
    if (!/^[a-z]+:\/\//i.test(typed)) typed = "https://" + typed;
    const url = new URL(typed);
    const here = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
    if (url.protocol !== "https:" && !(url.protocol === "http:" && here))
      return;
    if (url.username || url.password || url.search || url.hash) return;
    const path = url.pathname
      .replace(/\/+$/, "")
      .replace(/\/(chat\/completions|models)$/, "");
    // Every service of this kind that is known has its API below a version.
    const all = url.origin + (path || "/v1");
    // The desktop host accepts only these.
    return /^[\w\-.~:/[\]%]{1,500}$/.test(all) ? all : undefined;
  } catch {}
}

let now: Now = { url: null, key: false };
export const service = {
  get url() {
    return now.url;
  },
  get hasKey() {
    return now.key;
  },
  get albert() {
    return !now.url || now.url === ALBERT;
  },
  get name() {
    return this.albert ? "Albert API" : new URL(now.url!).host;
  },
  /** The model that the person chose for this address. */
  get model() {
    return setting("model " + now.url) ?? "";
  },
  set model(id: string) {
    setting("model " + now.url, id);
  },
  /** In a browser: whether the key stays after the tab is closed. */
  get stays() {
    try {
      return !native && !!localStorage.getItem(PLACE);
    } catch {
      return false;
    }
  },
};
/** The consent is for one address. */
export const consent = () => "api " + now.url;
/** The settings can turn the agent off. */
export const turnedOn = () => setting("use") !== "off";
/** Whether it can also help from the right-click menu. */
export const atHand = () =>
  !!now.url &&
  !!service.model &&
  turnedOn() &&
  (setting("agreed") ?? "").split(",").includes(consent());

const listeners = new Set<() => void>();
export const watchService = (run: () => void) => void listeners.add(run);
function became(next: Now) {
  const same = next.url === now.url && next.key === now.key;
  now = { url: next.url ?? null, key: !!next.key };
  if (!same) for (const run of listeners) run();
}
export async function lookForService() {
  if (native) {
    const reply = await host("serviceState");
    if (!reply.error) became(reply);
    return;
  }
  const kept = own();
  became({ url: kept?.url ?? null, key: !!kept?.key });
}
/** Without `key` the one that is there stays, if the address is the same. */
export async function setService(url: string, key?: string, stay = false) {
  if (native) {
    const reply = await host("serviceSet", { url, key });
    if (reply.error) throw new Trouble(reply.error);
    return became(reply);
  }
  const old = own();
  key ??= old?.url === url ? old.key : "";
  await forgetService();
  try {
    const store = stay ? localStorage : sessionStorage;
    store.setItem(PLACE, JSON.stringify({ url, key }));
  } catch {
    throw new Trouble("storage");
  }
  became({ url, key: !!key });
}
export async function forgetService() {
  if (native) {
    const reply = await host("serviceForget");
    if (reply.error) throw new Trouble(reply.error);
  } else for (const store of stores()) store.removeItem(PLACE);
  became({ url: null, key: false });
}

type Answer = { status: number; wait: number };
/** One request. The lines of the answer come one by one. */
async function request(
  path: "models" | "chat/completions",
  body: string | undefined,
  line: (text: string) => void,
  signal?: AbortSignal,
): Promise<Answer> {
  if (native) return throughHost(path, body, line, signal);
  const kept = own();
  if (!kept) throw new Trouble("missing");
  let reply: Response;
  try {
    reply = await fetch(`${kept.url}/${path}`, {
      method: body === undefined ? "GET" : "POST",
      headers: {
        ...(kept.key && { Authorization: "Bearer " + kept.key }),
        ...(body !== undefined && { "Content-Type": "application/json" }),
      },
      ...{ body, signal, credentials: "omit", redirect: "error" },
      ...{ referrerPolicy: "no-referrer", cache: "no-store" },
    });
  } catch {
    // The browser does not tell a page whether the service is away or refuses web pages.
    throw new Trouble(signal?.aborted ? "stopped" : "browser");
  }
  try {
    let rest = "";
    const from = reply.body!.pipeThrough(new TextDecoderStream()).getReader();
    for (;;) {
      const { done, value } = await from.read();
      const lines = (rest + (value ?? "")).split("\n");
      rest = done ? "" : lines.pop()!;
      for (const text of lines) line(text.replace(/\r$/, ""));
      if (done) break;
    }
  } catch {
    throw new Trouble(signal?.aborted ? "stopped" : "broken");
  }
  const heads = Object.fromEntries(reply.headers);
  return { status: reply.status, wait: waiting(heads) };
}
async function throughHost(
  path: string,
  body: string | undefined,
  line: (text: string) => void,
  signal?: AbortSignal,
): Promise<Answer> {
  const reply = await host("serviceAsk", { path, body });
  if (reply.error) throw new Trouble(reply.error);
  let answer: Answer | undefined;
  for (;;) {
    if (signal?.aborted) {
      void host("serviceStop", { request: reply.request });
      throw new Trouble("stopped");
    }
    const next = await host("serviceNext", { request: reply.request });
    if (next.error) throw new Trouble(signal?.aborted ? "stopped" : next.error);
    for (const event of next.events) {
      if (event.done) {
        if (!answer) throw new Trouble("offline");
        return answer;
      }
      if (event.status)
        answer = { status: event.status, wait: waiting(event.wait) };
      else line(event.line);
    }
    await new Promise((go) => setTimeout(go, 60));
  }
}
/** How many seconds the service asks to wait: "7", "1.5s" or "6m0s". */
export function waiting(heads: Record<string, string> = {}) {
  const all = Object.entries(heads);
  const named = (start: string) =>
    all.filter(([name]) => name.startsWith(start));
  // Requests and tokens have limits of their own. Only the one that is used up counts. When both
  // have something left, the question was larger than the tokens that remain.
  const resets = named("x-ratelimit-reset");
  const spent = resets.filter(([name]) =>
    /^0+$/.test(heads[name.replace("reset", "remaining")] ?? ""),
  );
  const tokens = resets.filter(([name]) => name.includes("token"));
  const counted = [named("retry-after"), spent, tokens, resets].find(
    (some) => some.length,
  );
  const seconds = (counted ?? [])
    .map(([, text]) => {
      if (/^[\d.]+$/.test(text)) return Number(text);
      let sum = 0;
      for (const [, n, unit] of text.matchAll(/([\d.]+)(ms|h|m|s)/g))
        sum += Number(n) * { ms: 0.001, s: 1, m: 60, h: 3600 }[unit]!;
      return sum;
    })
    // Some give the time of day instead.
    .filter((n) => n > 0 && n < 86_400);
  return seconds.length ? Math.max(...seconds) : 0;
}

/** What an answer that is no success means. What the service wrote is only looked at here. */
function refusal(status: number, text: string) {
  if (status === 401 || status === 403) return "key";
  if (status === 429) return "rate";
  if (status === 402) return "credit";
  if (
    status === 413 ||
    /context.{0,20}(length|window|size)|maximum context|too (long|many tokens)/i.test(
      text,
    )
  )
    return "long";
  if ([400, 404, 422, 501].includes(status) && /tool|function/i.test(text))
    return "toolless";
  if (status === 404) return "model";
  if (status >= 500) return "down";
  return "refused";
}

/** The models that can hold a conversation. */
export async function models(signal?: AbortSignal): Promise<Model[]> {
  const lines: string[] = [];
  const { status } = await request(
    "models",
    undefined,
    (l) => lines.push(l),
    signal,
  );
  const text = lines.join("\n");
  if (status !== 200) throw new Trouble(refusal(status, ""));
  let all: any[];
  try {
    const answer = JSON.parse(text);
    all = Array.isArray(answer) ? answer : answer.data;
    if (!Array.isArray(all)) throw 0;
  } catch {
    throw new Trouble("address");
  }
  return all
    .filter((m) => typeof m?.id === "string" && m.id)
    .filter((m) =>
      // Albert says what each is for. Of others the name has to tell.
      typeof m.type === "string" && /^[a-z]+(-[a-z]+)+$/.test(m.type)
        ? ["text-generation", "image-text-to-text"].includes(m.type) &&
          !/ocr/i.test(m.id)
        : !/embed|rerank|ocr|whisper|tts|transcri|speech|moderation|dall-e|image|bge-/i.test(
            m.id,
          ),
    )
    .map((m) => {
      const context = Number(
        m.max_context_length ?? m.max_model_len ?? m.context_length,
      );
      return { id: m.id, ...(context > 0 && { context }) };
    });
}

/** What the person chose stays while it is offered. Albert begins with its DeepSeek model, and
 * without it with the one that Albert recommends for writing and tools. */
export function settleModel(all: Model[]) {
  if (all.some(({ id }) => id === service.model)) return;
  const usual =
    service.albert &&
    [/deepseek/i, /openweight-large|gpt-oss/i]
      .map((name) => all.find(({ id }) => name.test(id)))
      .find(Boolean);
  service.model = (usual || all[0]).id;
}

export type Call = { id: string; name: string; arguments: string };
export type Reply = { text: string; calls: Call[]; cut: boolean };
const word = () => {
  // Nine letters and digits: some models of Mistral accept nothing else.
  const all = "abcdefghijklmnopqrstuvwxyz0123456789";
  const any = crypto.getRandomValues(new Uint8Array(9));
  return [...any].map((n) => all[n % all.length]).join("");
};
/** One answer of the model. `heard` gets its parts as they come. */
export async function complete(
  question: { messages: object[]; tools?: object[]; temperature?: number },
  heard: (kind: "text" | "thought", part: string) => void,
  signal?: AbortSignal,
  /** The service asks to wait for some seconds. */
  waits?: (seconds: number) => void,
): Promise<Reply> {
  if (!service.model) throw new Trouble("model");
  const body = JSON.stringify({
    model: service.model,
    ...question,
    stream: true,
  });
  for (let attempt = 0; ; attempt++) {
    const reply: Reply = { text: "", calls: [], cut: false };
    let [ended, streamed] = [false, false];
    let failed: string | undefined;
    const rest: string[] = [];
    const take = (choice: any) => {
      if (!choice) return;
      const part = choice.delta ?? choice.message ?? {};
      const thought = part.reasoning_content ?? part.reasoning;
      if (typeof thought === "string" && thought) heard("thought", thought);
      const text = written(part.content) || written(part.refusal);
      if (text) heard("text", text);
      reply.text += text;
      for (const [i, one] of (part.tool_calls ?? []).entries()) {
        const at = one.index ?? i;
        const call = (reply.calls[at] ??= { id: "", name: "", arguments: "" });
        if (one.id) call.id = one.id;
        if (one.function?.name) call.name = one.function.name;
        const args = one.function?.arguments;
        if (args)
          call.arguments +=
            typeof args === "string" ? args : JSON.stringify(args);
      }
      if (choice.finish_reason) ended = true;
      if (choice.finish_reason === "length") reply.cut = true;
    };
    const { status, wait } = await request(
      "chat/completions",
      body,
      (line) => {
        if (!line.startsWith("data:")) {
          if (!streamed && line && rest.length < 100_000) rest.push(line);
          return;
        }
        streamed = true;
        const text = line.slice(5).trim();
        if (text === "[DONE]") return void (ended = true);
        try {
          const event = JSON.parse(text);
          if (event.error) failed = JSON.stringify(event.error);
          else take(event.choices?.[0]);
        } catch {}
      },
      signal,
    );
    const said = failed ?? rest.join("\n");
    // A full minute is what these limits are counted in. Longer is for the person to decide.
    if (status === 429 && attempt < 3 && wait <= 61) {
      const seconds = Math.ceil(wait || 5 * 2 ** attempt);
      waits?.(seconds);
      await new Promise<void>((go) => {
        const timer = setTimeout(go, seconds * 1000);
        signal?.addEventListener("abort", () => (clearTimeout(timer), go()), {
          once: true,
        });
      });
      if (signal?.aborted) throw new Trouble("stopped");
      continue;
    }
    if (status !== 200) throw new Trouble(refusal(status, said));
    if (failed) throw new Trouble(refusal(400, said));
    if (!streamed)
      // It does not send its answer in parts.
      try {
        take(JSON.parse(said).choices[0]);
        ended = true;
      } catch {
        throw new Trouble("address");
      }
    if (!ended) throw new Trouble("broken");
    reply.calls = reply.calls.filter((call) => call?.name);
    for (const call of reply.calls) call.id ||= word();
    return reply;
  }
}
const written = (content: unknown): string =>
  typeof content === "string"
    ? content
    : Array.isArray(content)
      ? content.map((part) => written(part?.text)).join("")
      : "";
