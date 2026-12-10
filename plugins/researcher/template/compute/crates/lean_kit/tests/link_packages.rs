//! Checks that `--link-packages` links the blind folder to the study's Mathlib when the Lean folder is given as a
//! relative path.
//!
//! Criterion, declared before the run: after `write_blind` with a relative `lean_dir`, the folder's
//! `.lake/packages` resolves to the study's `.lake/packages` (a file placed there is readable through the link).
//! Null reading: a link with a relative target resolves from the link's own folder, so the file is not found. What
//! failing would establish: a checker opened in the blind folder could not read Mathlib's definitions.
//!
//! This file is its own test binary, so changing the working directory here affects no other test.

use lean_kit::kit::{write_blind, BlindSpec};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn packages_link_resolves_from_a_relative_lean_dir() {
    let root = std::env::temp_dir().join(format!("lean-kit-link-{}", std::process::id()));
    let lean = root.join("study").join("lean");
    fs::create_dir_all(lean.join(".lake").join("packages").join("mathlib")).unwrap();
    fs::write(lean.join(".lake").join("packages").join("mathlib").join("marker"), "here").unwrap();
    fs::write(lean.join("Defs.lean"), "import Mathlib\n/-- doc -/\ndef f := 1\n").unwrap();
    fs::write(lean.join("Challenge.lean"), "import Mathlib\nimport Study.Defs\ntheorem t : f = 1 := sorry\n").unwrap();
    fs::write(lean.join("lean-toolchain"), "leanprover/lean4:v4.36.0\n").unwrap();
    fs::write(lean.join("lake-manifest.json"), "{\"version\": \"1.3.0\", \"packages\": [], \"name\": \"study\"}").unwrap();
    fs::write(lean.join("lakefile.toml"), "name = \"study\"\n\n[[require]]\nname = \"mathlib\"\nrev = \"v4.36.0\"\n").unwrap();

    std::env::set_current_dir(&root).unwrap();
    let out = root.join("checks").join("one");
    let files = [PathBuf::from("Defs.lean"), PathBuf::from("Challenge.lean")];
    let spec = BlindSpec {
        lean_dir: Path::new("study/lean"),
        out: &out,
        files: &files,
        words: None,
        link_packages: true,
    };
    write_blind(&spec).unwrap();
    let marker = out.join(".lake").join("packages").join("mathlib").join("marker");
    assert_eq!(fs::read_to_string(marker).unwrap(), "here");
}
