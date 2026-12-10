//! Checks of comment removal and file merging, on small Lean sources whose stripped form is known exactly.
//!
//! Criterion, declared before the run: each stripped output equals the expected text exactly. Null readings: a
//! stripper that returns its input unchanged fails every case that has a comment; one that drops everything fails
//! every case that keeps code. What failing would establish: the blind folder could leak a docstring's paraphrase to
//! a checker (a comment kept), or drop part of a statement (code removed), so its output could not be trusted
//! without reading it by eye.

use lean_kit::merge::{count_declarations, merge};
use lean_kit::strip::strip_comments;

#[test]
fn line_comments_and_docstrings_are_removed() {
    let src = "/-- Plain words: claim C3. -/\ntheorem t : True := trivial -- a note\n";
    assert_eq!(strip_comments(src), "\ntheorem t : True := trivial\n".trim_start());
}

#[test]
fn nested_block_comments_are_removed_whole() {
    // A nested comment closes only at its outer `-/`; a stripper that stopped at the first `-/` would leave `b -/`.
    let src = "def a := 1\n/- outer /- inner -/ b -/\ndef c := 2\n";
    assert_eq!(strip_comments(src), "def a := 1\n\ndef c := 2\n");
}

#[test]
fn module_docstrings_and_dashes_inside_comments_are_removed() {
    let src = "/-! # Module\nmentions -- and /- here -/ inside -/\ndef x := 0\n";
    assert_eq!(strip_comments(src), "def x := 0\n");
}

#[test]
fn comment_markers_inside_strings_are_kept() {
    let src = "def s : String := \"a -- b /- c\" -- real comment\n";
    assert_eq!(strip_comments(src), "def s : String := \"a -- b /- c\"\n");
}

#[test]
fn escaped_quotes_do_not_end_a_string() {
    let src = "def s : String := \"say \\\"-- hi\\\"\" -- gone\n";
    assert_eq!(strip_comments(src), "def s : String := \"say \\\"-- hi\\\"\"\n");
}

#[test]
fn a_minus_sign_is_not_a_comment() {
    // `a - b` and `-1` are code; only `--` and `/-` open comments.
    let src = "theorem t (a b : Int) : a - b = a + -b := by omega\n";
    assert_eq!(strip_comments(src), src);
}

#[test]
fn merge_keeps_outside_imports_once_and_drops_the_study_s_own() {
    let defs = "import Mathlib\n\n/-- doc -/\ndef f := 1\n".to_string();
    let challenge = "import Mathlib\nimport Study.Defs\n\ntheorem t : f = 1 := sorry\n".to_string();
    let merged = merge(&[defs, challenge], &["Study"]);
    assert_eq!(merged, "import Mathlib\n\ndef f := 1\n\ntheorem t : f = 1 := sorry\n");
    assert_eq!(count_declarations(&merged), (1, 1));
}

#[test]
fn declarations_are_counted_through_modifiers() {
    let src = "noncomputable def a := 1\nnoncomputable section\ntheorem b : True := trivial\nlemma c : True := trivial\n";
    assert_eq!(count_declarations(src), (1, 2));
}
