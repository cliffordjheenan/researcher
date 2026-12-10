import Mathlib

/-!
# An example of the pattern, to replace

How a statement is written in a study (`.claude/rules/lean.md`): its docstring says it in plain words first, with
every hypothesis named and where it comes from; its hypotheses are written explicitly; Mathlib's own definitions are
used; and `#print axioms` shows what it rests on. The `claims` skill records it in `claims.md` once it is `proved`
and the user has accepted the statement.
-/

namespace Study

/-- **Plain words:** for every natural number `n`, the sum `0 + 1 + ... + n`, doubled, equals `n * (n + 1)`.

Hypotheses: none beyond `n` being a natural number. Source: the Gauss sum, stated with Mathlib's
`Finset.range` and `Finset.sum`, doubled so that no division appears. Claims register: the example only. -/
theorem two_mul_sum_range_succ (n : ℕ) :
    2 * ∑ i ∈ Finset.range (n + 1), i = n * (n + 1) := by
  induction n with
  | zero => simp
  | succ k ih =>
    rw [Finset.sum_range_succ, mul_add, ih]
    ring

end Study

-- What the theorem rests on: expected, only Lean's standard axioms (propext, Classical.choice, Quot.sound).
#print axioms Study.two_mul_sum_range_succ
