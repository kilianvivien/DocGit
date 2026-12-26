---
name: docgit-compare
description: How to compare versions, branches or commits of a DocGit document, and explain or summarise what changed and why it matters.
---

# Comparing versions

1. Find the versions. `docgit_history` lists commits, tags and branches. The text now is the empty name, and `last` is the last commit.
2. Call `docgit_compare` with the earlier version in `from` and the later one in `to`. Use `docgit_changes` for what is not committed yet. Use `show` when the person would like to see the comparison.
3. Read the passages around a change when its meaning depends on them.

In the answers, [-words-] were removed and {+words+} were added. `moved` means that the passage changed place.

## Explaining

- Start with what changes in substance: duties, rights, amounts, dates, conditions. Then wording. Group what belongs together, and name the articles by their number and title.
- Say what a change does, not only that it exists: “The deadline goes from 30 to 45 days, for every order.”
- Say plainly when something has no effect on the meaning.
- Point to what somebody should decide or check. Do not guess at intentions. `docgit_origin` says who wrote a wording, when and with which message.
- Do not say that nothing else changed unless you have read every part of the answer. `next` says that there is more.
