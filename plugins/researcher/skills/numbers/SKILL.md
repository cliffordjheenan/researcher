---
name: numbers
description: How to set a test before running it. Use when writing any test, threshold, statistic or analysis plan, in any language, or when a test fails. Covers the pre-run block, what kind of criterion to choose, confirmatory versus exploratory work, and what to do when a test fires.
---

# Numbers

A threshold means nothing if the scale of what it bounds was never worked out. Ten
criteria once failed in one day for the same reason, each one satisfied in form, so
this is written beside the test, before the run, where a blank is visible.

## The pre-run block

In the test's docstring:

```
PRE-RUN BLOCK
  quantity:    what the threshold bounds, exactly
  noise:       an expression in the parameters, not a number; sampling error for a
               statistic, roundoff and truncation for a computation
  inputs:      every constant and file used, with its precision or its version
  independent: for a cross-check, in what respect the two sides really differ
  external:    the width of any published value compared against
  null:        what it gives with the effect absent
  null power:  the null's size against the signal's
  inference:   what failing would establish
```

Why each exists:

- **noise.** If it contains a parameter the test varies, so does the threshold.
- **inputs.** An input less precise than the intended output is the real limit.
- **independent.** A check is independent only where its two sides differ. A closed
  form checked against an integral of the same derivation can agree closely while
  the derivation is wrong.
- **external.** A published interval licenses agreement to its own width, no finer.
- **null.** Where it is zero the criterion is one-sided. A threshold at the noise
  level gives failures that look exactly like real ones. Ask it of the check too: an
  answer fixed by the window, sample or matching passes while measuring nothing.
- **null power.** If the null comes out comparable to the signal, no absolute
  criterion is admissible.

## Choosing a criterion

Prefer one that needs no magnitude, in this order:

1. An exact value fixed by derivation: 0, 1, an integer, a closed form, a sign.
2. A rate: how the residual changes under a change of parameter. Second-order error
   gives a ratio of 4 when the step halves; a wrong prediction gives 1.
3. A quantity measured in an earlier logged run.

An absolute threshold needs that exact quantity's scale measured in a prior run,
cited from `runs/`. When the scale is unknown, the first run asserts nothing: it is
labelled a scale measurement, and the test is written against its output.

## Confirmatory and exploratory

Say which each analysis is, before the data is seen. For confirmatory work write the
plan down first: the hypotheses, the sample and exclusions, the exact analysis. Where
people's behaviour is studied, register it publicly (the Center for Open Science's
preregistration requires at least one confirmatory test, all preregistered analyses
reported, and later changes labelled as exploratory). It fits poorly for some
qualitative and field work; there, say what was decided when.

Exploratory work is welcome and is labelled as such. Report every analysis tried,
not the one that worked. Do not report p-values as if the analysis were planned when
it was not. "Significant" is used only in the statistical sense, with the analysis
behind it.

## When a test fires

Audit the criterion first, in writing. It may be corrected once, and only if it was
ill-formed: wrong scale, wrong quantity, contradicted exact value, invalid inference.
Both versions stay on record. A threshold is never loosened after seeing the result;
the remedy for too large an error is a better method. A second failure on the same
quantity is a result about the method.

A test that prints "confirmed" reached a line of code. The result is what it measured
against the criterion. Code emits numbers, not verdicts.

## Recording a run

Every `cargo` and `lake` run in the shell is logged whole in `runs/` by the researcher plugin's run logger: the
command, everything it printed, and how it ended. A result whose run is not in the log is `open`. Do not pipe a run
through `head`, `tail` or `grep`: what the pipe drops never reaches the log, and the entry is marked truncated.
A run that may outlast the 10-minute foreground limit goes to the background with `2>&1 | tee runs/<date>-<label>.out`;
that file is its record.

## Languages

A project starts with no research language installed. Install one only when the work calls for it: say which and why, and get the user's agreement first, since an install takes time and space on their machine. Prefer what is already installed if it suits the claim.

Before installing, check the machine (`uname -m`, the OS version) and look up the maker's current install page. Use a prebuilt installer. A package manager can fall back to compiling from source without warning, and that can take hours: Homebrew no longer supports Intel Macs, and `brew install r` there began compiling GCC (seen 2026-11-02). Say how big and how long it will be. Run a long install where the user can see its progress, and if a build starts, stop and offer a prebuilt route. On that same Mac, conda-forge's prebuilt R and Julia (a 457 MB download, through micromamba, in a folder of their own) installed in minutes, and the example's tests ran on them.

Use what suits the claim and what the field reads. A starting guess, to check against
the project: Python or R for data and statistics, Rust where runs are heavy or
precision matters, Lean for proofs. Double precision is a choice to justify against
the quantity, not a default. Pin versions (`Cargo.lock`, `requirements.txt`,
`renv.lock`) so a run can be repeated.

For any number from a spectrum, transform or peak-finding, tell the user the
`spectral-statistics` skill exists in Researcher's `extra-skills/` and should
be added to this project before the number is computed.
