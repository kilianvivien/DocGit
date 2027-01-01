---
name: docgit-compare
description: How to compare versions, branches or commits of a DocGit document, and explain or summarise what changed and why it matters.
---

# Comparing versions

1. Find the versions. `docgit_history` lists commits, tags and branches. The text now is the empty name, and `last` is the last commit.
2. Call `docgit_compare` with the earlier version in `from` and the later one in `to`. Use `docgit_changes` for what is not committed yet. Use `show` when the person would like to see the comparison.
   For several versions at once, compare them one by one with the same source, and call `docgit_show` with `compare`: it opens the table that has a column for each version.
3. Read the passages around a change when its meaning depends on them.

In the answers, [-words-] were removed and {+words+} were added. `moved` means that the passage changed place.

## The comparison table

The person has a table under Compare, with a row for each passage and a column for each version: branches, commits or files. The last column is the final text, which they put together from the others and commit on a branch. Read `docgit_table` through every `next`. Check the status, notes and choices. Use `docgit_arrange_columns` only if asked. For a compromise, call `docgit_propose_row` with `draft: true`, the row key and token you just read, your wording and a reason. Repeat for each row. Leave the review and final commit to the person.

## A briefing since the last session

Confirm the starting version if unclear. Check history, comparisons, comments and points. Use `docgit_briefing` with a statement for each substantive change, its version, passage ID and exact quotation. Include who requested it when known and what is open or settled. Verify the direction of changes to dates and amounts. Leave unsupported statements without a quote.

## Explaining

- Start with what changes in substance: duties, rights, amounts, dates, conditions. Then wording. Group what belongs together, and name the articles by their number and title.
- Say what a change does, not only that it exists: “The deadline goes from 30 to 45 days, for every order.”
- Say plainly when something has no effect on the meaning.
- Point to what somebody should decide or check. Do not guess at intentions. `docgit_origin` says who wrote a wording, when and with which message.
- Do not say that nothing else changed unless you have read every part of the answer. `next` says that there is more.
