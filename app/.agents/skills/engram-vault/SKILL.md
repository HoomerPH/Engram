---
name: engram-vault
description: Note conventions for Engram's markdown vault. Use when creating or editing notes, deciding where a note belongs, writing frontmatter, wikilinks or tags, or recording taste preferences as notes.
---

# Engram Vault Conventions

The vault is plain markdown and the source of truth. SQLite is only an index. Anything that matters must exist as a file here, readable and editable in Obsidian.

## Folder layout

    vault/
    |-- Inbox/            quick capture, unsorted
    |-- Notes/            durable topic notes
    |-- Projects/<name>/  one folder per project
    |-- Taste/            learned preferences
    |   |-- global/
    |   |-- project/<name>/
    |-- Daily/            YYYY-MM-DD.md
    |-- Attachments/

## Frontmatter

```yaml
---
title: Human readable title
tags: [topic, status]
created: 2026-12-10
source: agent   # omit when a person wrote it
---
```

Taste notes add:

```yaml
category: naming
scope: project:engram
confidence: 0.7
evidence: [[Taste/evidence/2026-12-10-named-exports]]
last_reinforced: 2026-12-10
```

## Naming and links

- Files: `kebab-case.md`. Titles live in frontmatter and the first heading.
- Links: `[[Notes/some-note]]` or `[[some-note]]`; prefer the shortest unambiguous form.
- Tags: `#topic`, lowercase. Reuse existing tags before inventing new ones.

## Writing rules

- One idea per note. If a note needs two H1-level topics, split it.
- Never rewrite a person's note wholesale. Append, or create a linked note.
- Agent-written notes get `source: agent` and a link to the episode or session note.
- If it only exists in SQLite, it doesn't exist. Mirror durable knowledge into the vault.

## Taste notes

One preference per note. Body = the rule, then rationale, then examples (good/bad). Confidence is maintained by Engram; hand-edit it only to correct a mistake.
