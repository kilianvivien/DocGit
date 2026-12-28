import { other } from "./files.js";
import { buildSample } from "./samples.js";

// Projects live in the browser's private file storage, one SQLite file each. This worker holds
// the only connection. The core decides what to read and write, and SQLite runs it.
type Core = {
  memory: WebAssembly.Memory;
  project_input(length: number): number;
  project_run(): number;
  project_answer(): number;
};
type Answer = Record<string, unknown> & { error?: string };

const encode = new TextEncoder();
const decode = new TextDecoder("utf-8", { fatal: true });
const library = "./sqlite/index.mjs";
let sqlite: any, pool: any, module: WebAssembly.Module;
let core: Core, db: any, current: string | undefined;
let statements = new Map<string, any>();
let answer = new Uint8Array();

const memory = (at: number, length: number) =>
  new Uint8Array(core.memory.buffer, at, length);

function execute(sql: string, values: unknown[]) {
  const { capi } = sqlite;
  const keep = /^(SELECT|INSERT|UPDATE|DELETE)/.test(sql);
  const statement = statements.get(sql) ?? db.prepare(sql);
  if (keep) statements.set(sql, statement);
  const parts: Uint8Array[] = [];
  const number = (n: number) =>
    parts.push(new Uint8Array(new Uint32Array([n]).buffer));
  const add = (tag: number, bytes: Uint8Array) => {
    parts.push(new Uint8Array([tag]));
    number(bytes.length);
    parts.push(bytes);
  };
  let rows = 0;
  const columns = statement.columnCount;
  try {
    values.forEach((value, i) => statement.bind(i + 1, value));
    while (statement.step()) {
      rows++;
      for (let i = 0; i < columns; i++) {
        const type = capi.sqlite3_column_type(statement.pointer, i);
        const value = statement.get(i);
        if (type === capi.SQLITE_NULL) add(0, new Uint8Array());
        else if (type === capi.SQLITE_INTEGER)
          add(1, new Uint8Array(new BigInt64Array([BigInt(value)]).buffer));
        else if (type === capi.SQLITE_TEXT) add(2, encode.encode(value));
        else if (type === capi.SQLITE_BLOB) add(3, value);
        else throw new Error("unexpected type");
      }
    }
  } finally {
    if (keep) statement.reset(true);
    else statement.finalize();
  }
  const all = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 8));
  new DataView(all.buffer).setUint32(0, rows, true);
  new DataView(all.buffer).setUint32(4, columns, true);
  let at = 8;
  for (const part of parts) {
    all.set(part, at);
    at += part.length;
  }
  return all;
}

function parse(bytes: Uint8Array) {
  const view = new DataView(bytes.buffer);
  const values: unknown[] = [];
  for (let at = 0; at < bytes.length; ) {
    const tag = bytes[at];
    const length = view.getUint32(at + 1, true);
    at += 5;
    const data = bytes.slice(at, at + length);
    if (tag === 0) values.push(null);
    else if (tag === 1) values.push(view.getBigInt64(at, true));
    else values.push(tag === 2 ? decode.decode(data) : data);
    at += length;
  }
  return values;
}

const imports = {
  sqlite: {
    run(sql: number, length: number, values: number, size: number) {
      try {
        const text = decode.decode(memory(sql, length).slice());
        answer = execute(text, parse(memory(values, size).slice()));
        return answer.length;
      } catch {
        return -1;
      }
    },
    take(into: number) {
      memory(into, answer.length).set(answer);
      answer = new Uint8Array();
    },
  },
};

function close() {
  for (const statement of statements.values()) statement.finalize();
  statements = new Map();
  // An unfinished transaction is rolled back here.
  db?.close();
  db = current = undefined;
  // A new instance forgets the previous project.
  core = new WebAssembly.Instance(module, imports).exports as Core;
}

type Reader = {
  memory: WebAssembly.Memory;
  reader_input(length: number): number;
  reader_run(): number;
  reader_answer(): number;
};
let reader: Promise<WebAssembly.Module> | undefined;
/** Other kinds of documents have a reader of their own. It is large, so it waits until a file
 * needs it. The core checks what it found. */
async function converted(request: any, bytes?: ArrayBuffer): Promise<Answer> {
  if (!bytes || !other(request.file ?? "")) return request;
  let compiled;
  try {
    compiled = await (reader ??= WebAssembly.compileStreaming(
      fetch("docgit_reader.wasm"),
    ));
  } catch {
    // Without a connection. The next file tries again.
    reader = undefined;
    return { error: "reader" };
  }
  // It has functions for random numbers and for the page that reading a file never calls.
  const none: WebAssembly.Imports = {};
  for (const { module, name } of WebAssembly.Module.imports(compiled))
    ((none[module] ??= {}) as Record<string, unknown>)[name] = () => {
      throw new Error("unexpected call");
    };
  try {
    // A new one for each file, so that nothing of it stays in memory.
    const run = new WebAssembly.Instance(compiled, none).exports as Reader;
    const name = encode.encode(request.file);
    const length = name.length + 1 + bytes.byteLength;
    const into = run.reader_input(length);
    const input = new Uint8Array(run.memory.buffer, into, length);
    input.set(name);
    input.set(new Uint8Array(bytes), name.length + 1);
    const out = run.reader_run();
    const found = new Uint8Array(run.memory.buffer, out, run.reader_answer());
    const answer = JSON.parse(decode.decode(found));
    return answer.error ? answer : { ...request, ...answer };
  } catch {
    return { error: "broken" };
  }
}

/** A file goes after its request, and comes after its answer, behind a zero byte. */
function call(request: object, file?: ArrayBuffer): Answer {
  const input = encode.encode(JSON.stringify(request));
  const length = input.length + (file ? 1 + file.byteLength : 0);
  // The address must be known before the memory is looked at, because it can grow.
  const into = core.project_input(length);
  memory(into, input.length).set(input);
  if (file)
    memory(into + input.length + 1, file.byteLength).set(new Uint8Array(file));
  const out = core.project_run();
  // Decode in place before the next core call. Only the transferred file needs a copy.
  const answer = memory(out, core.project_answer());
  const end = answer.indexOf(0);
  if (end < 0) return JSON.parse(decode.decode(answer));
  const bytes = answer.slice(end + 1);
  return { ...JSON.parse(decode.decode(answer.subarray(0, end))), bytes };
}

function connect(file: string, mode: "c" | "w") {
  close();
  db = new pool.OpfsSAHPoolDb(file, mode);
  // This is the only connection. Without this, every read locks and checks the file again.
  db.exec("PRAGMA locking_mode=EXCLUSIVE; PRAGMA cache_size=-32000");
  current = file;
}

function use(file: string): Answer {
  if (current === file) return {};
  if (!pool.getFileNames().includes(file)) return { error: "unknown" };
  connect(file, "w");
  const found = call({ do: "open" });
  if (found.error) close();
  return found;
}

const names = (): string[] =>
  pool
    .getFileNames()
    .filter((name: string) => name.endsWith(".docgit"))
    .sort();

/** Where another copy of a project is read. The name keeps it out of the list of projects. */
const visitor = "/visitor";

function discard(file: string) {
  close();
  pool.unlink(file);
  pool.unlink(file + "-journal");
}

async function newFile() {
  // Each project needs a file, and the open one needs another for its journal.
  await pool.reserveMinimumCapacity(pool.getFileCount() + 3);
  return "/" + crypto.randomUUID() + ".docgit";
}

const actions: Record<string, (message: any) => Answer | Promise<Answer>> = {
  storage() {
    // Read the logical database size without copying the file or replacing the current connection.
    const sizes = names().map((file) => {
      let other;
      try {
        const handle =
          current === file ? db : (other = new pool.OpfsSAHPoolDb(file, "r"));
        const size =
          handle.selectValue("PRAGMA page_size") *
          handle.selectValue("PRAGMA page_count");
        return { file, size };
      } catch {
        return { file };
      } finally {
        other?.close();
      }
    });
    return { sizes };
  },
  list() {
    const projects = [];
    for (const file of names()) {
      let found: Answer;
      try {
        found = current === file ? call({ do: "state" }) : use(file);
      } catch {
        found = { error: "storage" };
        close();
      }
      if (found.error) {
        close();
        // The first commit never finished, so there was never a project here.
        if (!pool.exportFile(file).length) {
          discard(file);
          continue;
        }
      }
      projects.push({ file, title: found.title, error: found.error });
    }
    return { projects };
  },
  async inspect({ request, bytes }) {
    request = await converted(request, bytes);
    if (request.error) return request;
    return call({ ...request, do: "inspect" }, bytes);
  },
  async sample({ kind, fr, titles }) {
    if (kind !== "river" && kind !== "plan") return { error: "unknown" };
    const file =
      "/sample-" +
      kind +
      "-" +
      (fr ? "fr" : "en") +
      "-" +
      (await newFile()).slice(1);
    try {
      connect(file, "c");
      return { ...(await buildSample(kind, fr, titles, call)), file };
    } catch (error) {
      discard(file);
      return { error: error instanceof Error ? error.message : "storage" };
    }
  },
  async create({ request, bytes }) {
    request = await converted(request, bytes);
    if (request.error) return request;
    const file = await newFile();
    try {
      connect(file, "c");
      const state = call({ ...request, do: "create" }, bytes);
      if (state.error) discard(file);
      return { ...state, file };
    } catch (error) {
      discard(file);
      throw error;
    }
  },
  async import({ bytes }) {
    const start = String.fromCharCode(...new Uint8Array(bytes.slice(0, 15)));
    if (start !== "SQLite format 3") return { error: "project" };
    const file = await newFile();
    try {
      pool.importDb(file, bytes);
    } catch (error) {
      discard(file);
      throw error;
    }
    let state: Answer;
    try {
      state = use(file);
      if (!state.error && db.selectValue("PRAGMA quick_check") !== "ok")
        state = { error: "damaged" };
      if (!state.error) state.damaged = call({ do: "verify" }).damaged;
    } catch {
      state = { error: "storage" };
    }
    // It was stored but cannot be read, for example because the file was cut short.
    if (state.error === "storage") state.error = "damaged";
    if (state.error) discard(file);
    return { ...state, file };
  },
  // Another copy of the open project. It is read from a place of its own, and never listed.
  async join({ file, bytes, request }) {
    const start = String.fromCharCode(...new Uint8Array(bytes.slice(0, 15)));
    if (start !== "SQLite format 3") return { error: "project" };
    await newFile();
    let other: Answer;
    try {
      pool.importDb(visitor, bytes);
      connect(visitor, "w");
      other = call({ do: "open" });
      if (!other.error && db.selectValue("PRAGMA quick_check") !== "ok")
        other = { error: "damaged" };
      if (!other.error) other = call({ do: "bundle" });
    } catch {
      other = { error: "damaged" };
    } finally {
      discard(visitor);
    }
    if (other.error === "storage") other.error = "damaged";
    if (other.error) return { error: other.error };
    const found = use(file);
    if (found.error) return found;
    const copy = (other.bytes as Uint8Array).buffer as ArrayBuffer;
    return call({ ...request, do: "join" }, copy);
  },
  delete({ file }) {
    if (!names().includes(file)) return { error: "unknown" };
    discard(file);
    return {};
  },
  export({ file }) {
    // Between two requests no transaction is open, so the file is complete.
    return { bytes: pool.exportFile(file) };
  },
  async run({ file, request, bytes }) {
    if (["receive", "add", "attach"].includes(request.do))
      request = await converted(request, bytes);
    if (request.error) return request;
    const found = use(file);
    return found.error ? found : call(request, bytes);
  },
};

// One request at a time, in the order they came.
let queue: Promise<void> = Promise.resolve();
self.onmessage = ({ data }) => {
  queue = queue.then(async () => {
    let reply: Answer;
    try {
      reply = await actions[data.action](data);
    } catch {
      // The core or SQLite stopped halfway. Start again from what is on disk.
      try {
        close();
      } catch {}
      reply = { error: "storage" };
    }
    const bytes = reply.bytes as Uint8Array | undefined;
    self.postMessage(
      { id: data.id, reply },
      { transfer: bytes ? [bytes.buffer as ArrayBuffer] : [] },
    );
  });
};

let startup = "Web Locks";
async function start() {
  startup = "WebAssembly and SQLite modules";
  // The other storage kinds need server headers or extra files.
  (globalThis as any).sqlite3ApiConfig = {
    disable: { vfs: { opfs: true, "opfs-wl": true, kvvfs: true } },
  };
  const [{ default: init }, compiled] = await Promise.all([
    import(library),
    WebAssembly.compileStreaming(fetch("docgit_core.wasm")),
  ]);
  module = compiled;
  startup = "SQLite initialization";
  sqlite = await init();
  startup = "OPFS file pool";
  for (let attempt = 0; ; attempt++) {
    try {
      pool = await sqlite.installOpfsSAHPoolVfs({
        name: "docgit",
        directory: "/docgit",
        initialCapacity: 4,
        forceReinitIfPreviouslyFailed: true,
      });
      break;
    } catch (error) {
      // A tab that has just closed can hold its files a little longer than its lock.
      if (attempt === 9) throw error;
      await new Promise((done) => setTimeout(done, 200));
    }
  }
  startup = "core instance";
  close();
  // The tab closed while it was reading a copy.
  if (pool.getFileNames().includes(visitor)) discard(visitor);
  self.postMessage({ status: "ready" });
}

// Two tabs must never write at once. The lock goes to the next tab when this one closes.
const hold = async () => {
  await start();
  await new Promise(() => {});
};
const failed = () => {
  // Report only a fixed startup stage, never file paths or document contents.
  console.error("DocGit startup failed at " + startup);
  self.postMessage({ status: "failed" });
};
try {
  navigator.locks
    .request("docgit-projects", { ifAvailable: true }, (lock) => {
      if (lock) return hold();
      self.postMessage({ status: "busy" });
      navigator.locks.request("docgit-projects", hold).catch(failed);
    })
    .catch(failed);
} catch {
  failed();
}
