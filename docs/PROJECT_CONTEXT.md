# Project context

**Status:** built on 28 December 2026. It is part of 0.2.0, published for the Mac and Linux on the same day.

## In short

- A project can hold **documents to consult beside the text**: rules, reports, earlier contracts, notes. Right-click a project, or open its menu ⋯, and choose **Project context…**.
- DocGit converts each one to **Markdown** and says what the conversion left out. The original file is not kept.
- They are **never part of the text**, of its versions, or of a Word, PDF, HTML or Git export. They travel in the project file, so everyone who gets the project gets them.
- A search finds words. An **index** adds a summary and keywords for each document, written by an agent or by Apple’s model on a Mac.
- There are **no embeddings**. [Below](#embeddings) is why, and when they would be worth it.

## Limits

| What                 | Limit                                          |
| -------------------- | ---------------------------------------------- |
| Documents            | 200                                            |
| Text in all          | 16 MiB of Markdown                             |
| One document         | A file of 20 MiB, a text of 2 MiB              |
| Summary and keywords | 2,000 characters, 24 keywords of 80 characters |

The formats are [those of the import](WEB_PROTOTYPE.md#supported-files-and-limits). A scanned PDF has no text and is refused. Markdown and text files are kept as they are.

## How it is stored

The side reference `refs/docgit/context` points to one commit without parents. Its tree has `documents/<id>.json`, with the Markdown and what the conversion lost, and `index/<id>.json`, with the summary. The code is in [`src/context.rs`](../src/context.rs), the window in [`web/sources.ts`](../web/sources.ts).

- **Older projects** open as before and have no context. **Older versions of DocGit** open a project that has one. They do not show it, and keep it.
- **Each change can be undone** with the arrows beside DocGit. Ctrl or ⌘ + Z does not reach these changes, so that a key pressed in the text never removes a document.
- **A removed document stays in the file** until the undo log lets go of it and **Clean up unused objects** runs, after 90 days at least. To take words out for good, use the permanent masking. It covers the context too. **It looks for the exact words**: Markdown signs inside them, as in `30 **days**`, can hide them. Search the context afterwards.
- **Joining another copy** adds its documents. The preview lists them.

## The index

An entry holds the fingerprint of the text that it describes. When the document is replaced, its summary is marked as out of date, for the person and for the agent.

| Who writes it                                                | Where the text goes                                                                                            |
| ------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------- |
| An agent                                                     | To its maker or service, as with everything it reads. Each entry asks first, unless the agent may make changes |
| Apple’s model, on a Mac with Apple Intelligence and macOS 26 | Nowhere. It reads at most ten parts of a long document, spread over its length                                 |

A service with an API key is never used in the background for this. Summaries can be wrong, and the window says who wrote each one.

On 28 December 2026, on one Mac, Apple’s model described the English EUPL 1.2 in 9 seconds and the French CeCILL 2.0 in 16. Both summaries were sensible and in the right language, with some vague words.

## Tools of the agent

`docgit_context` lists, `docgit_context_find` searches, `docgit_context_read` reads from a line, and `docgit_context_index` writes the index. No tool adds, replaces or removes a document. See [agent mode](AGENT_MODE.md#tools).

## Embeddings

**Recommendation: do not add them now.** Keep the index and the text search. Look again if people with real projects do not find what they know is there.

**Speed is no reason.** The search ranks passages by their rarest words, without accents, capitals or plurals. In a release build of the core on one Mac it took 16 ms for 1 MB of invented text, 72 ms for 5 MB and 216 ms for 15 MB, close to the limit. The browser was not measured.

**Meaning is the only gain.** Embeddings can find “thirty days to settle an invoice” for “payment deadline”. An agent already does much of this: it reads the summaries and tries other words. The gain grows with documents that nobody has summarised, and for a person who searches alone.

| Size of the context                       | What to use                                            |
| ----------------------------------------- | ------------------------------------------------------ |
| Up to about 100 pages                     | The agent can read most of it. Search is enough        |
| 100 to 1,000 pages                        | Index and search                                       |
| Above, or many documents in two languages | Embeddings may help. Measure with real questions first |

These sizes are a judgement, not a measurement.

**What could make them:**

| Where                     | Candidate                                         | Catch                                                                                                                                                                                                  |
| ------------------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Mac                       | Sentence embeddings of Apple’s Natural Language   | One model for each language, with 512 and 640 numbers, so French and English cannot be compared. In a trial of four sentences each, it put a deadline for appeals first for “délai de paiement”        |
| Mac                       | Contextual embeddings of the same framework       | One model for 20 languages, French and English included, 512 numbers, 256 tokens at a time. The system may have to download it. It gives a vector for each token, and its use for search was not tried |
| Windows, Linux, browser   | A multilingual model inside DocGit, or downloaded | A large file and a new dependency. **To be decided by the owner before anything is downloaded**                                                                                                        |
| A service with an API key | Its embeddings                                    | Every document would go out at once, and not only what an agent opens                                                                                                                                  |

**Cost, for a full context of 16 MB.** With passages of about 1,000 characters there are 16,000 vectors. At 512 numbers each they take 33 MB, or 8 MB at one byte for each number. At the 5 to 6 ms for each passage measured on one Mac, making them takes about a minute and a half.

**If they come,** they are a cache outside the project file, on each device. Vectors of two models cannot be mixed, and a colleague on another system could not use them. The fingerprint that already marks an old summary tells which ones to make again.

## Not checked

- A real agent that builds an index. Only a [stand-in](../tests/agent/vibe-acp) did.
- Very large or unusual files, and drag and drop from the desktop into the apps.
- Windows, Linux, Firefox, WebKit, and a screen reader.
