import init from "./sqlite/index.mjs";

async function run({ directory, create, last, head }) {
  const sqlite = await init();
  if (sqlite.capi.sqlite3_libversion_number() < 3054000)
    throw Error("SQLite 3.54 or later required");
  const pool = await sqlite.installOpfsSAHPoolVfs({
    directory,
    preserveOnInitFailure: true,
  });
  const db = new pool.OpfsSAHPoolDb("/fixture.db", create ? "c" : "r");
  let insert, lookup;
  const bytes = (ptr, len) => new Uint8Array(core.memory.buffer, ptr, len);
  const {
    instance: { exports: core },
  } = await WebAssembly.instantiateStreaming(fetch("./storage.wasm"), {
    store: {
      insert(id, ptr, len) {
        insert.bind([bytes(id, 32), bytes(ptr, len)]).stepReset();
      },
      lookup(id, ptr, capacity) {
        lookup.bind(bytes(id, 32));
        if (!lookup.step()) throw Error("Missing Git object");
        const data = lookup.get(0);
        if (data.length > capacity) throw Error("Oversized object");
        bytes(ptr, data.length).set(data);
        lookup.reset();
        return data.length;
      },
    },
  });
  const result = { sqlite: sqlite.version.libVersion };
  try {
    if (create) {
      db.exec(`PRAGMA synchronous=FULL;
        CREATE TABLE object(id BLOB PRIMARY KEY, data BLOB NOT NULL);
        CREATE TABLE log(revision INTEGER PRIMARY KEY, head BLOB NOT NULL);
        CREATE TABLE ref(name TEXT PRIMARY KEY, head BLOB NOT NULL);`);
      insert = db.prepare("INSERT INTO object VALUES(?,?)");
      result.commits = [];
      for (let n = 0; n <= 500; n++) {
        const start = performance.now();
        db.transaction(() => {
          const hash = bytes(core.advance(), 32);
          db.exec({ sql: "INSERT INTO log VALUES(?,?)", bind: [n, hash] });
          db.exec({
            sql: "INSERT OR REPLACE INTO ref VALUES('main',?)",
            bind: [hash],
          });
        });
        if (n) result.commits.push(performance.now() - start);
      }
      // A failed operation must leave both the log and reference intact.
      const interrupt = Error("rollback probe");
      try {
        db.transaction(() => {
          db.exec("DELETE FROM log; DELETE FROM ref");
          throw interrupt;
        });
      } catch (e) {
        if (e !== interrupt) throw e;
      }
      if (db.selectValue("PRAGMA integrity_check") !== "ok")
        throw Error("Integrity check failed");
      result.databaseBytes =
        db.selectValue("PRAGMA page_count") *
        db.selectValue("PRAGMA page_size");
    }
    const hash = db.selectValue("SELECT head FROM ref WHERE name='main'");
    if (
      db.selectValue("SELECT count(*) FROM log") !== 501 ||
      db.selectValue("SELECT lower(hex(head)) FROM log WHERE revision=500") !==
        head ||
      db.selectValue("SELECT lower(hex(head)) FROM ref WHERE name='main'") !==
        head
    )
      throw Error("History differs from the native fixture");
    if (!create) {
      // Allow up to 16 MiB for the scattered reads across the 256 prefix trees.
      db.exec("PRAGMA cache_size=-16384");
      lookup = db.prepare("SELECT data FROM object WHERE id=?");
      bytes(core.head_ptr(), 32).set(hash);
      // Keep a single consistent read snapshot for the entire tree walk.
      db.transaction(() => {
        if (core.reopen() !== 150000) throw Error("Incomplete document");
      });
    }
  } finally {
    insert?.finalize();
    lookup?.finalize();
    db.close();
    if (last) await pool.removeVfs();
    else pool.pauseVfs();
  }
  return result;
}

self.onmessage = ({ data }) =>
  run(data)
    .then((result) => postMessage(result))
    .catch((error) => postMessage({ error: String(error) }));
