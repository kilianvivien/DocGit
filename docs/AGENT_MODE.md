# Agent mode

**Status:** built for V1 on 26 December 2026, in the desktop apps only. Marked **Experimental** in the app until [these checks](#not-checked) are done. The owner moved it forward from after V1 and asked for an agent that can do everything DocGit does. This replaces the first plan, in which the agent could only suggest.

## In short

- A conversation in the **Agent** tab of the right pane, with **Mistral Vibe**, **Codex** or **Antigravity**. The person installs the agent and signs in with their own account.
- The agent works through [33 tools](#tools). It reads, edits the open text, comments, compares, commits, branches, merges and undoes. The person sees each result on the page.
- The person chooses what it may do: **Read only**, **Ask before changes** (the default) or **Make changes**.
- Every edit and action can be undone like the person’s own. What the agent does in the history is signed “Mistral Vibe (for Ana)”.
- DocGit has no account, no key and no server for this. It starts nothing until the person agrees.

A web page cannot start programs, so the browser version only explains this.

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
| Skills | [`web/agent/skills`](../web/agent/skills) | Short instructions: editing, reviewing, comparing, versions and points. Given as files in the agent’s folder and by `docgit_guide` |
| Pane and settings | [`web/agent/pane.ts`](../web/agent/pane.ts), [`settings.ts`](../web/agent/settings.ts), [`words.ts`](../web/agent/words.ts) | Everything the person sees, in English and French |
| Process | [`desktop/src/agent.rs`](../desktop/src/agent.rs) | Finds and starts the program, moves its messages, ends it with all it started |
| Tool server | [`desktop/src/mcp.rs`](../desktop/src/mcp.rs) | The [Model Context Protocol](https://modelcontextprotocol.io) over HTTP, on this computer only |

No library was added for either protocol.

## The three agents

| Agent | Program | Install | Sign in |
|---|---|---|---|
| Mistral Vibe | `vibe-acp` | `uv tool install mistral-vibe` | In the pane, or `vibe` |
| Codex | `codex-acp`, with `codex` | `npm install -g @openai/codex @agentclientprotocol/codex-acp` | In the pane, or `codex login` |
| Antigravity | `agy` | `curl -fsSL https://antigravity.google/cli/install.sh \| bash` | `agy login` |

DocGit looks in `PATH` and in the usual folders, because an app started from the Finder does not have the `PATH` of the terminal. **Settings → AI agent** shows what was found and lets the person choose another program.

## Tools

| Group | Tools | Read only | Ask before changes | Make changes |
|---|---|---|---|---|
| Reading | `guide`, `status`, `read`, `find`, `history`, `compare`, `changes`, `origin`, `comments`, `points`, `show`, `export` | Runs | Runs | Runs |
| Text and page | `replace_text`, `insert`, `delete`, `move`, `set_style`, `format`, `edit_table`, `page_setup` | Refused | Asks | Runs |
| Review | `suggest`, `comment`, `answer_comment` | Refused | Asks | Runs |
| History | `commit`, `create_branch`, `switch_branch`, `rename_branch`, `tag`, `restore`, `merge`, `undo` | Refused | Asks | Runs |
| Always a question | `delete_branch`, `decide_point` | Refused | Asks | Asks |

The names start with `docgit_`. `docgit_export` only opens the export dialog, and the person finishes it.

**There is no tool** to mask a text for good, to delete a project, to join another copy, to open another project or to reach a file or a folder.

## What the agent can read

The text, the history, the comments and the points of the project that is open. With each message it also gets the name of the branch, the view on screen and the words that are selected. The person can leave the selection out.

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
- The tool server refuses a wrong token, a foreign host and a page of a browser, in `cargo test -p docgit-desktop`.
- **Mistral Vibe 3.2.9 and codex-acp 2.18.0**, the real programs, on Linux on 26 December 2026. Each one started, showed the sign-in, and with a scripted model on the same machine read the project, asked, and wrote a passage. No account and no real model were used.

## Not checked

1. A conversation with a real account and a real model, for each agent. It decides whether the skills are good enough.
2. **Antigravity** at all. Its program was not available. If it names its calls in another way, DocGit asks twice instead of once, and changes nothing without a question.
3. The Mac and Windows apps: finding the programs, choosing one, signing in through the browser, and ending all processes.
4. The [terms of the three makers](https://antigravity.google/terms) for this use, and the wording of the consent.
5. A long conversation, and a real model on a long document. With the stand-in, the tools read, styled, edited, compared and undid a text of 30,000 words. A tool gives at most about 30,000 characters at a time, and says where to go on.

## Risks

| Risk | What limits it |
|---|---|
| A document gives orders to the agent | Questions before changes, no tool for what cannot be undone, undo |
| People allow everything out of habit | The card shows the words. Points and branch deletion always ask |
| An update of an agent changes its messages | An unknown call shows a card. Tested versions are listed above |
| The agent loads other tools of the person | The consent says so, and those tools ask through DocGit when the agent asks |

## Sources

The way to find and start each agent comes from [Calqo](https://github.com/kilianvivien/calqo) at commit `cb134be`, by the same author, under the MIT licence. See also [codex-acp](https://github.com/agentclientprotocol/codex-acp), [Vibe in other editors](https://docs.mistral.ai/vibe/code/use-vibe-in-other-ides) and [Antigravity over ACP](https://antigravity.google/docs/ide/extensions/acp/).
