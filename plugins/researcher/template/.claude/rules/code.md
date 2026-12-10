---
paths:
  - "compute/**"
---

# Code

Rust for everything computed, in the cargo workspace at `compute/`; Lean for the algebra a result rests on, in
`compute/lean/` (its own rule: `lean.md`). Figures, 2D or 3D, are files a run writes -- an image or a file a viewer
opens -- never an application. The claim sets scale, depth, runtime and precision; convenience does not.

## Names

Every crate, module, type, function, constant and test is named with the field's textbook terms
(`.claude/rules/` and the plugin's core rules, "The textbook's term, everywhere"): `double_cone`, not a coined word;
`mode_function_phase`, not a private nickname for it. A test's name states what it checks in those terms. When code
comes in from earlier work, its names are translated and the map is kept in `compute/NAMES.md`, old name to new, with
the textbook source of each new term where it is not obvious.

## Comments are for the reader

A study's code is published with its papers, so its comments and
docstrings are written for the person reading the published study:
what the code computes, its equations and the paper they come from,
the criteria a test declared before it ran, its outcome and the run
log that holds it, and why a choice was made where the code cannot
show it. A fact about the work that a reader can use is said in
those terms -- "an independent implementation of the model of
`papers/<name>`; it shares no code with `<crate>`, so agreement
between them is a check on both" -- not as history.

The history of the work stays out of the code: session dates and
"written anew on", phase and step numbers, pointers to `handoff.md`,
`journals/`, `ideas/` or any file that is not published, whose
decision something was, and the user's words. Those belong in the
journals and the handoff. A comment points only to files that are
published with the study: its papers, its code, its runs, its
claims, its referee checks. Not to notes, hypotheses, plans,
sketches, a source's notes, a search record, or a test or crate
that has been moved out of the study; when a file is moved out,
every pointer to it is reworded or the file is brought back.

## Running

The agent runs the tests itself, so the plugin's run logger
records them: it appends every `cargo`, `lake`, `pytest` and
similar invocation, with its output, to `runs/`. Each run is
timed first as the core rules' "Runs" says. A test with a time
budget checks it inside its innermost loop, not between cases:
a budget read only between steps lets one slow case run on past
it. A run started in the background is marked so in the log,
without its output; run it again in the foreground to make the
record a result can cite.

    cargo test --release -- --nocapture

A result whose run is not in the log is `open`. Three ways a
run escapes the log, each kept for scratch work only:

- A command the user starts with `!` in the terminal: it runs
  outside the agent's tools, so nothing records it. When the
  user wants a run, the agent runs it.
- A script run directly (`python3 check.py`, `node x.mjs`): the
  logger does not take these, so a check a claim rests on is a
  test, under `compute/` and run by its test runner (cargo,
  `pytest`, `lake`), not a loose script.
- Output past about 30,000 characters: Claude Code passes the
  logger no more than that, and the entry is stamped `CUT`. A
  test that would print more writes its rows to a file in
  `data/derived/` and prints a summary and the file's checksum.

Cargo invocations are not piped through `head`, `tail`, `grep`,
or anything else that drops output -- what the pipeline discards
never reaches the log, and the entry then claims to be a run
while being a fragment. Narrow the output when reading the log,
not when producing it. The hook stamps `TRUNCATED` on a piped
entry, and a `TRUNCATED` entry does not support a `pass`.

A run that may outlast Claude Code's foreground limit (10 minutes) is started in the background with its whole
output teed into a file under `runs/`: `... 2>&1 | tee runs/<date>-<label>.out`. The logger's entry then names that
file, and the file is the run's record once the run has ended. A background run without one leaves no output in
the log, and nothing is cited from it.

## What a test is

A test states its falsifier before it runs, in the docstring,
with the threshold, the reason for that threshold, and the filled
pre-run block. Load-bearing math lives in the test docstring: the
code is the derivation, and there is no separate derivation
document.

Sweeps run to convergence, not to the first confirming case.
Logs keep the full state, not summary statistics -- a later
regime-shift check needs the raw series.

Arbitrary precision where the question is analytic. Double
precision is a choice justified against the quantity being
computed, stated beside the result.

## Null test

Every test that claims to measure an effect is run once with the
effect removed -- coupling set to zero, term dropped, driver off.
If it still passes, it measures nothing and the result it
produced is void. The null run goes in the log next to the live
one, and its magnitude is reported beside the signal's.

## Known limits

Where a construction claims to contain established physics,
recovering it in its confirmed limit is part of the code, not an
afterthought. It says the machinery is wired correctly. It
justifies nothing beyond that limit.
