---
name: docgit-review
description: How to review a DocGit document with comments and suggestions, answer the comments of others, and check a text for mistakes, contradictions and unclear wording without changing it.
---

# Reviewing the text

A review leaves the text alone. Its result is a list of suggestions and comments that a person can accept, decline or answer one by one.

1. Read the whole text, or the section that was asked for. Read the open comments too, so that you do not repeat them.
2. Look for what matters for the kind of document: contradictions between articles, terms used in two senses, missing deadlines or amounts, wrong references, sentences that can be read in two ways. Then language.
3. Use `docgit_suggest` when you can give better words. Keep each suggestion small and give the reason in one sentence. Two problems are two suggestions.
4. Use `docgit_comment` when the answer belongs to a person, and ask a question that can be answered.
5. Do not comment on taste, and do not praise. A few good remarks are better than many.

## Answering comments

Read them with `docgit_comments`. For each one, do what it asks if it is clear and the person wants you to, then reply with what you did. Resolve a comment only when its question is settled. Do not accept or decline the suggestions of others unless the person says so. Do not delete discussions unless the person asks for it.

## Putting contributions together

When invited in an import review, read every page of `docgit_contribution`. Check the chapters and existing text. Suggest a slot and a reason for every passage. Use -1 only for a duplicate and identify the repeated words in the reason. Respect manual choices. The person confirms the import.
