//! Writing the blind folder and the replay folder from a study's `compute/lean/` project.
//!
//! - **Blind folder**: `Statements.lean` (the definitions and the challenge, comments removed), the pinned toolchain
//!   and manifest, a `lakefile.toml` requiring the same Mathlib, a README giving the two phases of the statement
//!   check, and the claim's words sealed in `phase-2/words.md`. A checker opened in that folder can read nothing else.
//! - **Replay folder**: the Lean project as published (no `.lake/`, no build output), `Axioms.lean` printing the axioms
//!   of every theorem `comparator.json` names, `SHA256SUMS` over every file, a README of the replay steps, and
//!   `CHECKS.md`, the record of who has checked what.

use crate::merge::{count_declarations, merge};
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Folders and files never copied into the replay folder: Lake's packages and build output, and the blind folder.
const SKIP: &[&str] = &[".lake", "blind", "build", ".DS_Store"];

fn read(path: &Path) -> io::Result<String> {
    fs::read_to_string(path).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))
}

/// The manifest with its root package renamed, so the copy is its own package and does not pose as the study.
fn renamed_manifest(manifest: &str, name: &str) -> io::Result<String> {
    let mut v: serde_json::Value =
        serde_json::from_str(manifest).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    v["name"] = serde_json::Value::String(name.to_string());
    serde_json::to_string_pretty(&v).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// The `[[require]]` blocks of a `lakefile.toml`, verbatim, so the copy pins the same dependencies.
fn require_blocks(lakefile: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in lakefile.lines() {
        let t = line.trim();
        if t.starts_with("[[") || (t.starts_with('[') && !t.starts_with("[[")) {
            inside = t == "[[require]]";
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// What the blind folder needs to be written.
pub struct BlindSpec<'a> {
    pub lean_dir: &'a Path,
    pub out: &'a Path,
    /// Definition files first, then the challenge, relative to `lean_dir`.
    pub files: &'a [PathBuf],
    /// The claim's accepted words (a Markdown file), sealed in `phase-2/`; a placeholder when absent.
    pub words: Option<&'a Path>,
    /// Link `.lake/packages` to the study's, so Mathlib's source is readable without a second download.
    pub link_packages: bool,
}

/// Writes the blind folder. Returns (definitions, statements) counted in `Statements.lean`.
pub fn write_blind(spec: &BlindSpec) -> io::Result<(usize, usize)> {
    let sources = spec.files.iter().map(|f| read(&spec.lean_dir.join(f))).collect::<io::Result<Vec<_>>>()?;
    let statements = merge(&sources, &["Study", "Challenge", "Solution"]);
    let (defs, theorems) = count_declarations(&statements);
    fs::create_dir_all(spec.out.join("phase-2"))?;
    fs::write(spec.out.join("Statements.lean"), &statements)?;
    fs::copy(spec.lean_dir.join("lean-toolchain"), spec.out.join("lean-toolchain"))?;
    let manifest = read(&spec.lean_dir.join("lake-manifest.json"))?;
    fs::write(spec.out.join("lake-manifest.json"), renamed_manifest(&manifest, "check")?)?;
    let requires = require_blocks(&read(&spec.lean_dir.join("lakefile.toml"))?);
    fs::write(
        spec.out.join("lakefile.toml"),
        format!("name = \"check\"\ndefaultTargets = [\"Statements\"]\n\n{requires}\n[[lean_lib]]\nname = \"Statements\"\n"),
    )?;
    let toolchain = read(&spec.lean_dir.join("lean-toolchain"))?.trim().to_string();
    fs::write(spec.out.join("README.md"), blind_readme(defs, theorems, &toolchain))?;
    let words = match spec.words {
        Some(p) => read(p)?,
        None => "The claim's accepted words go here, with what to compare. Write them before the checker starts.\n".into(),
    };
    fs::write(spec.out.join("phase-2").join("words.md"), format!("{PHASE2_HEAD}{words}"))?;
    if spec.link_packages {
        // The link's target is absolute: a relative target would be read from the link's own folder, not from
        // where the command ran, and point nowhere.
        let packages = fs::canonicalize(spec.lean_dir)?.join(".lake").join("packages");
        let link = spec.out.join(".lake").join("packages");
        if packages.exists() && !link.exists() {
            fs::create_dir_all(spec.out.join(".lake"))?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(&packages, &link)?;
        }
    }
    Ok((defs, theorems))
}

const PHASE2_HEAD: &str = "# Phase 2 -- the claim's words\n\nOpen this only after phase 1 is saved in `../check.md`.\n\n";

fn blind_readme(defs: usize, theorems: usize, toolchain: &str) -> String {
    format!(
        "# Statement check

You are checking Lean statements written by someone else. The question is not whether they can be proved: it is
whether they say what a claim says. This folder holds everything you may read for the first phase.

What is here:

- `Statements.lean` -- {defs} definitions and {theorems} statements, with no comments. Proofs may be `sorry`.
  Toolchain `{toolchain}`; Mathlib pinned in `lake-manifest.json`.
- `.lake/packages/mathlib`, when present -- Mathlib's source, for its definitions. Otherwise `lake exe cache get`
  fetches it.
- `phase-2/` -- the claim's words. **Do not open it until phase 1 is written and saved.**

To compile the statements (optional; needs the Lean toolchain, installed with `elan`):

    lake env lean Statements.lean

## Phase 1 -- your own readings

Read `Statements.lean`, and Mathlib's definitions where a statement uses them. Nothing else. For each definition and
statement write:

1. its name;
2. your plain-English reading of exactly what it says: every hypothesis and quantifier, and the edge cases (zero, one,
   small or even values, one quantity smaller than another, empty types);
3. anything surprising, vacuous, too weak or too strong, and any hypothesis that is unused or can never hold.

Write it to `check.md` in this folder under \"Phase 1 -- readings, written before seeing the claim\", with the date and
time and the list of files you read. Then stop: phase 1 is done.

## Phase 2 -- the comparison

Only now open `phase-2/words.md`. Append your comparison to `check.md` under \"Phase 2 -- comparison\", without changing
phase 1.

At the end of `check.md`, say who checked: a person (by role, no name needed) or an AI session (its model), and
whether you had seen the claim or the study before.

If you are an AI session: work only in this folder, edit nothing outside it, and do not search the rest of the disk.
"
    )
}

/// The files under `dir` to publish, relative and sorted, skipping `SKIP`.
fn published_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        for entry in fs::read_dir(dir.join(&rel))? {
            let entry = entry?;
            let name = entry.file_name();
            if SKIP.iter().any(|s| name == *s) {
                continue;
            }
            let path = rel.join(&name);
            if entry.file_type()?.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The SHA-256 of `bytes`, as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes the replay folder. Returns the number of files copied (not counting the files this writes).
pub fn write_replay(lean_dir: &Path, out: &Path) -> io::Result<usize> {
    let files = published_files(lean_dir)?;
    for f in &files {
        let dest = out.join(f);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(lean_dir.join(f), dest)?;
    }
    let comparator: serde_json::Value = serde_json::from_str(&read(&lean_dir.join("comparator.json"))?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let solution = comparator["solution_module"].as_str().unwrap_or("Solution").to_string();
    let names: Vec<String> = comparator["theorem_names"]
        .as_array()
        .map(|a| a.iter().filter_map(|n| n.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let permitted: Vec<String> = comparator["permitted_axioms"]
        .as_array()
        .map(|a| a.iter().filter_map(|n| n.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let mut axioms = format!("import {solution}\n\n");
    for n in &names {
        axioms.push_str(&format!("#print axioms {n}\n"));
    }
    fs::write(out.join("Axioms.lean"), axioms)?;
    let toolchain = read(&lean_dir.join("lean-toolchain"))?.trim().to_string();
    fs::write(out.join("README.md"), replay_readme(&toolchain, names.len(), &permitted))?;
    if !out.join("CHECKS.md").exists() {
        fs::write(out.join("CHECKS.md"), CHECKS)?;
    }
    let mut sums = String::new();
    let mut listed = files.clone();
    listed.push(PathBuf::from("Axioms.lean"));
    listed.sort();
    for f in &listed {
        sums.push_str(&format!("{}  {}\n", sha256_hex(&fs::read(out.join(f))?), f.display()));
    }
    fs::write(out.join("SHA256SUMS"), sums)?;
    Ok(files.len())
}

fn replay_readme(toolchain: &str, theorems: usize, permitted: &[String]) -> String {
    let permitted = permitted.join(", ");
    format!(
        "# Replaying the proofs

This folder is the study's Lean project as published: its statements (`Challenge.lean`), their proofs
(`Solution.lean` and `Study/`), and the pinned versions. Anyone can rebuild it and check it. A rebuild checks the
proofs; it does not check that the statements say what the claims say, which is the statement check, recorded in
`CHECKS.md`, or that the mathematics is understood, which is the paper.

## Steps

1. Check the files: `shasum -a 256 -c SHA256SUMS` (macOS) or `sha256sum -c SHA256SUMS` (Linux). Every line should
   read `OK`.
2. Install Lean's version manager, `elan` (https://github.com/leanprover/elan). This folder pins `{toolchain}`.
3. Fetch Mathlib's prebuilt files: `lake exe cache get`.
4. Build: `lake build`. It should end with \"Build completed successfully\". A line \"declaration uses `sorry`\" means
   a proof is missing.
5. Print the axioms of the {theorems} named theorems: `lake env lean Axioms.lean`. Each should list only {permitted}.
6. Compare the proofs against the statements fixed before them: `lake comparator`, which reads `comparator.json` in
   this folder. It builds the project inside a `bwrap` sandbox, which needs Linux with `bubblewrap` installed; add
   `--paranoid` to replay the proof through Lean's bundled independent checkers as well. On macOS the sandbox is not
   available and the run needs `--inadvisably-no-sandbox`; say so when you report it.

## Reporting a check

Add a row to `CHECKS.md`: what you ran, on what machine, the date, the result, and where your output is kept. Report
what you saw, including a failure.
"
    )
}

const CHECKS: &str = "# Who has checked what

Each row is one check, by whom (a person by role or name, or an AI session by model), when, and with what result.
A rebuild checks the proofs. The statement check compares the statements with the claims' words. Neither replaces a
person reading the argument.

| Check | By | Date | Result | Output |
|---|---|---|---|---|
| `lake build`, no `sorry` | | | | |
| `#print axioms`, standard axioms only | | | | |
| Comparator, unsandboxed (macOS) | | | | |
| Comparator, sandboxed, `--paranoid` (Linux) | | | | |
| Independent kernel replay (for example nanoda, lean4lean) | | | | |
| Blind statement check | | | | |

## By nobody yet

- A person's reading of the argument.
";
