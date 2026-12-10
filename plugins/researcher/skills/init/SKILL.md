---
name: init
description: Makes a new study from the researcher plugin's template -- its rules, record, sources, claims register and, when it will compute, the Rust and Lean workspace. Use when the user wants to start a study, a research project or an investigation, or when session start says the folder is not set up yet.
---

# Start a study

A study is a folder with its own git history. Making one writes files, so say what will be made and where, and wait
for the user's go.

1. **Ask three things, in one message**, and wait:
   - what the study is about, in a line or two -- written into `CLAUDE.md` and the first idea file, verbatim;
   - its folder name (lowercase, words joined by hyphens), and where it goes -- the current folder if it is empty;
   - whether it will need numbers or proofs. If it will, it gets `compute/` (Rust and Lean); if not, it does not, and
     `compute/` can be added later from the template.

2. **Make it**: `node <plugin>/scripts/new-study.mjs <folder>` (add `--no-compute` when it will not compute). The
   plugin's folder is named at session start ("The plugin's files: ..."). The script refuses a folder that already
   holds anything; if it refuses, say so and ask for another.

3. **Fill in what the template leaves blank**: the study's name and its line in `CLAUDE.md` and `handoff.md`;
   today's date; the user's words as `ideas/<slug>.md`, dated, in the ideas rule's shape.

4. **Its own history**: `git init` in the study, and a first commit, "A study begun: <name>". The commit uses the
   user's own git identity; nothing is pushed.

5. **Say what is there**, in a few lines: where the study is, what each folder is for, and that the next session
   opens there (`cd` into it and start Claude Code) so its handoff and leads board load.

6. **The first work is the search.** The study's first session runs the `discover` skill: the target search (what is
   open near the question, and what a result would be worth), then at least ten routes on `leads.md`, then their
   screens. Say so in the handoff's next step.

Nothing is installed by this step. When the study first computes, the `numbers` skill sets up Rust and the `proofs`
skill sets up Lean, each with the user's go, since an install takes time and space.
