---
paths:
  - "compute/lean/**"
---

# Lean

Binds every Lean file: how a statement is written, what "proved" means here, and what is checked before a claim's
status in `claims.md` becomes `proved`. Lean pins the algebra a result rests on; it does not decide what the result
means.

Sources for what follows (read 2026-11-26): Andrew Sutherland's verification page for the Riemann hypothesis proof,
math.mit.edu/~drew/grh/ (full text); Anthropic, "Formalizing Fermat's Last Theorem", anthropic.com/research/
formalizing-fermats-last-theorem (full text). The comparator's behaviour is from its README as summarised, not read
in full: github.com/leanprover/comparator -- read before a study relies on a detail of it.

## A statement

- **Its docstring says it in plain words** first: what it claims, every hypothesis named, where the statement comes
  from (a paper with its locator, a Mathlib definition, the study's own `claims.md` id). The plain words are what the
  user reads and accepts.
- **Hypotheses are written explicitly.** A hypothesis left implicit lets a proof go through a degenerate case the
  user never meant (the Academy for the Mathematical Sciences' report, October 2026, as summarised).
- **Mathlib's own definitions are used** where they exist, rather than the study's re-definition of the same object,
  so the statement can be compared against an established one.
- **Statements live apart from their proofs** in a large development: a file of statements, files of proofs. The
  first attempts at Fermat in Lean failed when agents "quickly lost track of the project's state"; what worked kept a
  graph of statements, each with a natural-language description, separate from the proofs. In a study, that graph is
  `claims.md`.

## What "proved" means here

A claim's status becomes `proved` only when all of these are in the run log:

1. **It compiles with no `sorry`**: `lake build` run and logged in `runs/`, zero errors.
2. **Its axioms are printed**: `#print axioms <name>` for every theorem the claim rests on, and the list is only
   Lean's three standard axioms -- `propext`, `Classical.choice`, `Quot.sound` -- unless the claim names any other
   and says why.
3. **Its statement is compared**, where a fixed reference statement exists (Mathlib's statement of the result, or a
   challenge file the user accepted before the proof was written): the comparator run and logged, reporting the
   solution proves that statement and uses no more axioms than permitted.
4. **The user has accepted the statement**, in its plain words, as the one meant -- recorded in `claims.md` with the
   date. A machine-checked proof of the wrong statement is a proof of the wrong thing: the Navier-Stokes dispute of
   2026 turned on whether a Lean statement said what the problem asks.
5. **Its statement has been checked blind**, as in "The statement check" below, and the check is filed in `review/`.
6. **The versions are recorded** in the claim's entry: the Lean toolchain, the Mathlib tag and commit, and the
   `#print axioms` output verbatim.

For a result the study intends to publish as new, it is also replayed by an independent checker (the kernels
Sutherland's page lists: leanchecker, nanoda, lean4lean), and the replay is logged. A kernel bug once let a
"sorry-free" disproof through (the Academy's report, as summarised): one checker is not enough for a claim that
matters.

## The statement check

The prover's own reading of its statement is the reading least likely to catch a dropped hypothesis, so someone
other than the session that wrote the Lean checks it. Learned in classical-period-finding, 2026-11-29 (its
`review/statement-check-2026-11-29.md`): the first check found a claim's words leaving out three conditions the Lean
needs, and a sentence of the claim with no Lean statement at all.

- **The checker's copy.** The statements and the definitions they use, with every docstring, comment and claim id
  removed, in a folder of their own outside the study, so that a session opened there loads none of the study's
  instructions: `cargo run -p lean_kit -- blind --lean compute/lean --out <folder> --files <definition files>
  Challenge.lean --words <the claim's words> --link-packages` (`compute/crates/lean_kit`). Compile it there before
  the checker starts. The plain-words docstrings above paraphrase the claim; a checker who reads them is not blind
  (that first check read them).
- **The checker.** A person, or a fresh Claude session that has not seen `claims.md`, `ideas/`, `review/`, the
  handoff or the journal. A second Claude session shares the prover's model: `claims.md` and any paper say which kind
  of check it was.
- **Phase 1, readings.** The checker reads only the copy and Mathlib's definitions it uses, and writes, for each
  statement, its own plain-English reading: every hypothesis and quantifier, the edge cases (zero, one, small or even
  values, empty sets), and anything vacuous, too weak or too strong. Saved before phase 2 starts.
- **Phase 2, comparison.** The checker is given the claim's accepted words, and nothing else of its entry, and lists
  every condition one states and the other leaves out, and anything the words claim that the Lean does not prove.
  Appended without changing phase 1.
- **The outcome.** Each mismatch is fixed in the Lean or in the words, and changed words are accepted again. What
  stays prose (for example, a definition Mathlib does not have) is named in the claim's entry.

## Public replay

A result the study publishes as machine-checked ships with a folder anyone can rebuild, on the model of the public
replays of the claimed 2026 Lean proof of the Riemann hypothesis, not yet refereed (github.com/Riemann-at-home/riemann-at-home and the status
dashboard github.com/nasqret/riemann-rev, read 2026-11-29): volunteers rebuild from pinned versions, named people
replay the proof through independent kernels, and a table records who has checked what, including what nobody has
checked yet ("a mathematician's reading of the argument").

- **The folder:** `cargo run -p lean_kit -- replay --lean compute/lean --out <folder>`. It copies the Lean project as
  published (no `.lake/`), writes `Axioms.lean` (a `#print axioms` for every theorem `comparator.json` names),
  `SHA256SUMS` over every file, a README of the replay steps, and `CHECKS.md`.
- **`CHECKS.md`** is kept true: one row per check actually run, by whom, when, with its result and where its output
  is; and a "By nobody yet" list that keeps at least "a person's reading of the argument" until someone has done it.
- **A rebuild settles the proofs only.** That the statements say what the claims say is the statement check; that
  the mathematics is understood is the paper. The README and the paper say so.

## Outside results

A result from outside the study that has not been through peer review or an independent check enters only as a
hypothesis:

- in `claims.md`, as "if X holds, then ...", with X's source and status looked up and dated;
- in Lean, as an explicit hypothesis `(hX : X)`, stated in the study's own Lean and checked like any statement;
- never as an `axiom` declaration, and never by importing a development that declares axioms, so `#print axioms`
  stays standard. A published development that does declare axioms says so in its README (for example,
  github.com/AxiomMath/erh-totally-real, read 2026-11-29: "The proof is conditional on three published theorems,
  which enter as axioms").

## The comparator

The template's example -- `gauss_doubled` in `Challenge.lean` and `Solution.lean`, and `Study/Example.lean` -- is
replaced by the study's own statements in the step that writes the first of them, and its import and `comparator.json`
entry with it. A study that does not use the comparator moves `Challenge.lean`, `Solution.lean` and `comparator.json`
out and drops their `lean_lib` entries from `lakefile.toml`, so no example is left for a reader to find.

Lean's build tool carries it: `lake comparator` (Lean v4.36.0; its `--help`, read 2026-11-26). The study writes the
challenge before the proof -- `compute/lean/Challenge.lean`, the accepted statement with `sorry` for its proof -- and
`comparator.json` naming the challenge and solution modules, the theorems, and the permitted axioms (stated, never
defaulted: "it is what the verdict means"). It "establishes that every named theorem in the solution proves the same
statement as the challenge, uses no axiom outside the permitted list, and is accepted by the kernel". `--paranoid`
also runs the external checkers bundled with Lean: leanchecker-paranoid, lean4lean, nanoda, con-leche, con-ron.

It builds the proof inside a `bwrap` sandbox so the code being judged cannot tamper with the judge, and `bwrap` needs
Linux. On a Mac it runs only with `--inadvisably-no-sandbox` (tried 2026-11-26 on the template's example: "Lean default
kernel accepts the solution", "Your solution is okay!"). So:

- **Working checks**, on the study's own code: on a Mac, unsandboxed, recorded as such in `claims.md` ("comparator,
  unsandboxed").
- **A result to publish**: the sandboxed run, on Linux -- a Linux machine, or a GitHub Actions run on an Ubuntu runner
  with bubblewrap installed -- with `--paranoid`, its log kept with the study's runs. A result is not called machine-
  checked in a paper on an unsandboxed run alone.

## Versions

The Lean toolchain and Mathlib are pinned in `compute/lean/lean-toolchain` and `lake-manifest.json`, and the versions
are written in the paper's tool disclosure. A study does not bump them mid-result; a bump is its own step, rebuilt and
logged. The template pins Lean and Mathlib v4.36.0 (the newest release tags, read from both repositories 2026-11-26);
built and checked that day: `lake exe cache get`, `lake build`, the example's axioms printed as the three standard ones.

## Plain files, not modules

A study's Lean files are plain files. Since Lean's module system, building with Mathlib warns that it "is designed for
use with the module system; consider adding `module` to the start of this file". The warning is advice, not an error.
In a module, names are private unless declared public and every import must itself be a module (the Lean Language
Reference, v4.36.0, "Source Files and Modules", lean-lang.org/doc/reference/4.36.0/Source-Files-and-Modules/). That
speeds rebuilds in a large library and adds visibility rules a study does not need; a study that grows large may move
to it, as its own step, with that page read first.

## What Lean does not settle

- That the statement is the one meant: the blind statement check and the user's acceptance do that.
- That the result is new: the `literature` skill does that, at draft time.
- That anyone can understand it: the paper does that. "A formalized proof should not replace a human-understandable
  exposition" (Anthropic, Fermat).

## Small enough to read

A Lean statement and its proof are kept as short as they can be while still being checked: Mathlib's lemmas used
where they exist, no brute-force case splits where an argument exists, each proof's line count reported with the
result. A proof that only a kernel can follow is evidence for the kernel, not for a reader; the paper states which
steps a reader can check by hand.

