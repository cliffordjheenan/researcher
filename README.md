# Researcher

A research tool for Claude Code, built to find new results. Install one plugin, start a study, and Claude aims at an
open problem worth solving, generates many routes to it, screens them cheaply, goes deep on the ones that survive, and
sends bold claims through Lean. Every result then passes a strict gate before it is claimed: every claim checked against a derivation written out, a run whose output was read, or a proof; every
outside value located; every result attacked before it is filed. When a study needs numbers or proofs, it gets a Rust
workspace and a Lean 4 project with Mathlib. When a study does not, it never touches them.

Read `plugins/researcher/template/ADVISORY.md` before relying on anything produced with it. The discipline raises the
floor on honesty; it does not, and cannot, make the output true.

## Get it

1. **Download.** On this repository's page on GitHub: **Code**, then **Download ZIP**. Unzip it and keep the folder
   where it will stay, for example in your home folder as `~/researcher-main`.

2. **Install the plugin.** In a terminal, in an empty folder for the study (or a folder to hold studies):

       claude plugin marketplace add ~/researcher-main
       claude plugin install researcher@researcher --scope project

   (Use the path where you kept the folder.) The install may say an option is not set: it is an optional list of
   email addresses to keep private, besides your git address, which is kept private already. Set it in Claude Code
   with `/plugin configure researcher@researcher` if you want to.

3. **The app, if you want it** (optional): a window with the study's files on one side and Claude Code on the
   other. It needs Node.js and Rust (rustup.rs). Build it once:

       cd ~/researcher-main/app
       npm install
       npm run tauri build

   The app is then in `app/src-tauri/target/release/bundle/macos/`. Move `Researcher.app` to Applications.

4. **A website for your studies, if you want one** (optional): `site/`, the studies pages of
   [cliffordjh.com/researcher](https://www.cliffordjh.com/researcher), made to be your own. Each published study's
   question, papers, claims and files, read from its GitHub release. `site/README.md` says how to set it up.

## Start a study

Start Claude Code in the folder from step 2 and run `/researcher:init`. It asks what the study is about, where it goes and whether it
will compute, and makes the study. Each study's `.claude/settings.json` switches the plugin on for that study, so its
rules load in studies and nowhere else; installing it without `--scope project` would load them in every project. Open
later sessions in the study's folder: its handoff and last journal entry load at the start.

Needs: Claude Code and Node.js. A study that computes also needs Rust (rustup.rs) and Lean (elan, from
lean-lang.org); the first Lean build fetches Mathlib, several gigabytes. A paper's PDF needs `tectonic`, or a LaTeX
or Typst install.

## What a study works by

- **The search** (the `discover` skill and the leads board, `leads.md`, read at every session start): a target chosen
  from what the field names as open, at least ten routes per target, cheap screens with their signal written first,
  deep leads with a budget and a kill criterion, the target reduced to one missing statement, a route closed only by a
  refuted statement, and the goal raised once it is reached. The method follows Anthropic's math-proof plugin.
- **Rules, loaded at every session start**: honesty (no claim without output, a written derivation, a located source,
  or the label `[CONJECTURE]`; reserved words for checked work; surprise treated as a bug report; frame-lock), the two
  checks before any construction (its closed-form invariant, then the known data), six steps for any inquiry with or
  without numbers, and conduct. Plus five rules a study carries, loaded only when their files are touched: falsifier,
  code, lean, paper, ideas.
- **Three layers, built bottom up**: the machine layer (Lean, code and its docstrings, run logs), the precise-words
  layer (`claims.md`, the documentation), and the human framing (the paper), written last. A proved or computed claim
  counts only once the user has read its statement in plain words and accepted it.
- **Lean papers**: derivations live in the tests' docstrings and each Lean statement's description; the paper points to
  the code and runs behind each claim at a fixed commit, rather than restating them.
- **Safety catches** (hooks): no deleting commands; a numerical threshold refused until its falsifier is written; every
  `cargo` and `lake` run logged whole; no emoji in files; the user's email address and home folder kept out of
  outside requests; one session at a time, except a siege run of Anthropic's math-proof plugin, whose judge and
  workers are the only sub-agents a study allows, and only while you have switched siege on in the study's
  `.claude/siege` (it ships `off`; `! echo on > .claude/siege` in the study's terminal, for one siege).

## Skills

| Skill | Use |
|---|---|
| `init` | start a study |
| `discover` | the search for a new result: target, routes, screens, deep leads, the leads board |
| `ideas`, `sources`, `study`, `people` | file an idea; find, read and cite sources; learn a subject; research involving people |
| `claims` | keep the claims register: each claim's status, what it rests on, the user's acceptance |
| `attack` | attack a result before it is filed |
| `numbers` | a computation with its falsifier set before it runs |
| `proofs` | an argument written out, and a step pinned in Lean |
| `literature` | the draft-time pass: provenance, where the result and published ones part, attribution, novelty |
| `references` | every reference resolved against its DOI or arXiv record before a draft leaves |
| `publish` | the paper: structure, figures, the tool and computational resource disclosure |
| `models` | an interactive model or data view, one page shown in Researcher's window |
| `outlet` | a writing skill for one publication, made from its own author guidelines |
| `macmillan` | a paper set as an 1870s Macmillan mathematical book, after W. K. Clifford's *Elements of Dynamic* |
| `session-close` | file the journal entry and rewrite the handoff |

## Sources it is built on

The discipline was first written for theoretical physics research with Claude Code in 2026 and rewritten for any
field. It follows the Leiden Declaration on Artificial Intelligence and Mathematics (June 2026, arXiv 2609.35334) on
disclosure, attribution and responsibility, and takes its Lean standard from how the 2026 machine-checked proofs were
checked: no `sorry`, the axioms printed, the statement compared, the person accepting the statement.

`llms.txt` indexes this repository for any model or agent.

## Licence

MIT, `LICENSE`.
