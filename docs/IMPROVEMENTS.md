# Engram Improvements

Status: active
Decisions from the planning round: core product depth, agent memory first,
one context-injection tool, API embeddings, trash + restore, full UI polish,
and memory export.

## Phase 0 - Finish the in-flight change (now)

- memory_write resolves a source_note and stores source_note_id.
- The note page lists memories attached to it in the context panel.
- Update the engram-memory skill with source_note.
- Rebuild, run tests.

## Phase 1 - Agent memory in the note page [done]

- Context panel: backlinks, outgoing, tags, agent memory (with timestamps).
- memory_search also matches observation text, not only entity names.
- Empty states for every section.

## Phase 2 - One context tool for session injection [done]

- MCP tool context(task, scope?, budget?):
  - top taste rules for the scope, by confidence
  - memories relevant to the task (search)
  - recent episodes
  - packed into a token budget, clearly sectioned
- The engram-memory skill tells agents to call it at session start.
- Tests for the packing and the budget.
- Built: context(task, scope, budget) MCP tool, shared search module in src/context.rs
  (name + observation text + semantic), lean memory_search, engram-memory skill updated,
  2 tests.

## Phase 3 - Export memories [done]

- MCP tool memory_export(format, scope?):
  - json: the full graph with provenance (entities, observations,
    relations, preferences, episodes, timestamps)
  - markdown: one note per entity plus a digest note, written into
    vault/Exports/
- UI: Export action in the Memory Inbox with a JSON download and a
  "write to vault" option.
- Round-trip import is a later phase.
- Built: memory_export MCP tool (json | markdown), GET /api/memory/export,
  POST /api/memory/export/vault, Export JSON and Export to vault buttons in the
  Memory Inbox, src/exporter.rs, 2 tests. CSV / zip can be added later.

## Phase 4 - API embeddings [machinery built, live key pending]

- Config via env: EMBEDDING_API_URL, EMBEDDING_API_KEY, EMBEDDING_MODEL.
- embeddings(owner_type, owner_id, model, vector) table.
- Embed observations and notes on write; a console command backfills.
- Search: hybrid ranking of FTS hits and cosine similarity, then rerank.
- Graceful fallback to keyword + graph when no key is configured.
- Provider decision: follow the harness. The user wants Engram to use whatever model the
  harness is running (Savant in OpenCode, or a subagent's model in the future), so the
  endpoint and model are env-configured (EMBEDDING_API_URL / EMBEDDING_MODEL / EMBEDDING_API_KEY).
  Caveat: only an embedding-capable endpoint can be used; a chat model cannot embed.
- Built: embeddings table + model, API client, cosine + blob storage, memory_write
  embeds observations, hybrid memory_search with keyword fallback, embed:backfill command,
  2 tests. Set the env vars to go live.

## Phase 5 - Trash + restore [done]

- Soft delete notes: deleted_at column, Trash filter, restore action.
- Reject in the Memory Inbox moves to Trash, not a hard delete.
- Keep the file in vault/.trash until restored or purged.
- Built: notes.deleted_at, soft-delete on reject, GET /trash page, restore and purge
  endpoints, trashed notes excluded from every normal view, sidebar link, 1 test.

## Phase 6 - UI polish [done]

- Command palette (Ctrl+K): notes, entities, actions.
- Keyboard shortcuts: Ctrl+N new note, Ctrl+S save, Ctrl+B context,
  Ctrl+K palette, Esc close.
- Responsive: sidebar to icon rail, context panel to slide-over.
- Dark theme for the notepad.
- Built: three themes (auto follows the system, light, dim paper, full dark) with a
  top-bar cycle toggle remembered in the browser; Ctrl+K command palette (notes, pages,
  actions); shortcuts Ctrl+K / Ctrl+N / Ctrl+B; responsive sidebar; New note creates
  Inbox/untitled-note.md and opens it; notes list + create API; shared note creation
  service used by MCP and the UI; theme-aware CodeMirror colours.

## Verification per phase

- cargo test for every backend change.
- npm run types:check and npm run build for every frontend change.
- A live check against the running app for the demo flow.

## Taste deferrals (found in the taste-loop test pass)

Approval gate (done): preferences carry status (pending/approved/rejected) + reviewed_at. New proposals start pending and stay out of context() until approved; taste_approve/taste_reject (MCP + Taste page) are permissive and idempotent, taste_delete hard-deletes. Notes and taste review are separate surfaces: inbox_review (MCP) approves/rejects agent notes (Note Inbox), taste actions live on the Taste page with a pending badge. Deletion: note_delete soft-trashes (restorable), observation_delete removes one fact (+embeddings, entity when last), memory_forget hardened (embedding cleanup, explicit not-found report).

Still deferred:
- Writers for pinned and superseded_by: nothing sets them yet; conflicts create a competing pending rule at 0.30 with no resolution UI (approving both is possible; ordering is pinned/confidence).
- Taste page has no pin/edit actions (approve/reject/delete only).
- taste_record stores a TasteEvent only; distillation into a Preference still depends on the agent calling taste_propose.

## Graph view (done)

- GET /graph reindexes the vault on load, then renders all non-trashed notes as nodes (degree from note_links; orphans included, dim) and resolved wikilinks as edges. Trashed/missing endpoints, duplicates, and self-links dropped by the payload builder.
- Hand-rolled SVG in resources/js/components/graph-view.tsx: deterministic spiral seed + capped force settle, pan/zoom/reset, hover highlights neighbours, click opens the note. No new dependencies.
- Entity/Relation knowledge graph remains unused; the note graph is the shipped graph for now.
