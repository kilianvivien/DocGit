# Session handover

Read [AGENTS.md](../AGENTS.md) first and sync main. This session started from `a211fa7`. See the [roadmap](IMPLEMENTATION_PLAN.md) and [build instructions](HANDOVER.md#build-and-check).

## Done

- **Claude Code from outside.** It connects to the open project over MCP, from its own window. DocGit never starts it, because its terms do not let another app drive it. See [agent mode](AGENT_MODE.md#claude-code-from-outside).
- **A service with an API key** as an agent, made with Albert API in mind, in the same pane and also on the web. It also corrects, rephrases and defines from the right-click menu where there is no model of Apple. See [agent mode](AGENT_MODE.md#a-service-with-an-api-key).
- **Apple’s model** for the same three actions, on a Mac that has it.
- **A menu in the menu bar of the Mac.**
- **Import of other kinds of files**: PDF, older Word files, slides, sheets and e-books. See [the formats](WEB_PROTOTYPE.md#supported-files-and-limits).
- **Preparation of 0.1.0 for the Mac**: self-signed, not notarized, with updates that wait for the key of the owner.
- **F4 to F7 of the plan**: progress of a review, an agenda, identical positions together, and a room that returns blank after its display was away.
- **Faults repaired.** The welcome page could start its clip behind an open guide. A commit right after typing failed while the Points pane was open, because reading the points discarded the prepared commit. The tool server did not wait for its port to be free, so a quick reconnection could change the address for no reason.

## Decisions for the owner

1. **Albert API on the web.** Albert refuses calls from web pages on purpose, to protect the keys. The web demo would need a relay on its server, and the keys and texts of its users would pass through it. Nothing of the kind was built.
2. **`anydoc`** as the reader of other files. It is young and its version is fixed. With files saved by LibreOffice it keeps deleted words beside inserted ones in tracked `.doc` and `.rtf` files, and joined two rows of a table in a PDF. The import warns of both.

## To do next

1. Follow the [Mac release handover](MAC_RELEASE_HANDOVER.md): build, test, turn on updates and publish 0.1.0.
2. Try a real key with Albert API, and Claude Code with a real account. Both are in its test list.
3. On Windows the key is kept in a file, and a second file exists for the time of a request.

## Test record

On Linux, with the finished code:

- The last full run in Chromium passed 174 of 175 browser tests. The other one expected the old version number. It was corrected and passed with the other update tests.
- The choice of the certificate in `mac/build.sh` was tried with stand-ins for the tools of the Mac. The script itself did not run.
- The whole Rust workspace, Clippy, formatting, the TypeScript check, the script tests, the fixture check and the two document experiments passed.
- The code of the service agent passed the checks of the compiler for macOS and Windows. It was not linked or run there.

Not run: Firefox, WebKit, macOS, Windows, any installed Office application, and any real account or key.
