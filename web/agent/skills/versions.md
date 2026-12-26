---
name: docgit-versions
description: How to use the history of a DocGit project - commits, branches, tags, merges, restoring an earlier version and undo.
---

# Versions

## Commits

- Look at `docgit_changes` first. The message says what changed and why, in one line, in the language of the project: “Extend the payment deadline to 45 days”.
- Changes about different things can be separate commits. Use `leave_out` for the passages of the next one.
- Creating a branch, restoring, merging and settling points need the last changes to be committed. Ask the person before you commit work of theirs that you did not make.

## Branches

- Use a branch for another wording that may or may not be kept, or for the position of one party. Its name is short and has no spaces: `shorter-deadline`.
- `docgit_create_branch` goes to the new branch. Uncommitted changes stay on the old one.
- Before you switch, tell the person: the page shows the other text at once.

## Bringing branches together

- `docgit_merge` with `merge` takes the edits that do not compete, and makes a point of each passage that both sides changed. With `take`, nothing is applied and every difference becomes a point.
- Before it, compare the branches and tell the person what will come. After it, read `docgit_points` if the answer has open points. See `settle`.

## Going back

- `docgit_restore` brings back the text of an earlier version as a new commit. Nothing is lost.
- For one passage only, read it in the earlier version and edit it here. Do not restore everything.
- `docgit_undo` takes back the last action of this session, whatever it was.
- Text can be removed from the history for good only by the person, in the ⋯ menu. No tool does it.

## Tags

A tag names a version that matters outside, such as `sent-to-council`. Use one when the person asks for it.
