// The message that is proposed for a commit. No browser and no model takes part.
import { test, expect } from "@playwright/test";
import { inFrench, propose } from "../web/message.ts";

const heading = { kind: "heading", level: 2 };
const same = (id, more = {}) => ({ id, runs: [["same", "Words"]], ...more });
const edit = (id, more) => ({ id, runs: [["ins", "new"]], ...more });
const gone = (id, text, more) => ({ id, runs: [["del", text]], ...more });
const places = {
  h1: { article: "Article 1", heading: true },
  a: { article: "Article 1" },
  b: { article: "Article 1" },
  h2: { article: "Article 2", heading: true },
  c: { article: "Article 2" },
  d: {},
};
const common = new Set(["h1", "a", "b", "h2", "c", "d", "x", "y", "z"]);
const both = (changes, kept = common) =>
  [false, true].map((french) =>
    propose(changes, (id) => places[id], kept, french),
  );

test("a message is composed from the changes, in English and in French", () => {
  const moved = same("h2", { moved: true, count: 2, style: heading });
  expect(both([moved, same("c", { inside: true }), edit("a")])).toEqual([
    "Moved Article 2, edited 1 passage in Article 1",
    "Article 2 déplacé, 1 passage modifié dans l’Article 1",
  ]);
  expect(both([edit("a"), edit("c")])).toEqual([
    "Edited 2 passages",
    "2 passages modifiés",
  ]);
  const page = { was: {}, now: {} };
  expect(
    both([
      same("a", { marks: [["add", "strong", "Words"]] }),
      { id: "page", runs: [], page },
    ]),
  ).toEqual([
    "Formatted 1 passage in Article 1, page setup",
    "1 passage mis en forme dans l’Article 1, mise en page",
  ]);
  expect(both([])).toEqual(["", ""]);
});

test("what is new and what is gone is named once, with all its text", () => {
  const before = new Set(["h1", "a", "b", "d"]);
  expect(both([edit("h2", { style: heading }), edit("c")], before)).toEqual([
    "Added Article 2",
    "Article 2 ajouté",
  ]);
  expect(
    both([
      gone("p", "A line", { after: "a" }),
      gone("q", "Harbour fees", { after: "b", style: heading }),
      gone("r", "Paid monthly.", { after: "b" }),
    ]),
  ).toEqual([
    "Deleted “Harbour fees” and 1 passage",
    "«\u00a0Harbour fees\u00a0» et 1 passage supprimés",
  ]);
  // A passage that lost all its words is still there.
  expect(both([gone("a", "Words")])[0]).toBe("Edited 1 passage in Article 1");
  const table = { style: { kind: "table" } };
  const cell = { style: { kind: "cell" } };
  const size = [
    [0, 0],
    [1, 2],
  ];
  expect(
    both([edit("d", { ...table, size }), edit("b", cell)], new Set()),
  ).toEqual(["Added 1 table", "1 tableau ajouté"]);
  expect(both([same("d", { style: { kind: "image" }, was: {} })])).toEqual([
    "Formatted 1 image",
    "1 image mise en forme",
  ]);
  const many = ["1", "2", "3", "4"].map((n) =>
    gone(n, "Title " + n, { style: heading, after: n }),
  );
  expect(both(many)).toEqual(["Deleted 4 articles", "4 articles supprimés"]);
});

test("the language of the text is found, or left open", () => {
  expect(inFrench("Le bac part à midi et la gare est dans le port.")).toBe(
    true,
  );
  expect(inFrench("The ferry leaves at noon and the port is open.")).toBe(
    false,
  );
  expect(inFrench("Ferry 12")).toBe(undefined);
});
