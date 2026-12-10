import Mathlib
import Study.Example

/-!
# The solution: each challenge statement, proved

Same names and statements as `Challenge.lean`, each proved from the study's library in `Study/`.
-/

theorem gauss_doubled (n : ℕ) : 2 * ∑ i ∈ Finset.range (n + 1), i = n * (n + 1) :=
  Study.two_mul_sum_range_succ n
