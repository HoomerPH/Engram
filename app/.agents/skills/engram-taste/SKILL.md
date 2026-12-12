---
name: engram-taste
description: How to capture taste signals and propose preference learnings in Engram. Use when the user corrects your output, edits generated code, rejects a suggestion or praises a choice, and when proposing, listing or reviewing learned preferences.
---

# Taste in Engram

Taste is what a person consistently prefers beyond correctness: naming, structure, tooling, formatting, architecture. Engram learns it from signals, not from a one-off prompt.

## The division of labor

- You (the LLM) extract and propose.
- Engram (Rust) decides whether a proposal is a duplicate, a contradiction or a new learning, and computes confidence.

Never assign final confidence yourself. Say what changed and why; Engram scores it.

## Capturing a signal

Call `taste_record` with:

```json
{
  "kind": "correction | edit | rejection | praise",
  "payload": {
    "context": "what was being done",
    "before": "what you produced",
    "after": "what the user wanted",
    "reason": "why, in the user's terms if known",
    "scope": "global | project:<name> | language:<lang>",
    "category": "style | naming | structure | tooling | architecture | testing | docs"
  }
}
```

Record the signal while it is fresh. Use `edit` for post-accept changes, `correction` for explicit fixes, `rejection` for discarded output, `praise` for accepted choices worth reinforcing.

## Proposing a preference

Before proposing:
1. `taste_list` for the scope and read existing rules.
2. If the rule already exists, reinforce it with new evidence instead of duplicating it.
3. If it conflicts, record both and leave the conflict for review.

A good preference is:
- Imperative and testable: "Prefer named exports over default exports."
- Scoped: `global` means this whole project (there is no cross-project taste anymore - one instance per project), `project:<name>` / `language:<lang>` narrow it inside the instance.
- Backed by at least two independent signals, or one explicit correction.
- Free of secrets and of context that only made sense in one file.

Bad proposals: "Write better code." / "User likes Rust." / anything inferred from a single ambiguous edit.

## Approval lifecycle

New proposals start **pending** and are not injected by `context()` until the person approves them. Reinforcing a pending rule keeps it pending; reinforcing an approved rule keeps it approved.

- Never approve your own proposal unprompted. Use `taste_approve` only when the user instructs it in the current conversation.
- `taste_reject` is the reversible "never mind" (excluded from context, reinstatable via `taste_approve`).
- `taste_delete` permanently removes a rule. Use only on an explicit delete instruction; prefer reject when unsure.
- `taste_list` defaults to approved + pending with a `status` field; pass `status` to filter (pending/approved/rejected/all).

## Review

The person owns the profile. Pending rules wait on the Taste page's Pending approval section (or, at the user's instruction, via `taste_approve`/`taste_reject`). In review, show the rule, its scope, confidence and evidence. Pin what is always true, delete what was mislearned, merge overlapping rules.
