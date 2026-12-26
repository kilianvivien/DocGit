# 0003. Inspector

**Status:** proposed, 26 December 2026. The owner asked for a side pane for Points, the lens and, later, an AI agent. Nothing here is built.

## Proposal

Add an inspector on the **right** of the text. The [PRD](../PRD.md#3-the-writing-experience) already plans one there, and the left side holds projects, branches and the outline. It takes room beside the page instead of covering it, so a clause and its alternatives are visible together.

| Tab | Shows | When |
|---|---|---|
| **Points** | The points in the order of the text. The selected one is open, with its choices | First |
| **Lens** | The selected article as each source wants it | First |
| **Comments** | Discussions at the selected place | [Phase 09](../IMPLEMENTATION_PLAN.md#phase-09-comments-suggestions-and-full-exchange) |
| **Assistant** | Suggestions for the selected place | After V1, off until turned on |

Only the tabs that exist are shown.

**Columns, Changes and Session keep the full width.** They compare whole texts and do not fit in a narrow pane. Columns joins Write and Tracks in the view switcher. Changes and Session open from the Points tab.

## How it behaves

- The page and the pane follow each other. Selecting a clause with a point selects the point. Selecting a point scrolls the page to its clause and marks it.
- It shows and hides like the left sidebar, with its own button at the right end of the toolbar, a shortcut and a menu command. Choosing a point also opens it. Hiding it restores the width and the caret. Each window remembers whether it is shown. The owner confirmed the right side and the button on 26 December 2026.
- It is about 380 points wide and can be resized. When the text would become too narrow, the pane lies over it. On a small screen it takes the whole width.
- Points can be settled only when the working copy is committed. While there are uncommitted edits, the pane stays readable and says so in one line, with a button to commit.
- The result is still checked before anything is committed.
- On the Mac the system draws the pane, as it does the sidebar.

## Place for the assistant

The tab receives the selection, never the whole project by default. Its answers are suggestions that a person puts in the text. It cannot settle a point, approve or commit. The rules of the [PRD](../PRD.md#11-optional-ai-after-v1) apply: nothing is sent before the person sees what is sent and to whom.

## Order of work

1. The empty pane, its toolbar button and its behavior on narrow windows, on all systems.
2. Points moves in, and page and pane follow each other.
3. The lens moves in, and Columns becomes a view.
4. The dialog of today is removed.
