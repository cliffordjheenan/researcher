---
name: physics-checks
description: The physical gate a physics claim passes before it is filed above `stated` -- the regime card, units, limits, symmetries and conservation, convergence, an independent route, data and controls -- and the scope line saying what a formal proof covers and what it does not. Use when a study's claim is about a physical system (a field, a spacetime, a particle, a material, a measurement), before such a claim enters claims.md as derived, computed or proved, when Lean is used on physics, and when a physics result goes into a draft.
---

# Physics checks

A mathematical claim checked in Lean is exactly as good as its statement. A physics claim has a second gap: between
the physical system and the statement. A machine-checked proof can be sound and still be about the wrong equations,
the wrong regime or a lemma that was translated wrongly. This gate closes that gap, step by step, before a physics
claim is filed above `stated`.

## 1. The regime card

Written before the work, in the claim's notes (`notes/regime/C<n>.md`), each line with a source and locator:

- **System**: what physical system, in the field's terms.
- **Model**: the equations or structures used.
- **Idealisations**: every one, and for each approximation the small parameter it neglects.
- **Regime**: the limits taken (high density, weak coupling, large N, low energy) and the scale where the claim stops
  holding.
- **Conventions**: units, metric signature, sign conventions, normalisations, factors of 2 and 2π.
- **Observable**: the quantity a measurement or a simulation would read, and how it connects to the statement.

## 2. The gate

Each item is marked `pass`, `fail` or `n/a` with the reason, and each `pass` points at a run in `runs/` or a
written derivation. A claim is `computed` only after items 1, 4 and 7; `physics-checked` after all of them.

1. **Units.** Every formula is dimensionally consistent; the code carries units or a dimension test.
2. **Known limits.** The result reduces to the established one in each limit where it should; the limit and its
   source named.
3. **Symmetries and conservation.** The invariances the model has, the result respects; quantities the model
   conserves stay conserved in the numerics, to a tolerance set before the run.
4. **Convergence.** At least three resolutions, densities or step sizes, trending; for a random method at least two
   independent seeds.
5. **An independent route.** A second method agrees: analytic against numeric, another discretisation, another code,
   another session's derivation.
6. **Data and bounds.** Where a measurement or a published bound bears on the claim, it is compared, with its
   locator. A claim that contradicts a measured bound is `refuted` unless the regime card excluded that regime before
   the comparison.
7. **Controls.** A case where the effect must be absent shows it absent (a simply connected space beside a
   multiply connected one; the free theory beside the interacting one).

## 3. Lean on physics

- Mathlib for pure lemmas. For fields, units, tensors and index notation, Physlib (leanprover-community; PhysLean,
  formerly HepLean, merged with Lean-QuantumInfo): open its documentation before relying on one of its definitions.
- **The statement compared.** A second session writes the formal statement from the regime card alone; the two are
  compared and every difference resolved before `proved`. Then the user's statement check (the `claims` skill).
- **The scope line.** Every proved physics claim carries three lists in its claims entry: what Lean covers (file and
  theorem names); what is cited and not formalised (each with its locator); what is physical modelling (the regime
  card). With anything load-bearing outside Lean it is reported as "proved (Lean core)", never "proved" alone.

## 4. The ladder

| Label | Needs |
|---|---|
| stated | nothing yet |
| derived | a written chain from stated premises |
| computed | runs read against falsifiers set first; gate items 1, 4, 7 |
| physics-checked | the whole gate |
| proved (Lean core) | the core in Lean, no `sorry`, standard axioms only; the rest cited in the scope line |
| proved | every load-bearing step in Lean, the statement compared, the user's statement check |
| reviewed | read by an outside expert, named, with what they checked |

"Solved" is said of a physics problem only at `proved` with the novelty gate passed: the closest papers opened and
read (not search summaries), their number and the searches recorded in `sources/searches/`.

## 5. What to keep apart

- What a source says, what the study derived, and what is the agent's reading: three places, never one sentence.
- A physical picture that motivated a route is not evidence for it; the gate is.
- A premise taken from another group's checked result is tagged where it is used (who, when, what their check
  covers), so that a withdrawal finds everything that rested on it.
