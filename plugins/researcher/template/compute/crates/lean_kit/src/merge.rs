//! Joining a study's Lean files into one self-contained file.
//!
//! The blind folder holds a single `Statements.lean`: the definitions file(s) followed by the challenge, each with
//! its comments removed. The study's own imports between them (`import Study.Defs` in the challenge, say) are dropped,
//! since the definitions are now in the same file; outside imports (`import Mathlib`) are kept once, at the top.

use crate::strip::strip_comments;

/// The files' bodies, comments removed, in the order given, under one deduplicated block of imports. An import whose
/// module's first component is in `local_roots` (the study's own libraries, such as `Study`) is dropped.
pub fn merge(files: &[String], local_roots: &[&str]) -> String {
    let mut imports: Vec<String> = Vec::new();
    let mut bodies: Vec<String> = Vec::new();
    for src in files {
        let stripped = strip_comments(src);
        let mut body = Vec::new();
        for line in stripped.lines() {
            if let Some(module) = line.trim().strip_prefix("import ") {
                let module = module.trim();
                let root = module.split('.').next().unwrap_or(module);
                if !local_roots.contains(&root) && !imports.iter().any(|m| m == module) {
                    imports.push(module.to_string());
                }
            } else {
                body.push(line);
            }
        }
        bodies.push(body.join("\n").trim().to_string());
    }
    let mut out = String::new();
    for m in &imports {
        out.push_str(&format!("import {m}\n"));
    }
    for b in bodies.iter().filter(|b| !b.is_empty()) {
        out.push('\n');
        out.push_str(b);
        out.push('\n');
    }
    out
}

/// How many definitions and how many theorems or lemmas the merged file declares, counted from line starts.
pub fn count_declarations(src: &str) -> (usize, usize) {
    let mut defs = 0;
    let mut theorems = 0;
    for line in src.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let first = words
            .iter()
            .find(|w| !matches!(**w, "noncomputable" | "private" | "protected" | "@[simp]"))
            .copied();
        match first {
            Some("def" | "abbrev" | "structure" | "inductive") => defs += 1,
            Some("theorem" | "lemma") => theorems += 1,
            _ => {}
        }
    }
    (defs, theorems)
}
