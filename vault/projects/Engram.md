---
title: Engram
tags: [project, engram]
status: active
stack: [rust, laravel, sqlite]
---

# Engram

The memory substrate for agents and humans.

## Decisions

- Rust core (memd) owns SQLite; Laravel is UI only.
- Markdown is the source of truth for notes; SQLite is the index and graph.
- Databases are frontmatter properties plus SQLite views.
- Taste preferences are global and per-project, with a review screen.

## Links

- [[Welcome]]
