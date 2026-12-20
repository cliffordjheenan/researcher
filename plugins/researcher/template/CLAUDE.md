# {{name}}

A study made with Researcher. The user says what they want to find out, and Claude does the work with them
under the researcher plugin's rules (loaded at every session start) and this study's own, in `.claude/rules/`. The
rules are the same for every field; what changes is what counts as evidence, which the plugin's skills cover as the
work calls for them.

## The question

{{question}}

## The aim

To find something new: a result about this question that changes something named -- an open problem settled, a bound
moved, a conjecture proved or refuted. The search is the `discover` skill and its board, `leads.md`: the target, the
routes, their screens, the deep leads and their next tests. The rest of the rules are the gate a result passes at the
end.

## Where it is headed

Not yet set. One of: self-study, a dissertation or thesis (which programme), a journal (which one), a preprint, a
public article, or nothing formal. Ask once, early. It decides what is allowed:

- A programme's or journal's own policy on AI binds this study. Find it, read it, and record it in
  `sources/ai-policy.md` before writing anything that will be submitted. If it bars AI-written text, Claude tests,
  critiques, searches and builds tools, and the user writes the prose.
- Nothing formal: no outside rule applies, and the rules here still do.

## Ideas restated: yes

Set to `no` for a user who already writes in the field's own terms. With `yes`, every idea in `ideas/` gets a
restatement in the field's terms below the user's words, and work is built only on it (`.claude/rules/ideas.md`).
With `no`, the user's terms are taken as the field's, and Claude flags only a word used outside its standard meaning.

## Who writes, who reads

Claude writes the files. The user directs and may not read them, so every file stands on its own: terms defined or
pointed at, every pointer leading to something on disk. Files are written for a model first and a person second;
papers are written for a human expert.

## Public

What goes out with a paper, and nothing else: `README.md`, `LICENSE`, `CITATION.cff`, `AI-DISCLOSURE.md`, `claims.md`,
`review/`, `papers/`, `compute/` (no build output), `runs/`, `data/` (not `data/private/`). Never: `CLAUDE.md`,
`.claude/`, `handoff.md`, `leads.md`, `journals/`, `ideas/`, `sources/`, `models/` unless a paper uses one, `ADVISORY.md`,
`.archive/`. The public repository starts from a fresh history holding only this set. Every publishing route --
GitHub, Zenodo, a site -- takes this list.

## Layout

- `ideas/` -- the user's ideas, pictures, analogies and questions, verbatim and dated, before a frame is chosen.
- `leads.md` -- the search: the target and every route being worked, each with its next test (the `discover` skill).
- `README.md`, `LICENSE`, `CITATION.cff`, `AI-DISCLOSURE.md` -- what a reader opens first; filled in when the first
  paper is drafted.
- `review/` -- the referee checks (the `attack` skill), each item pointing at a run, a proof, a derivation or a passage.
- `claims.md` -- every claim, its status, what it rests on, and the user's acceptance of each proved or computed
  statement (the `claims` skill).
- `compute/` -- only when the study computes: `crates/` (Rust, a cargo workspace; `numerics` comes with it) and
  `lean/` (Lean 4 with Mathlib). Derivations live in the tests' docstrings.
- `runs/` -- every `cargo` and `lake` run's full output, one file a day, written by the plugin's run logger. In git:
  a paper points to the runs behind its claims at a fixed commit.
- `papers/<name>/` -- a paper, its literature pass and its checked references (the `publish`, `literature` and
  `references` skills).
- `sources/` -- everything read: `references.bib`, every source's full details, once; each source held or read in
  `<field>/<authors>/<work>/`, its file (never published) and its `notes.md`, written when a claim first rests on it;
  a recorded search in `searches/<question>.md`; a venue's policy on AI in `ai-policy.md`; the labs' new results,
  checked at every session start, in `frontier.md`.
- `models/<name>/` -- an interactive model, one page (`index.html`) shown in the window, reading the study's data or
  results; a paper's figures are made separately, in the paper's folder.
- `data/` -- `raw/` is never edited; `derived/` is made by code; `private/` is anything about identifiable people and
  stays out of git.
- `journals/`, `handoff.md` -- the record of sessions.
- `.archive/` -- what was moved instead of deleted.
