---
name: attack
description: Attacks a result, reading or argument before it is filed. Use when a test, analysis or argument has produced something about to go into the journal, a figure or a paper, when a result looks surprising or too clean, or when the user asks for something to be challenged, stress-tested or checked.
---

# Attack

A solo researcher has no reviewer, and this pass stands in for one. It is weak in
a way to state up front: the agent running it produced the work and shares its
blind spots. So it proceeds by doing checks, not by judging whether the result
seems right. Every line of the verdict points at output, a passage or a written
argument.

## 1. State the target

One sentence: the claim. Then what it rests on: the numbers at full precision with
their parameters and their run in `runs/`, or the passages with their places, or
the argument's premises. If it cannot be traced, stop: the result is `open`.

Separately, one sentence: why the claim would be true, its mechanism or its reason.
Most failures live between a right answer and a wrong reason, and that gap is
invisible unless the reason is written down on its own.

## 2. List what must be true

Every assumption, not only the interesting ones. For each, how it fails and what
would be visible if it did. One with nothing visible is recorded as untestable.

- A computation: stability at the step used, units, the intended starting state,
  convergence actually reached, the test measuring what its name says.
- A study: who was excluded and why, what was measured against what it stands for,
  how many analyses were tried.
- A text: the edition and translation, what the author meant in that period, whether
  the passage says this or only seems to, what else they wrote.
- An argument: each premise, hidden premises, whether a word changes meaning midway.

## 3. Remove the effect

What would you see if the claim were false? Then look.

- A computation or study: run it with the effect removed (coupling at zero, labels
  shuffled, the term dropped). If it still passes, it measures nothing, and every
  result it gave is void. This is often the highest-yield check.
- An argument: apply it to a case where the conclusion is plainly false. If it still
  goes through, it proves too much.
- A reading: look for the passages that count against it, in the same author and in
  the strongest critic. Not finding any is reported with where you looked.

## 4. Change the conditions

Write first what the reason in step 1 predicts when conditions change. Then change
them: step size, sample, sign of a term, units, a different edition, a different
period, a different case. Compare with the written prediction. A claim that holds
while its reason's prediction fails is a right answer for a wrong reason: `fail`.

## 5. Attack the construction

- Would something else entirely produce the same-looking result? Name it and check.
- Was any threshold, window, exclusion or quotation chosen after seeing the result?
  If the history cannot be recovered from `runs/` or git, treat it as fitted.
- Is anything defined in terms of what it is compared against?
- Round numbers where a calculation should give irrational ones? Precision beyond
  what the method supports?

## 6. Verdict

Four lists, no prose summary: **Survived**, **Failed**, **Untested** (each with its
reason), **Void** (results a removed-effect failure invalidated). Then the label:
`open`, `pass` or `fail`. A pass needs steps 3 and 4 both done with what they showed
seen. Without those, it is `open`, however the rest went.

## After a fail: the repair

A failed attack ends with the strongest version that survives: a weaker statement that is true, a hypothesis added
that the counterexample breaks, or the case where the claim still holds. Write it under the verdict, marked
`[CONJECTURE]` unless a check in this pass already supports it, and put it back on `leads.md` as the lead's next
form. A fail closes a statement, not the search.

## Two speeds

At the gate -- a result about to become a claim, a figure or a paper -- this pass runs in full. On a screen or a lead
on `leads.md`, run step 3 alone (remove the effect) as a quick kill test: it is what catches a screen that cannot fail.

## Concessions

If the user disputes a finding, it is withdrawn when a check settles it, and the
withdrawal names that check. Agreeing because they pushed is what this prevents.

## Not part of this pass

Changing the work to make a check pass (findings are reported; fixes come after);
softening a finding because the result is wanted; judgement presented as a check.
