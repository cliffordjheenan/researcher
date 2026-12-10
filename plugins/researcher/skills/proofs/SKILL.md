---
name: proofs
description: Pinning a formal step in Lean, or writing out an argument's chain. Use when a result rests on an algebra step, an equality condition, a case split or a claimed equivalence, or when an argument needs its premises and steps checked.
---

# Proofs

A prose chain is where a hypothesis gets dropped unnoticed, so what a result rests on is written out, and pinned
formally where that is possible.

## Any argument

Number the premises. Write each step and what it follows from. Name what is assumed and not shown. Check for a word
that changes meaning partway. Then apply the `attack` skill's test: run the same argument on a case where the
conclusion is plainly false.

## Lean

Lean is for proof, not computing. The study's one Lean project is `compute/lean/`, with Mathlib, so its cache is
shared. Read the current Lean and Mathlib documentation when setting it up, since versions move. `lake build`, run in
the shell, checks it and is logged in `runs/`. What "proved" means -- no `sorry`, the axioms printed, the statement
compared, the user's acceptance, a blind statement check, the versions recorded -- is the study's
`.claude/rules/lean.md`, which loads with any Lean file. The session that writes the Lean never does its own
statement check: it makes the stripped copy and leaves the check to a person or a fresh session.

Pin only what the work rests on: an equality condition, a case split, a claimed equivalence. State exactly what the
Lean statement says in words, and whether it is the same claim, as the gap between them is where errors live. Report a
Lean result with its `#print axioms` line, and treat any `sorry` or added axiom as `open`.
