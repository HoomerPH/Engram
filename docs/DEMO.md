# Engram Demo (2 minutes)

## The film

[Watch the canonical demo film](../engram-living-screencast/engram-living-screencast.mp4)
(86 s, living-screencast style; poster: ../engram-living-screencast/poster.jpg).
It follows the core flow below — write → agent remembers (MCP) → taste proposed →
you approve — and ends with the desktop installer download. The flow after the film
is the full hands-on version, including Ctrl+K, export and themes.

## Setup

    cd app
    cargo run -- migrate
    cargo run -- demo:seed
    laravel dev        # or: cargo run + npm run dev:vite

Open the instance URL printed by `project:init` (fresh-clone legacy dev:
http://127.0.0.1:8000). OpenCode is wired through the project opencode.json
(MCP at that instance's /api/mcp).

## The flow

1. **The notepad opens.** You land on the most recently updated note: three-pane
   shell, sidebar counts, backlinks, tags and agent memory in the context panel.
2. **Ctrl+K.** The command palette jumps to any note or page and runs actions
   (new note, cycle theme). Arrow keys, Enter, Esc.
3. **Write.** Edit in the CodeMirror editor; it autosaves (Saved in the footer)
   and the markdown file changes on disk.
4. **The agent remembers.** Ask OpenCode: "Remember that the vault is the source
   of truth, and save it on this note." It calls memory_write with source_note,
   and the memory appears in the note's Agent memory panel.
5. **The agent learns taste.** Correct a style choice; the agent calls
   taste_record and taste_propose. The rule lands in the Taste page's
   Pending approval section with a confidence bar (it does not reach
   agents yet); a near-duplicate is reinforced, a contradiction is
   flagged as a competing pending rule.
6. **You review.** The Note Inbox lists unreviewed agent notes: Approve or
   Reject (rejected notes go to Trash, where they can be restored or deleted
   forever). Approve pending taste rules the same way on the Taste page —
   only approved rules are injected into agent sessions via context.
7. **Export.** Export JSON downloads the whole graph with provenance; Export to
   vault writes markdown notes into vault/Exports/.
8. **Make it yours.** Cycle the theme in the top bar: auto (system), light, dim
   paper, full dark.

## Talking points

- One substrate, two faces: the agent and the person read and write the same memory.
- Markdown first: the vault is the source of truth, SQLite is the index.
- Taste is not a rules file: the LLM proposes, Engram decides with deterministic
  confidence, and every learned rule is visible and editable.
- Local first: 127.0.0.1 only, no cloud. Embeddings are optional and, when used,
  point at a local endpoint (cargo run -- embed:status reports it).

## What to show if there is time

- /notes table view
- The MCP endpoint directly: tools/list shows the memory, taste, note and
  context tools
- The film: engram.mp4 (Sketchnote), plus Blueprint, Swiss and Keynote variations

## The demo films

    engram-living-screencast/engram-living-screencast.mp4
                                      Living Screencast (86 s, canonical demo)
    engram-film/engram.mp4              Sketchnote (30 s, real UI crops)
    engram-blueprint/engram-blueprint.mp4
    engram-swiss/engram-swiss.mp4
    engram-keynote/engram-keynote.mp4
