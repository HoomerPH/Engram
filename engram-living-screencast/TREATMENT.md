# Engram — living-screencast launch film: TREATMENT

Style: `living-screencast` (Mascot Screencast). Style-faithful redraw confirmed by user:
the film looks like a screen recording of the real Engram UI, but every window is
redrawn in HTML/CSS/SVG; a pixel mascot (the agent/software) acts inside it.
Target: ~86 s, 1920×1080, 30 fps, English narrator voice-over + burned-in captions.
Job: replace the 2-minute demo in `docs/DEMO.md` as the canonical GitHub demo.

**Revision (Graph update):** the shipped app gained a Graph view (`/graph`), Trash,
themed UI (top-bar cycle), Ctrl+K palette and an MCP `context()` tool. The film now
ends with chapter **05 See the connections**: theme cycle (light→dark→light) during
the local promise, Ctrl+K → Go to Graph, Pip hops the wikilink graph (hover lights
neighbours), then the run-locally end card. Sidebar/topbar redrawn to the shipped
shell (Inbox · Notes · Graph · Taste · Memory Inbox · Trash; "local memory" eyebrow;
"v0.1 · local · no cloud"). New narration v10–v11; old CTA line is now v12.

**Revision (desktop app):** Engram now ships as a Tauri desktop app (sidecar server,
NSIS installer `Engram_0.1.0_x64-setup.exe`, first-run vault setup, tray persistence).
The film window is redrawn as the native app window (title bar, no browser address
bar; local-promise spotlight retargets to the wordmark), and the end card CTA is the
installer download with a tray subline. No narration or timing changes.

## 1. Three candidate structures

**A. One note, one loop, one approval (CHOSEN).** One continuous take inside one
screen. A single fictional note is written by the user (cursor), remembered by the
agent (mascot, over MCP), corrected into a proposed taste, and approved by the user
in the Memory Inbox. Four chapters: 01 Write, 02 Agent remembers, 03 Taste,
04 You approve. Rebellion hook cold-open, run-it-locally end card.
Why chosen: it is the actual DEMO.md loop compressed to its trust arc
(write → remember → propose → approve), it reads in 70 s, and every beat is a real
UI state change the mascot can cause. The camera story (note pane → context pane →
inbox) is a single whip-pan grammar the viewer learns once.

**B. Race: old way vs new way.** Split window: a chat agent forgetting between
sessions on the left, Engram remembering on the right, mascot winning on the right.
Rejected: two interfaces double the redraw work, split-screen halves legibility of
the real UI, and the "old way" needs a fake competitor chat UI we must invent —
accuracy risk for a film whose whole promise is honesty about the product.

**C. Correction chase (bug-hunt shape).** Open mid-mistake: the agent writes in a
style the user hates; the mascot is chased through taste_record → propose → conflict
flag until the user pins the rule. Rejected: makes Taste the whole product and
opens on an error, implying the product errs often. Taste is one chapter here,
not the spine.

## 2. Logline and arc

Logline: A local-first memory his agents were not allowed to forget —
proven by writing, remembering, and approving one note on screen.
Setup: local-first rebellion + re-teaching pain (diegetic title inside the app).
Turn: the agent writes back over MCP; a correction becomes a *proposed* taste with
visible confidence. Ending: the user approves it, the film pulls back to the whole
window, and the end card says run it on your machine.

## 3. Benchmark

Learn (grammar only): Screen-Studio camera (auto-zoom to cursor, push-ins, whip-pans,
rack focus), cursor = user / mascot = software (never a hand), diegetic title,
spotlight freeze on the one promise, chapter pills + keystroke HUD + frosted
caption pills, mascot standing only on measured DOM top-edges, music ducked
under calm one-feature-per-line voice.
Don't learn: the demo's story, shots, camera path, sprite character, score shape
or ending (DIRECTOR §11: at least 4 of 6 must differ). The mascot is an original
pixel character; Engram's surface is paper `#F0EFE0`, navy `#304B8E`, blue `#4688BD`,
cyan `#83D7EA` (docs/DESIGN.md, verified against running UI labels in the reference pass).

## 4. Shot list

| # | t (s) | Framing | Camera | Why |
|---|-------|---------|--------|-----|
| 1 | 0.0–3.0 | Full window on wallpaper | slow push-in | Establish "a real app on a desktop" before any zoom; Pip drops onto the window's own top edge (measured DOM), then lands on the note title. |
| 2 | 3.0–8.0 | Medium on note header | push-in to title | Diegetic title: the rebellion line appears as the note's own heading/empty-state text. |
| 3 | 8.0–20.0 | Medium on editor | drift at rest, push-in to caret | User writes (cursor + keystroke HUD); autosave footer's "Saved" + vault file pane tick = cause/effect. |
| 4 | 20.0–21.0 | — | whip-pan editor → context panel | Cause here, effect there: the memory lands in Agent memory. |
| 5 | 21.0–34.0 | Close on Agent memory panel | follow mascot along the memory row | Mascot runs the row it wrote; MCP chip (`memory_write`) shows in HUD/insert, never as fake Engram chrome. |
| 6 | 34.0–47.0 | Medium editor ↔ Taste insert | rack focus between panes | Correction typed; `taste_propose` chip; confidence bar animates 0.62 → 0.81 as evidence ticks. |
| 7 | 47.0–48.0 | — | whip-pan to Memory Inbox | The trust surface: nothing stuck silently. |
| 8 | 48.0–58.0 | Close on Inbox row | push-in + vignette freeze on Approve | Spotlight freeze on the one promise: *you* approve. Cursor clicks; row resolves to pinned. |
| 9 | 58.0–62.0 | Full window | pull back | Short silence-drop before the local promise; whole workflow in view at once. |
| 10 | 62.0–70.0 | End card (diegetic terminal in window) | static, mascot sleeps on finished note | CTA: migrate / demo:seed / laravel dev. Mascot goes to sleep on the approved note as window dims slightly. |

## 5. Beat sheet (narration draft; final timing from TTS word timestamps)

- 0.0 "Your notes shouldn't live in someone else's cloud."
- 5.0 "And your agents shouldn't forget everything between sessions."
- 10.0 "Meet Engram: one shared memory, on your machine, that you and your agents read and write together."
- 18.0 Ch.01 "It opens on plain markdown. You write — it autosaves, and the file on disk is the source of truth."
- 28.0 Ch.02 "Then your agent writes back, over M C P, and the memory lands right here, on this note."
- 38.0 Ch.03 "Correct it once, and Engram doesn't file a rule. It proposes a taste — with a confidence you can inspect."
- 48.0 Ch.04 "Nothing sticks silently. It waits in your inbox, until you approve it."
- 58.0 "Approve it, and it's yours: visible, editable, pinned — and still just local files."
- 66.0 "No account. No cloud memory. Just a vault, a graph, and an agent that finally remembers."
- 54.2 "No account. No cloud memory. Just a vault, a graph, and an agent that finally remembers." (theme beats inside: Pip stomps the top-bar theme button light→dark at ~57 s, back to light at ~61 s; pull-back to full window.)
- 61.8 Ch.05 v10 "And your notes link to each other. Open the graph, and the whole vault is right there." (Ctrl+K palette → Go to Graph; Pip hops Field notes → Atlas brief → Launch checklist along the edges.)
- 69.5 v11 "Hover a note, and its connections light up. This is the memory your agent reads." (cursor hovers Field notes; neighbours and edges highlight navy, rest dims.)
- 76.5 v12 "Run it on your machine." + end card. context() chip (HUD) shows at the head of ch.02, before memory_write.

Fact-check constraints (accuracy wins): no cloud sync claim; embeddings never
promised (keyword+graph fallback is the shipped default); MCP shown as call/result,
not magic; "source of truth" = markdown vault; taste confidence is Engram's
deterministic score, visible and editable; local bind 127.0.0.1.

Fictional data only: note "Field notes: launch film" in a fictional project
"Atlas"; agent memory "The vault is the source of truth; prefer plain markdown
over rich text in project notes."; taste "Prefer plain, direct sentences in
project notes." No personal paths, names, or tokens anywhere.

## 6. Cue map

Tempo 104 BPM, 4/4, chiptune-led (square-wave melody + chip bass over soft piano/jazz bass, light kit); sections per chapter, bar = 2.3 s.
Hi-fi layer: piano + upright bass + brushed kit. Mascot layer: chiptune square
pulse that plays the mascot's steps/jumps and answers the piano on chapter seams.
- 0.0 ch.hook (bars 1–4): piano motif alone, mascot blips on climb-out.
- 8.0 ch.01 (bars 5–9): + bass, brushed kit enters on first keystroke; key foley on beats.
- 28.0 ch.02: kit drops to pulse only while mascot runs the row (tension), crash + tom fill at memory-land.
- 38.0 ch.03: piano returns, confidence ticks = glockenspiel pings on beats 1 and 3.
- 48.0 ch.04: full band one bar, then silence drop (room tone) before "Nothing sticks silently."
- 58.0 pull-back: single held pad under the freeze; theme stomps ride the groove (dark section keeps the band, no low-pass — the reveal is the effect).
- 61.4 ch.05 Graph: tom fill + crash on the wipe, then piano + chiptune hops as Pip jumps node to node; hover highlight lands on a glockenspiel ping.
- 76.6 CTA: piano motif reprise, mascot sleep chirp.
Every cut/whip lands on a bar line; every subtitle starts on a spoken word.

## 7. Sound design table

| Section | Ambience | Foley | Music state |
|---|---|---|---|
| Hook | quiet room tone | mascot climb blips, window pop | piano only |
| 01 Write | room tone | thocky keys + clicks, pane swish, subtle save ding (off word onsets) | +bass/brushes |
| 02 Remembers | room tone | 8-bit mascot steps/run, MCP chip pop + chime on land | pulse only, crash on land |
| 03 Taste | room tone | correction keys, confidence pings | piano + glock |
| 04 Approve | silence drop → room tone | cursor click push, pin pop, mascot cheer chirp | full band 1 bar → held pad |
| Theme cycle | room tone (dark: quieter) | button pops, mascot stomps | groove continues under the reveal |
| 05 Graph | room tone | palette pop, 8-bit hops, hover ping | piano + chiptune hops |
| End card | room tone | mascot sleep chirp, terminal keys (soft) | piano reprise, fade |

Voice: female narrator Kokoro `af_bella` at speed 1.02 (auditioned against
af_heart, af_nicole, bf_isabella and four male voices; no first person
anywhere in the script), slight compression, ~10 dB above music, master
−14 LUFS. Every line verified by ASR transcription (0 mismatches after one
documented `asr` override: Whisper hears "Engram" in v03 as "in Graham";
film anchors use "Meet" in v03).

## 8. Subtitle and title design

Frosted-glass caption pill, bottom centre, never over the element being discussed
and never under the mascot; each cue held ≥ max(1.8 s, speech + 0.6 s). Chapter pill
top-left (01–04). Keystroke HUD top-right, KeyCastr style. No other overlays.
Title is diegetic only (note heading). End-card commands in Geist Mono look-alike
(JetBrains Mono), paper/navy palette, mascot hue = saturated coral (not in the
Engram palette) chosen at stills gate.
