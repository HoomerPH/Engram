# Engram Plan

Status: M1 in progress
Stack: Laravel Rust 0.3 (Axum + Tokio) + SQLite + Inertia React/TypeScript
Location: C:\Users\Eumer\Desktop\sideproj-garbage-1

## Vision

A memory substrate shared by agents and humans. Agents read and write it over
MCP; the person sees and edits everything in a notepad UI. Built for the SubQ
Savant $40,000 build giveaway.

## Principles

- One app owns the data. No second process writes SQLite.
- Markdown vault is the source of truth for notes; SQLite indexes the graph.
- Databases are frontmatter properties plus SQLite views (Obsidian-compatible).
- Taste learning: the LLM extracts signals and proposes; Rust decides conflicts
  and confidence deterministically.
- Every learned preference is inspectable and editable.
- Preferences are scoped global and per project.

## Architecture

    app/ (Laravel Rust)
    |- POST /mcp        MCP JSON-RPC endpoint for agents
    |- /notes, /graph   Inertia notepad pages
    |- models           Entity, Observation, Relation, Note, Tag, Episode,
    |                   TasteEvent, Preference
    |- jobs             vault indexing, taste distillation, decay

    vault/              Markdown files (notes, Taste/ notes)

## Milestones

- M0 Scaffold: done (Laravel Rust app, SQLite, domain schema)
- M1 Memory core: MCP tools (7 done), vault indexer, note tools
- M2 Notepad UI: notes list, editor, backlinks, graph view
- M3 Taste loop: capture, propose, merge, review page
- M4 Demo: seed data, README, 2-minute script

## Open questions

- Giveaway deadline and submission format
- Demo centerpiece: notepad UI or taste loop
