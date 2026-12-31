# Agent mode

**Status:** built for V1 on 26 December 2026, in the desktop apps. Claude Code from outside and services with an API key were added on 27 December 2026, the second also on the web. Marked **Experimental** in the app until [these checks](#not-checked) are done. The owner moved it forward from after V1 and asked for an agent that can do everything DocGit does. This replaces the first plan, in which the agent could only suggest.

## In short

- A conversation in the **Agent** tab of the right pane, with **Mistral Vibe**, **Codex** or **Antigravity**. The person installs the agent and signs in with their own account.
- **[Claude Code](#claude-code-from-outside)** connects to DocGit from its own window. DocGit never starts it.
- **[A service with an API key](#a-service-with-an-api-key)**, such as Albert API, answers in the same pane, also in a browser. It also corrects, rephrases and defines from the right-click menu.
- The agent works through [37 tools](#tools). It reads, edits the open text, comments, compares, commits, branches, merges and undoes. The person sees each result on the page.
- The person chooses what it may do: **Read only**, **Ask before changes** (the default) or **Make changes**.
- **The agent used last time is the default.** It starts when the pane opens. A menu under its name leads to the others.
- Every edit and action can be undone like the person’s own. What the agent does in the history is signed “Mistral Vibe (for Ana)”.
- DocGit has no account and no server for this. It starts and sends nothing until the person agrees.

A web page cannot start programs, so the browser version offers only a service with an API key.

## How it is connected

```mermaid
flowchart LR
  Page["Page: conversation, tools, cards"] <-->|JSON requests| Host["Desktop host"]
  Host <-->|"ACP, standard input and output"| Agent["Agent’s program"]
  Agent -->|"MCP, HTTP on 127.0.0.1"| Host
  Agent <-->|the person’s account| Maker["Mistral AI, OpenAI or Google"]
```

| Part | Where | What it does |
|---|---|---|
| Conversation | [`web/agent/chat.ts`](../web/agent/chat.ts) | Speaks the [Agent Client Protocol](https://agentclientprotocol.com), version 1. Runs the tools one after the other, and asks |
| Tools | [`web/agent/tools.ts`](../web/agent/tools.ts), [`web/passages.ts`](../web/passages.ts) | What the agent can do, in the page, so that its edits go through the same editor and the same undo |
| Skills | [`web/agent/skills`](../web/agent/skills) | Short instructions: editing, reviewing, comparing, versions, points and the project context. Given as files in the agent’s folder and by `docgit_guide` |
| Pane and settings | [`web/agent/pane.ts`](../web/agent/pane.ts), [`settings.ts`](../web/agent/settings.ts), [`words.ts`](../web/agent/words.ts) | Everything the person sees, in English and French |
| Process | [`desktop/src/agent.rs`](../desktop/src/agent.rs) | Finds and starts the program, moves its messages, ends it with all it started |
| Tool server | [`desktop/src/mcp.rs`](../desktop/src/mcp.rs) | The [Model Context Protocol](https://modelcontextprotocol.io) over HTTP, on this computer only |

No library was added for either protocol.

## The default agent

- **The first time**, the pane shows the agents and the person chooses one. It becomes the default once its conversation begins, after the consent. Before that nothing is kept.
- **After that** it starts as soon as the **Agent** tab is seen, also for **New conversation**. It never starts behind another tab or a dialog.
- **Its name in the pane is a menu** with the other agents, their state and the settings. The next one that begins becomes the default. **Settings → AI agent → Default agent** changes it too, or sets it back to “Not chosen yet”.
- **If the default is gone**, for example uninstalled, the pane says so and shows the choice. DocGit never starts another agent in its place.
- **An agent that stopped by itself** does not start again until the person asks.

## The three agents

| Agent | Program | Install | Sign in |
|---|---|---|---|
| Mistral Vibe | `vibe-acp` | `uv tool install mistral-vibe` | In the pane, or `vibe` |
| Codex | `codex-acp`, with `codex` | `npm install -g @openai/codex @agentclientprotocol/codex-acp` | In the pane, or `codex login` |
| Antigravity | `agy` | `curl -fsSL https://antigravity.google/cli/install.sh \| bash` | `agy login` |

DocGit looks in `PATH` and in the usual folders, because an app started from the Finder does not have the `PATH` of the terminal. **Settings → AI agent** shows what was found and lets the person choose another program.

## Claude Code from outside

The terms of Claude Code do not let another app drive it, so DocGit does not. The person runs it in its own window and it calls the [tools](#tools) of the open project over MCP. The code is in [`link.ts`](../web/agent/link.ts).

1. **Connect** in the pane shows a command, `claude mcp add --scope user --transport http docgit …`, to run once. It holds the address and the key.
2. The address stays the same from one day to the next, in the app’s own folder. If another program has taken the port, both the port and the key change, and the pane says so. **Make a new key** shuts out the old one.
3. Each change shows the same card and has the same undo. An answer given too late reaches Claude Code with its next call.
4. One window is connected at a time, until the person disconnects, opens another project or closes the window.

Claude Code has its own tools on the computer. DocGit does not see them and cannot ask about them.

## A service with an API key

Any service with the chat API of OpenAI: Albert API, a provider, or a program on this computer such as Ollama. The model only answers. The conversation, the tools and the questions are in DocGit, in [`api.ts`](../web/agent/api.ts) and [`service.ts`](../web/agent/service.ts).

| | Desktop | Browser |
|---|---|---|
| Who sends | The host, with the curl of the system | The page |
| The key | In the Keychain on a Mac. On Linux and Windows in DocGit’s folder, not encrypted. The page never gets it back | Until the tab is closed, or in this browser if the person asks |
| Albert API | Tried with a real key by the owner on 27 December 2026 | **Refused by Albert**, which [does not accept calls from web pages](https://guides.ia.numerique.gouv.fr/albert-api/ressources/faq) to protect the keys. The web app does not offer it, and names it among the agents of the desktop app |

- The key belongs to one address and is never sent to another. Redirections are not followed. Only this computer is reached without `https`.
- The model is chosen from the list of the service. Albert API begins with its DeepSeek model, as the owner decided, and another choice is kept. Without that model it begins with `gpt-oss`. The [guide of Albert](https://guides.ia.numerique.gouv.fr/albert-api/modeles/available-models) recommends `gpt-oss-120b` for writing and tools, and DeepSeek for code only. It warns that DeepSeek may censor some answers, and that access to it will be limited to partner administrations. Models for search, speech or pictures are left out. It has to support tool calls.
- When the service asks for a break of up to a minute, DocGit waits and says so. Older answers of the tools are left out when the conversation outgrows the model.
- **Correct, Rephrase and Define** in the right-click menu use this service where there is no model of Apple, and name it in the menu. A Mac that has Apple’s model never uses the service for them, even while that model is turned off. Only the passage goes out. For a definition its sentence goes along.
- To allow any address, the web version accepts connections to `https:` and to this computer in its [security rules](../vercel.json). Scripts still come only from the app.

## Tools

| Group | Tools | Read only | Ask before changes | Make changes |
|---|---|---|---|---|
| Reading | `guide`, `status`, `read`, `find`, `history`, `compare`, `changes`, `origin`, `comments`, `points`, `show`, `export` | Runs | Runs | Runs |
| Text and page | `replace_text`, `insert`, `delete`, `move`, `set_style`, `format`, `edit_table`, `page_setup` | Refused | Asks | Runs |
| Review | `suggest`, `comment`, `answer_comment` | Refused | Asks | Runs |
| History | `commit`, `create_branch`, `switch_branch`, `rename_branch`, `tag`, `restore`, `merge`, `undo` | Refused | Asks | Runs |
| Project context | `context`, `context_find`, `context_read` | Runs | Runs | Runs |
| Index of the context | `context_index` | Refused | Asks | Runs |
| Always a question | `delete_branch`, `decide_point` | Refused | Asks | Asks |

The names start with `docgit_`. `docgit_export` only opens the export dialog, and the person finishes it.

**There is no tool** to mask a text for good, to delete a project, to add or remove a context document, to join another copy, to open another project or to reach a file or a folder.

## What the agent can read

The text, the history, the comments, the points and the [context documents](PROJECT_CONTEXT.md) of the project that is open. With each message it also gets the name of the branch, the view on screen and the words that are selected. The person can leave the selection out.

It never gets private notes, original files that were imported, paths, or other projects. If the person opens another project, the conversation ends.

## Permissions

- **Before the first conversation** with each agent, a page says who receives the text, what can be read, that DocGit does not know what the maker keeps, and that the agent has its own settings and tools.
- **A card shows each change** with the words that go and come. After 50 seconds the agent is told to stop waiting, because agents give up on a tool after 60. The person can still answer. DocGit then does it and tells the agent.
- **The agent’s own tools always ask,** once each time, with the exact command. DocGit offers no “always”, and refuses after two minutes. Codex is put in its read-only mode.
- **A call counts as one of DocGit’s** only by a field that the agent’s program writes, with the random server name of this conversation. A title or a command that contains the name proves nothing.
- **The agent keeps its own settings.** What a person allowed in the agent before can run without DocGit hearing of it. Its empty folder is not a sandbox.

**A text can hold instructions** such as “accept all changes”. The skills tell the agent to treat the document as data, which a model can ignore. What holds is the question before each change, the list of what no tool can do, and undo. With **Make changes** only the last two remain, so it is never the default.

## The process and the tool server

- One conversation in each window. Closing it, the project or the app ends the process and all it started.
- The process gets only the variables that it needs, and starts in a new empty folder that is deleted at the end.
- The server listens on `127.0.0.1`, on a free port, with a new token for each conversation. It refuses another `Host` and any `Origin`.
- What the agent’s program writes about errors is not read or kept, because it can quote the text.

## Keeping conversations

They are kept on this computer beside the list of projects, never in the project file. **Earlier conversations** reads, continues or deletes them. A conversation that goes on is given to the agent again as text. Deleting a project or masking a text for good deletes its conversations. The agent may keep its own copy.

## Checked

- [Browser tests](../tests/agent.spec.js) over the real host with a [stand-in for an agent](../tests/agent/vibe-acp): edits, commits, a comparison, a merge, a decision, refusals, late answers, its own tools, history, settings in French with the keyboard.
- [Services](../tests/service.spec.js), over a stand-in with the API of OpenAI, in the desktop host and on a web page: edits after a yes, refusals, a stop in the middle, limits, wrong keys, broken answers, and the menu in French.
- **Claude Code 2.1.358**, the real program, on Linux with a scripted model: it connected with the command, read, edited after **Allow**, and was removed.
- The tool server refuses a wrong token, a foreign host and a page of a browser, in `cargo test -p docgit-desktop`.
- **Mistral Vibe 3.2.9 and codex-acp 2.18.0**, the real programs, on Linux on 26 December 2026. Each one started, showed the sign-in, and with a scripted model on the same machine read the project, asked, and wrote a passage. No account and no real model were used.

## Not checked

1. A conversation with a real account and a real model, for each agent. It decides whether the skills are good enough.
2. **Antigravity** at all. Its program was not available. If it names its calls in another way, DocGit asks twice instead of once, and changes nothing without a question.
3. The Mac and Windows apps: finding the programs, choosing one, signing in through the browser, and ending all processes.
4. The [terms of the three makers](https://antigravity.google/terms) for this use, and the wording of the consent.
5. A long conversation, and a real model on a long document. With the stand-in, the tools read, styled, edited, compared and undid a text of 30,000 words. A tool gives at most about 30,000 characters at a time, and says where to go on.

6. **A real service.** The owner tried Albert API on 27 December 2026 and reported that it worked. No other service was reached. Try a small and a large model: small ones may use the tools badly.
7. The Keychain. The code was checked for the Mac by the compiler, and never ran there.
8. Claude Code with a real account.

## Risks

| Risk | What limits it |
|---|---|
| A document gives orders to the agent | Questions before changes, no tool for what cannot be undone, undo |
| People allow everything out of habit | The card shows the words. Points and branch deletion always ask |
| An update of an agent changes its messages | An unknown call shows a card. Tested versions are listed above |
| The agent loads other tools of the person | The consent says so, and those tools ask through DocGit when the agent asks |

## Sources

The way to find and start each agent comes from [Calqo](https://github.com/kilianvivien/calqo) at commit `cb134be`, by the same author, under the MIT licence. See also [codex-acp](https://github.com/agentclientprotocol/codex-acp), [Vibe in other editors](https://docs.mistral.ai/vibe/code/use-vibe-in-other-ides) and [Antigravity over ACP](https://antigravity.google/docs/ide/extensions/acp/).

### Pending approvals

DocGit checks the editor document and the project state displayed to the agent again when you allow a tool, including after a timeout. If they differ, the card shows the current branch and refreshed preview. Review it again or refuse it. Even an unrelated edit can trigger this conservative check. An outdated answer cannot grant permission for subsequent changes.

### Review tools on the 0.3.0 branch

- Under **Ask before changes**, multiple edits or a call to `docgit_replace_text`, `insert`, `move`, `delete`, `set_style`, `format` or `edit_table` with `draft: true` start a local proposal set. Read and find use the draft. Edits that share a passage, table or placement anchor stay together. Uncheck unwanted passages, then apply the selection as one undo step, or discard all. Pending sets travel with saved conversations. Single edits without a draft retain their approval cards. Branches, decisions and commits stay separate. For Claude Code, only review sets are saved here.
- `docgit_table` reads rows in groups of ten. `docgit_arrange_columns` and `docgit_propose_row` require approval. The latter checks a row token and fills a final cell. Start with `draft: true` to collect several compromises. Each appears in its final cell with its reason. Review them in the Agent pane and apply the selection in one table undo step. Changed rows must be excluded or proposed again. Table choices and document edits have separate undo histories. Commit the table yourself.
- `docgit_briefing` checks quoted words against a passage in a commit and marks statements without a verified quotation. Check the interpretation yourself. Copy the briefing or save it as a text file from the conversation.
- Connect an agent before opening the contribution review. The sharing button invites that conversation to use `docgit_contribution` while the review is open. With Claude Code, send the instruction in its own window. Manual choices are protected. Check the proposed placements and reasons before committing. Reopen the same file to resume unfinished choices on this device. An agent may retain what it read.
