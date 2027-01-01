---
name: docgit-edit
description: How to edit the open DocGit document in place - rewriting words, adding, moving and formatting passages, tables and footnotes - so that formatting, comments and history stay right.
---

# Editing the text

- **Change words** with `docgit_replace_text`. Give the shortest `old` that is found only once in the passage. Only the words that differ are touched, so bold words, links, footnotes and comments around them stay.
- **Do not delete a passage and insert it again** to change it. Its history and its comments would be lost. Edit it, or move it with `docgit_move`.
- **Prepare a task together.** Under Ask before changes, pass `draft: true` on your first edit, including insert, move, delete, set_style, format or edit_table. Continue editing the draft without waiting. Read and find see your changes and give IDs for new passages and cells. Report the draft as pending. Wait for the person to apply the selection before asking to commit or to change branches.
- **Add passages** with `docgit_insert`. Choose the style that the neighbours have. Read a similar article first and follow its structure.
- **Numbers are automatic.** `article`, `section`, `clause`, `number`, `letter` and `roman` get theirs from DocGit. Never type “Article 4” or “a)” in the text of these styles.
- **Cross-references are plain words.** After you add, move or remove a numbered article, use `docgit_find` to look for references to the articles behind it, such as “article 5”, and correct them.
- **Footnotes** show as ⟦note⟧. Leave the marker out of `old` and `new`. To change the words of a footnote, use its own ID.
- **Tables**: write in a cell with `docgit_replace_text`, and add or remove rows and columns with `docgit_edit_table`.
- **Long texts**: read the outline, then only the sections you need.

After a large edit, read the changed part once more and check names, dates, amounts and defined terms.

If the person asked for proposals rather than changes, use suggestions. See `review`.
