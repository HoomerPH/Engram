# Engram Design

Status: agreed layout, pre-implementation
Scope: v1 notepad UI (three-pane workspace)

## Design read

A local knowledge workspace for one power user: Notion-style editing on plain
Obsidian files, with agent memory and learned taste visible and editable.
Warm editorial surface, cool blue accents, quiet chrome, prose-first.

## Palette

From the Color Hunt palette `f0efe0 83d7ea 4688bd 304b8e`, with two derived
neutrals.

| Token | Hex | Use |
| --- | --- | --- |
| paper | #F0EFE0 | App canvas |
| raised | #FAF9EF | Cards, editor surface |
| border | #D8D5C0 | Hairlines, dividers |
| ink | #1F2A44 | Body text (derived) |
| navy | #304B8E | Headings, primary buttons, active nav |
| blue | #4688BD | Links, secondary actions |
| cyan | #83D7EA | Selection, focus ring, highlights, badges |

Measured contrast:

| Pair | Ratio |
| --- | --- |
| `navy` #304B8E on `paper` #F0EFE0 | 7.19:1 |
| `blue` #4688BD on `paper` #F0EFE0 | 3.29:1 |
| `cyan` #83D7EA on `paper` #F0EFE0 | 1.41:1 |
| `ink` #1F2A44 on `paper` #F0EFE0 | 12.31:1 |
| `paper` #F0EFE0 on `navy` #304B8E | 7.19:1 |
| `cyan` #83D7EA on `navy` #304B8E | 5.10:1 |
| `ink` #1F2A44 on `raised` #FAF9EF | 13.48:1 |

Rules:
- cyan is decoration only on paper. Never body text on cream.
- blue on paper passes for large text, icons and links with underline, not small body copy.
- navy and ink carry all reading text.
- No dark theme in v1. One theme, done well.

## Typography

- Headings and note titles: **Newsreader** (serif, optical sizing).
- UI chrome: **Geist Sans**.
- Code and frontmatter: **Geist Mono**.
- Prose size 16px / 1.7, UI 13px, code 13px.
- One type scale: 12, 13, 16, 20, 26, 34.

## Surfaces and shape

- Radius scale: 6 (chips), 10 (cards), 14 (panels).
- 1px borders, no glassmorphism, one soft shadow for overlays only.
- Spacing on a 4px grid; generous vertical rhythm in prose.

## Shell

```
+---------------------------------------------------------------------------+
| Top bar: Engram   [Search or jump to...  Ctrl K]        [+ New note] [..]    |
+------------+------------------------------------------+-------------------+
| Sidebar    | Note header                              | Context panel     |
| 248px      |  Title (editable, serif)                  | 300px             |
|            |  [tag] [tag] [status] [+ property]        |                   |
| Inbox  12  |------------------------------------------| Backlinks (3)     |
| Notes      |                                          | Outgoing (2)      |
| Projects   |  CodeMirror editor                       | Tags              |
| Taste      |  live preview, wikilinks, checkboxes     | Agent memory      |
| Memory  5  |                                          |  - observations   |
| Daily      |                                          |  - episodes       |
|            |------------------------------------------|                   |
| Settings   |  1,240 words   Saved 10:42   Backlinks 3  | [collapse]        |
+------------+------------------------------------------+-------------------+
```

Widths: sidebar 248px, context 300px, editor content max 760px centered.
Top bar 52px. Everything else fills.

## Pages

### Notes (index)

- Notes grouped by folder, with a compact table view (frontmatter columns)
  togglable from the sidebar.
- Rows: title, tags, updated, source (agent/human).
- Empty state: "Your vault is quiet. Write the first note."

### Note (show)

- URL: /notes/{path} (URL-encoded relative path).
- Header: inline-editable title, property chips from frontmatter, breadcrumb.
- Editor: CodeMirror 6, markdown, live preview decorations.
  - Modes: Write (default), Source, Split.
  - Wikilink autocomplete on [[.
  - Checkboxes interactive, headings styled, links clickable.
- Autosave: 800ms debounce, status in the footer (Saving... / Saved 10:42).
- External change banner: "This file changed on disk" with Reload / Keep mine.
- Footer: word count, save status, backlink count.

### Context panel

Four stacked sections, collapsible:
1. Backlinks: notes linking here, with a one-line snippet.
2. Outgoing: links from this note.
3. Tags: chips, click to filter.
4. Agent memory: observations whose source note is this note, plus recent
   episodes that mention it.

### Memory Inbox

Full-width review page, the trust surface of the product.

- Header counts: Notes 3, Memories 5, Taste 2, Episodes 1.
- Tabs: Notes / Memories / Taste / Episodes.
- Row: source badge (agent), title, preview, scope, confidence meter for taste,
  evidence links.
- Actions per row: Open, Approve, Edit, Reject.
  - Approve on taste: confirm and pin the preference.
  - Reject: archive the observation or delete the proposal.
- Empty state: "Nothing to review. The agent owes you nothing."

### Taste

- List of preferences grouped by scope (global, project, language).
- Each row: rule, category, confidence meter, evidence count, last reinforced.
- Inline edit, pin, delete.
- Conflicts flagged with both rules side by side.

## Components

- Shell: AppShell, TopBar, Sidebar, SidebarSection, NavItem (with count badge)
- Note: NoteHeader, PropertyChip, EditorPane (CodeMirror wrapper), SaveStatus,
  ExternalChangeBanner
- Context: ContextPanel, BacklinkItem, LinkItem, TagChip, MemoryItem, EpisodeItem
- Review: MemoryInboxPage, ReviewTabs, ReviewRow, ConfidenceMeter, EvidenceList
- Shared: CommandPalette, NotePicker, EmptyState, Skeleton, Badge

## States

- Loading: skeleton rows and a skeleton editor, never a spinner-only screen.
- Empty: every list has a sentence, not just whitespace.
- Error: banner with retry, keep the editor usable.
- Unsaved and conflict states are always visible, never silent.

## Keyboard

| Key | Action |
| --- | --- |
| Ctrl K | Command palette |
| Ctrl N | New note |
| Ctrl S | Save now (autosave still runs) |
| Ctrl B | Toggle context panel |
| Ctrl E | Cycle Write / Source / Split |
| [[ | Wikilink autocomplete |
| Esc | Close overlay or cancel edit |

## Responsive

Desktop-first. Below 1100px the context panel becomes a slide-over. Below
800px the sidebar collapses to an icon rail. Phone-native comes later.

## Implementation slices

1. Shell + sidebar + notes table + note page read-only.
2. CodeMirror editor with autosave and properties.
3. Context panel (backlinks, links, tags, agent memory).
4. Memory Inbox and Taste pages.
5. Demo seed + polish (focus states, empty states, the 2-minute flow).

## The demo flow

One path, end to end:

1. Open a note and edit it.
2. The agent saves an observation and records a taste signal over MCP.
3. Memory Inbox shows the new memory and a proposed preference.
4. Approve the preference; it appears in Taste with confidence.
5. Back in the note, the context panel now shows the new backlink and memory.

## Decided

- One simple table view of notes in v1 (frontmatter columns), no board yet.
- "/" opens the most recently updated note. The notes list lives in the sidebar
  and the command palette.
- The Inbox badge counts unreviewed agent notes. This needs a reviewed flag on
  notes (source + reviewed_at columns) when the Memory Inbox is built.
- Type: Newsreader + Geist Sans + Geist Mono.
