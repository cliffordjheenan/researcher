import Mathlib

/-!
# The challenge: statements fixed before their proofs

Each statement here is the one the user accepted, in Lean, with `sorry` for its proof -- written before the proof, so
the proof cannot quietly change what it proves. `lake comparator` checks that `Solution.lean` proves exactly these
statements with no axiom outside `comparator.json`'s list (`.claude/rules/lean.md`, "The comparator"). The example
below is the template's; replace it with the study's own.
-/

/-- **Plain words:** for every natural number `n`, the sum `0 + 1 + ... + n`, doubled, equals `n * (n + 1)`. -/
theorem gauss_doubled (n : ℕ) : 2 * ∑ i ∈ Finset.range (n + 1), i = n * (n + 1) := by
  sorry
