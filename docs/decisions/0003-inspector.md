# 0003. Inspector

**Status:** accepted and built, 26 December 2026. The owner asked for a side pane for Points, the lens and, later, an AI agent. Comments and the agent are built since. On the same day the owner asked for icons on the tabs and moved the agent into V1.

## Decision

An inspector stands on the **right** of the text. The [PRD](../PRD.md#3-the-writing-experience) already plans one there, and the left side holds projects, branches and the outline. It takes room beside the page instead of covering it, so a clause and its alternatives are visible together.

| Tab | Shows | When |
|---|---|---|
| **Points** | The points in the order of the text. The selected one is open, with its choices | First |
| **Lens** | The selected article as each source wants it | First |
| **Comments** | Discussions at the selected place | [Phase 09](../IMPLEMENTATION_PLAN.md#phase-09-comments-suggestions-and-full-exchange) |
| **Agent** | A conversation with Mistral Vibe, Codex or Antigravity, which works in the project | V1, in the desktop apps, off until the person agrees |

Each tab is an icon alone, in one low row. Its name is the tooltip and what a screen reader says. It also carries a number where something waits: unresolved points, open discussions, or “!” when the agent needs an answer. The left and right arrow keys go from tab to tab. **Agent** can be turned off in the settings. It is the only tab that also stays beside **Tracks**, so that a comparison and the conversation about it are visible together.

**The table (first called Columns), Changes and Session keep the full width.** They compare whole texts and do not fit in a narrow pane. They share one view, **Compare**, beside Write and Tracks in the switcher.

## How it behaves

- The page and the pane follow each other. Placing the caret in a passage with a point opens that point. Opening a point scrolls the page to its passage and marks it. The caret stays where it was. The lens follows the article of the caret.
- Its button is the last one of the toolbar. **Points and Lens** in the View menu of the Mac does the same (⌥⌘I), and Ctrl+Alt+I on Linux and Windows. Escape hides it and returns to the text. A new window starts as the last one was left. The owner confirmed the right side and the button on 26 December 2026.
- It is 380 points wide, and its edge can be dragged or moved with the arrow keys, from 320 to 560.
- When the window has no room for both sides, the left sidebar folds. It comes back with the room. On a small screen the pane takes the whole width.
- Points can be settled only when the working copy is committed. While there are uncommitted edits, the pane stays readable and says so in one line. What was being written for a point is kept until then, as long as the page is open.
- The result is still checked before anything is committed.

The page draws the pane on every system. On the Mac the toolbar button is native, and the pane has no glass yet.

## The agent

The first decision was that the agent only suggests. The owner changed it: the agent can edit, commit and merge, with a question before each change unless the person chooses otherwise. [Agent mode](../AGENT_MODE.md) has the details.

## Remaining

- Try it on a real Mac, and decide there whether the system should draw the pane’s background as it does the sidebar’s.
- Try the agent with real accounts, as [the plan](../IMPLEMENTATION_PLAN.md#1-the-agent-with-real-accounts) says.
