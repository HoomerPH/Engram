---
name: engram-memory
description: How to read and write Engram's memory graph through its MCP tools. Use when saving facts, decisions, preferences or project knowledge with memory_write, recalling context with memory_search or memory_read, removing stale memories with memory_forget, or closing a session with episode_save.
---

# Using Engram Memory

Engram is a memory graph shared by agents and the person. Everything you write can be read and edited by them, so write for a future reader who has none of your current context.

## Start a session with context

Call `context(task, scope?, budget?)` before your first reply of a session:

- `task`: the user's request in a few words (omit when it is not clear yet)
- `scope`: `global` or `project:<name>` (default `global`)
- `budget`: approximate token budget (default 1200)

It returns the taste rules for the scope, memories relevant to the task and
recent episodes, packed to fit the budget. Use it; do not repeat it back to the
user.

## Recall before you write

1. `memory_search` by topic, then `memory_read` for the exact entity names.
2. Update an existing entity instead of creating a near-duplicate.
3. Only then `memory_write`.

## What belongs in memory

Save:
- Durable facts about a project, system or person.
- Decisions and the reason behind them.
- Working commands, paths, gotchas.
- Approaches that failed, and why.

Do not save:
- Transient task state.
- Secrets, tokens, passwords, full file contents.
- Anything you can cheaply re-read from the codebase.

## Entity naming

- One stable, descriptive name per thing: `engram`, `deploy-process`, `user-preferences`.
- Use the same name every time. Renaming splits the memory.
- Types are lowercase nouns: `project`, `person`, `tool`, `process`, `preference`, `topic`.

## Observation style

One fact per observation, standalone and declarative.

Good:
- "The vault is the source of truth for notes; SQLite indexes the graph."
- "Deploys run from deploy.ps1 on the release branch."

Bad:
- "Misc notes from today." (transient, vague)
- "Also it uses Rust and Laravel and SQLite and MCP and..." (several facts in one)

## Relations

- Active voice: `uses`, `depends-on`, `owned-by`, `supersedes`.
- Only link entities that both exist.

## Forgetting

When a fact stops being true, delete the stale observation with `observation_delete` instead of adding a contradicting one (deleting an entity's last observation removes the entity). Use `memory_forget` only when the whole entity is obsolete; it reports not-found names instead of skipping them silently.

For notes: `note_delete` moves a note to Trash (soft, restorable — never a permanent erase). `inbox_review {id, action}` approves or rejects agent-written notes in the Note Inbox (reject trashes the note). Reviewing taste rules is separate: `taste_approve`/`taste_reject`/`taste_delete`.

## Linking a memory to a note

When a memory is about a specific note, pass `source_note` (its path or title)
to `memory_write`. The note page then shows the memory beside the note.

## Episodes

At the end of a meaningful session, call `episode_save` with a summary that names the decisions made and their outcomes. Episodes are history; entities are current state.

## One instance per project

You are connected to exactly one Engram instance: your repo's (its per-repo MCP config points at its own port, vault and database). Memories, notes, taste and episodes never cross projects - there is no global instance to fall back to, and that is deliberate. If the engram tools are missing in a repo, it is not registered yet: tell the user to run `engram project:init <slug>` in that repo (or use the tray app's Register Project). Never run project:init/rm yourself.
