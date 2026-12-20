---
name: claims
description: Keeps the study's claims register, claims.md -- every claim with its status, what it rests on and what depends on it, and the user's acceptance of each proved or computed statement. Use when a claim is made, derived, computed, proved, refuted or retracted, when a result goes into a draft, or when the user asks what is established.
---

# The claims register

`claims.md` is the study's map of what it claims and how settled each claim is. It is what kept long proofs on track
when they were done at scale: Anthropic's first attempts at Fermat in Lean failed when agents "quickly lost track of
the project's state"; what worked kept a graph of statements, each with a natural-language description (Anthropic,
"Formalizing Fermat's Last Theorem", 2026). A study's register is that graph at the size of one person's work.

## An entry

```
## C<n> -- <the claim in one plain sentence>

- Status: stated | derived | computed | proved | refuted | retracted
- Rests on: C<m>, C<k>; or a source with its locator; or none
- Evidence: where -- a derivation (file, section), a run (runs/ entry), a Lean theorem (file, name), an argument
- Statement accepted: <date> by the user, in these words: "<the plain statement they read>" -- or "not yet"
- Notes: what would refute it; what it could not accommodate; scope
- Gate: for a claim about a physical system, the `physics-checks` gate item by item; otherwise n/a
- Scope: for a proved claim, what Lean covers (file, theorem names); what is cited and not formalised; what is modelling
```

Ids are never reused. An entry is never deleted: a claim that fails is `refuted` with what refuted it; one withdrawn
is `retracted` with why. Both are results.

## Status, and what each needs

| Status | Needs, in the entry's evidence |
|---|---|
| stated | nothing yet -- a claim the study intends to examine |
| derived | a chain written out from stated premises, with its file and section |
| computed | a run in `runs/` whose output was read, against a falsifier set before it |
| proved | Lean: compiles with no `sorry`, `#print axioms` shows only the standard three, the statement compared where a reference exists (the study's `.claude/rules/lean.md`) |
| refuted | the run, counterexample or argument that refuted it |
| retracted | why it was withdrawn |

A proved claim with anything load-bearing outside Lean -- a cited theorem not formalised, a modelling step -- is
reported as "proved (Lean core)" with its Scope, never "proved" alone. A claim about a physical system passes the
`physics-checks` gate before `computed` and climbs its ladder (stated, derived, computed, physics-checked, proved
(Lean core), proved, reviewed).

A claim is only as settled as the least settled claim it rests on: a claim resting on a `stated` one is reported with
that dependency named, never as settled.

## The statement check

A `computed` or `proved` claim counts only once the user has read its statement in plain words and accepted that it
says what was meant. Show them the statement -- the docstring's words, with every hypothesis -- ask, and record their
answer and the date in the entry. A machine-checked proof of the wrong statement proves the wrong thing.

## Keeping it true

- Update the entry in the same step as the work that changes it, never later from memory.
- On re-reading, audit statuses against their evidence rather than inheriting them.
- When a draft is written, every claim in it is cited by its id, and its status is the register's.
