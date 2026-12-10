---
name: discover
description: The search for a new result -- aim at an open problem worth solving, generate many routes, screen them cheaply, go deep on the survivors, and send bold claims through Lean. Use when a study starts work on its question, when the user asks to solve, crack, find, prove, break through or "directly attack" something, when a line of work stalls or a route closes, and at every session start that has no other task (the leads board names the next test).
---

# Discover

A study exists to find something new. Every other rule is the gate a result passes at the end; this skill is the
search that feeds the gate. A study that only closes routes carefully has done half its work: a closed route is a
result, and it is also the input to the next route.

The search runs boldly because the gate is strict. Ideas cost nothing to generate and little to screen; only what
survives screening pays for full rigour.

## The leads board: `leads.md`

`leads.md`, at the study's root, holds every route the study is working: one section per lead, in this shape.

```
## L<n> -- <the route in one line>
- Target: <the open problem it attacks, with who named it>
- Sharpest form: <the strongest version of the claim this route would give>
- Status: generated | screening | deep | parked | closed | claimed (C<n>)
- Best evidence so far: <a run in runs/, a derivation, a passage; or none yet>
- Next test: <what, its signal written before it runs, its expected time>
- Budget: <what this lead may spend before review; what it has spent>
- Kill criterion: <the written result that would close it, set before deep work>
- Chain: <for a deep lead: the target from established results plus one missing statement, written in full>
- Closed by: <for a closed lead: the refuted statement and its run or proof, and what a route would need to avoid it>
```

Nothing on the board is a claim, and the board is never published. It is read at every session start with the
handoff, and unless the user names other work, the session's first task is the top lead's next test. The leads are
ordered by expected value: what the result would be worth, times how live the evidence says the route is.

## 1. Aim at something worth finding

- **The author's words first.** Every target, and every change of target, is written down in three parts before
  any search: (1) what the author asked, in their words, verbatim, quoted with the date; (2) the same target as the
  field's experts phrase it, each key term in the sense a named source uses it, with a locator (a paper and its
  section, a survey, a named open problem), a term with no source marked [CONJECTURE] or put in plain words; (3) in
  one line, what that rewrite narrows, widens or adds, or "nothing". When part 3 is not "nothing", show the three
  parts to the author and wait for their yes: a rewrite that drifts is how a study ends up on a peripheral target.
- **A target is an open problem the field has named**: a conjecture by name, an open-problems list in a survey, a
  paper's "we leave open", a bound with a gap between the best known upper and lower values, a record to beat, a
  barrier theorem whose exact hypotheses leave a way around it.
- **The target search** runs when a study picks what to attack, and again when the board runs out of live leads.
  It is recorded in `sources/searches/targets-<date>.md`: what is open near the study's question, who named it and
  where (with locators), what has been tried and how it failed, and what a result would change -- who would use it,
  what it would settle.
- **Pick by value, not by safety.** A target whose answer changes nothing named is peripheral and is not chosen. A
  target that experts have tried and failed is chosen when the study has something they did not: a computation at a
  size never run, a formal checker, a technique from another field, a barrier's hypothesis that does not hold here.
- Write the choice and its reason into the board's first lead and the handoff.

## 2. Generate many routes

- **At least ten routes per target before any is tested.** Each is one line, its sharpest form, and what it predicts
  that a test of an hour or less could see. All are `[CONJECTURE]`.
- **No objections in this phase.** Constraints come in step 3, applied to the strongest form.
- Where routes come from:
  - the same structure in another field, and that field's tools for it;
  - the converse, the dual, the extreme case, the smallest case nobody has computed exactly;
  - each known barrier: its exact hypotheses, and a route that breaks one of them;
  - computation at sizes or precision not run before, looking for a pattern to prove;
  - search spaces a machine can sweep with a mechanical checker: constructions, counterexamples, certificates,
    proofs;
  - the mechanism that closed an earlier route: what a route would need to avoid it;
  - the user's ideas in `ideas/`, extended before they are bounded.
- Put every route on the board as `generated`.

## 3. Screen cheaply

- **Each route gets a screen**: a small, fast test (minutes, an hour at most) with its signal written before it
  runs -- the outcome that would make it a lead: a quantity growing the right way across sizes, a counterexample
  found, a toy case proved, a barrier's hypothesis shown to fail here.
- A screen is a run like any other: logged in `runs/`, its signal declared first, its output read. Its outcome goes
  on the board, not into `claims.md`, and claims nothing.
- A screen that cannot fire is not a screen: say what result would have counted against the route.
- **Many screens, quickly.** Ten routes screened in an afternoon beat one test perfected over a week. A route whose
  screen fires becomes `deep`; one whose screen is null is `parked` with the result, not closed.

## 4. Go deep, and persist

- **A deep lead gets a budget and a kill criterion, both written before the deep work starts.** The budget is in
  hours of runs and sessions. The kill criterion is the specific result that would close it.
- **An obstacle is a sub-problem, not a verdict.** Name it precisely and attack it. A lead closes only when its kill
  criterion fires, and the closing records exactly what killed it and what a surviving route would need.
- **Dead means refuted.** A route is dead only when a precise statement it needs is refuted, and the lead names that
  statement and the run or proof that refuted it. A failed search inside one construction, one obstruction found, or
  a route that reaches only part of the target sets that candidate aside; the route stays open to a new attack, and
  the board says "set aside, not refuted".
- **The chain and the missing statement.** For every deep lead, the board keeps the chain: how the target would
  follow from results already established, plus exactly one statement not yet proved -- written in full, every
  hypothesis it needs stated with it, with a sketch of why it should hold and a line for each attempt already spent
  on it. The attack goes at that one statement: a proof of it, a counterexample to it, or its replacement by a
  strictly simpler statement that still completes the chain.
- **The progress test.** After two rounds of work on a lead, write whether the chain moved: the missing statement
  proved, replaced by a strictly simpler one, or a new result that shortens the chain. Settling more special cases
  while the missing statement stays as hard is not progress. If the chain did not move, the lead is stalled, and the
  response is a different mechanism for the same statement or a different decomposition of the chain, not more
  special cases and not a switch to breadth.
- **"Open" is not a verdict.** A report that a question is open, or beyond the state of the art, is not inherited as
  settled; the next round attacks it directly.
- **Rounds of argument.** The strongest objection is written down -- by the `attack` skill, or by a fresh session that
  has not seen the work. The reply is one of three: a repair, a weaker version that is true, or a closure. Keep the
  strongest version that survives.
- **Closing feeds generating.** The mechanism that killed a lead goes back into step 2 as a constraint any new route
  must avoid, and as a hint where to look.
- When the budget is spent and the lead is still live, the user decides whether to extend it.

## 5. Lean, the filter that lets the search be bold

- The bolder the claim, the more of it goes into Lean (the `proofs` skill). A kernel-checked proof does not depend on
  anyone's judgement of a long argument, which is what lets the search attempt claims a careful researcher would not
  dare to write down.
- Search through proof: many attempts at a lemma or a construction, the kernel discarding the wrong ones. A failed
  attempt costs nothing in the record.
- A machine-checked proof of the wrong statement proves the wrong thing: every Lean statement still gets its blind
  statement check before its proof counts.

## 6. Raise the goal

When a target is reached, ask whether a stronger statement or the general case is now within reach. If it is, that
becomes the new target, with the proved result kept on the board and in `claims.md` as the fallback. If two rounds
on the raised target bring it no nearer, return to the proved result and write it up.

## 7. The gate

A lead leaves the board for `claims.md` only through the full discipline: its evidence, the `attack` skill, the
user's acceptance of the statement, and a referee check by a session that did not produce it. A proof or refutation
of the target itself is checked line by line, as written in full, by two sessions independent of each other and of
the one that wrote it, before the study treats it as settled. A result that would be a
real discovery follows the study's escalation rule if it has one: pause, independent checks, then the notice, every
outside contact the user's. The gate judges results. It never slows the search.

## A session's order

1. Read the board. The top lead's next test is the first task unless the user names another.
2. Run the waiting screens and record each outcome on the board.
3. Advance the top deep lead by one test or one round of argument.
4. When fewer than three leads are live (`generated`, `screening` or `deep`), generate (step 2) before anything
   else.
5. At the session's close, the board is current: every outcome entered, every next test written.

## Write as you go

A long derivation held only in reasoning is lost when a response is cut off. Before any long piece of reasoning,
write the plan and the exact statement being attempted into the lead's notes (`ideas/` or the lead's section on the
board), and write each settled step down as soon as it is settled: a lemma and its proof, a reduction, a dead end and
the refutation that killed it.

## Not this skill

Learning a subject (the `study` skill). Writing a result up (the `publish` skill). Checking a finished result (the
`attack` skill, which this skill calls).

## Where this comes from

Steps 4, 6 and 7 follow the method of Anthropic's math-proof plugin (its `siege` and `solo` skills,
github.com/anthropics/claude-plugins-official, plugins/math-proof, read 2026-11-30): the chain and its one missing
statement, dead only by refutation, the progress test, the raised goal, two independent checks of a complete proof,
and writing as you go.

## Siege

When a deep lead's chain comes down to one hard mathematical statement, put it under siege: `/math-proof:siege`
(Anthropic's math-proof plugin, installed with the user's go), with the missing statement written in full as the
problem, every hypothesis stated, in a file under the lead's notes. Its judge and workers are the only sub-agents a
study runs; the plugin's hook lets them through and refuses all others. `/math-proof:solo` is the single-session form,
for a statement worth an attempt but not a siege.

- **Say the cost first.** A siege runs for hours and dozens of sub-agent runs, over a hundred if all its rounds run,
  and uses the same usage limits as the session. Tell the user the expected size and wait for their go before
  starting one.
- **The switch is the user's.** Siege's agents are let through only while the study's `.claude/siege` file says `on`;
  it ships saying `off`, and a missing file is off. With their go, the user switches it on in the study's terminal:
  `! echo on > .claude/siege`. Never write `on` there yourself. When the siege ends or stops, write `off` back and
  say so.
- **Run it in its own folder**, `DIR=` under the lead's notes, so its files stay with the lead and out of the public
  set.
- **What comes back is a lead's evidence, not a claim.** Its `proof.md` has a Status section saying what is and is
  not proved; it quotes any cited result from memory. It enters the board as the lead's best evidence, then goes
  through the gate: the statement into Lean where it can go, each citation located, the attack, and two independent
  checks of the complete proof by sessions that did not write it.
