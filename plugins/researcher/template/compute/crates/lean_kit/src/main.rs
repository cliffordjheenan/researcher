//! `lean_kit blind` and `lean_kit replay`: the two folders a study hands to readers of its Lean.
//!
//!     cargo run -p lean_kit -- blind  --lean compute/lean --out <folder> --files Study/Defs.lean Challenge.lean
//!                                     [--words <words.md>] [--link-packages]
//!     cargo run -p lean_kit -- replay --lean compute/lean --out <folder>
//!
//! `--files` lists the definition files first, then the challenge, relative to `--lean`. The blind folder should be
//! written outside the study, so that a checker opened in it loads none of the study's instructions.

use lean_kit::kit::{write_blind, write_replay, BlindSpec};
use std::path::PathBuf;
use std::process::exit;

fn usage() -> ! {
    eprintln!(
        "lean_kit blind --lean <dir> --out <dir> --files <f>... [--words <file>] [--link-packages]\n\
         lean_kit replay --lean <dir> --out <dir>"
    );
    exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let mut lean = None;
    let mut out = None;
    let mut words = None;
    let mut files = Vec::new();
    let mut link = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lean" => { i += 1; lean = args.get(i).map(PathBuf::from); }
            "--out" => { i += 1; out = args.get(i).map(PathBuf::from); }
            "--words" => { i += 1; words = args.get(i).map(PathBuf::from); }
            "--link-packages" => link = true,
            "--files" => {
                while i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    i += 1;
                    files.push(PathBuf::from(&args[i]));
                }
            }
            _ => usage(),
        }
        i += 1;
    }
    let (Some(lean), Some(out)) = (lean, out) else { usage() };
    let result = match cmd.as_str() {
        "blind" => {
            if files.is_empty() {
                usage()
            }
            let spec = BlindSpec { lean_dir: &lean, out: &out, files: &files, words: words.as_deref(), link_packages: link };
            write_blind(&spec).map(|(d, t)| format!("blind folder {}: {d} definitions, {t} statements", out.display()))
        }
        "replay" => write_replay(&lean, &out).map(|n| format!("replay folder {}: {n} files copied", out.display())),
        _ => usage(),
    };
    match result {
        Ok(msg) => println!("{msg}"),
        Err(e) => {
            eprintln!("lean_kit: {e}");
            exit(1)
        }
    }
}
