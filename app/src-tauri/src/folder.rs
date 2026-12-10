// The study open in the window, the ones opened before, and making a new
// one. The window starts on the start screen (src/StartScreen.tsx): New
// study and Recent; opening one shows it, and Claude Code starts in its
// folder (terminal.rs). Close study goes back to the start.
//
// Opening and the recent list are Thrifty Builder's, as the Terminal and
// files template has them: `recent.json` in the app's data folder (Tauri's
// PathResolver, `app_data_dir`), at most MAX_RECENT, newest first; a folder
// that has gone is left out when the list is read.
//
// A new study is the researcher plugin's template (plugins/researcher/
// template in this repository, bundled with the app: tauri.conf.json,
// bundle.resources) copied into a new folder, as the plugin's own
// scripts/new-study.mjs does: compute/ left out when the study will not
// compute; the study's name and question filled in where the template
// leaves `{{name}}` and `{{question}}`; the question kept verbatim as the
// first idea, in the ideas rule's shape (template/.claude/rules/
// ideas.md); then its own git history and a first commit, as the plugin's
// init skill makes. The template's .claude/settings.json switches the
// researcher plugin on for the study, so Claude Code started there loads
// its rules. The folder new, or there and holding nothing but .git,
// .claude or .DS_Store; never one with files in it.

use serde::Serialize;
use std::path::{Path, PathBuf};

const MAX_RECENT: usize = 10;

#[derive(Clone, Serialize)]
pub struct FolderInfo {
    pub root: String,
    pub name: String,
    pub recent: Vec<String>,
}

pub fn read_recent(file: &Path) -> Vec<String> {
    let list: Vec<String> = std::fs::read_to_string(file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    list.into_iter().filter(|p| Path::new(p).is_dir()).collect()
}

/// Takes `path` off the recent list -- or every one, given none -- and returns the list left. Only the list
/// changes: the folder and its files stay where they are (Thrifty Builder's
/// folder.rs, forget).
pub fn forget(recent_file: &Path, path: Option<&str>) -> Result<Vec<String>, String> {
    let left: Vec<String> = match path {
        Some(p) => read_recent(recent_file).into_iter().filter(|r| r != p).collect(),
        None => Vec::new(),
    };
    if recent_file.exists() {
        std::fs::write(recent_file, serde_json::to_string_pretty(&left).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    Ok(left)
}

/// `root` first, then the rest as they were, at most MAX_RECENT.
fn put_first(list: Vec<String>, root: &str) -> Vec<String> {
    let mut out = vec![root.to_string()];
    out.extend(list.into_iter().filter(|p| p != root));
    out.truncate(MAX_RECENT);
    out
}

/// The folder at `path`, made the newest of the recent list.
pub fn open(path: &str, recent_file: &Path) -> Result<(PathBuf, FolderInfo), String> {
    let root = std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    let root_text = root.to_string_lossy().into_owned();
    let recent = put_first(read_recent(recent_file), &root_text);
    if let Some(dir) = recent_file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(recent_file, serde_json::to_string_pretty(&recent).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| root_text.clone());
    Ok((root, FolderInfo { root: root_text, name, recent }))
}

/// Entries a folder may already hold and still take a study: a git
/// history, the settings an install of the plugin for that folder writes,
/// and the Finder's own file.
const ALLOWED_THERE: [&str; 3] = [".git", ".claude", ".DS_Store"];

/// Never copied from the template: build output and the Finder's file.
const NEVER_COPIED: [&str; 4] = ["target", ".lake", "node_modules", ".DS_Store"];

fn copy_dir(from: &Path, to: &Path, top: bool, compute: bool) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("Could not make {}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if NEVER_COPIED.contains(&name.as_ref()) || (top && !compute && name == "compute") {
            continue;
        }
        let (src, dest) = (entry.path(), to.join(name.as_ref()));
        if src.is_dir() {
            copy_dir(&src, &dest, false, compute)?;
        } else {
            std::fs::copy(&src, &dest).map_err(|e| format!("Could not copy {}: {e}", src.display()))?;
        }
    }
    Ok(())
}

/// Every Markdown file under `dir`, `{{name}}` and `{{question}}` filled in.
fn fill(dir: &Path, name: &str, question: &str) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.is_dir() {
            fill(&p, name, question)?;
        } else if p.extension().is_some_and(|e| e == "md") {
            let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
            if text.contains("{{") {
                std::fs::write(&p, text.replace("{{name}}", name).replace("{{question}}", question)).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

/// A folder name as an idea file's slug: lowercase, words joined by hyphens.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Today's date, YYYY-MM-DD, as the Mac's clock and time zone give it.
pub fn today() -> String {
    std::process::Command::new("/bin/date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Runs git in `dir`; whether it succeeded. A study is made without its
/// history when git is missing or has no name to commit under.
fn git(dir: &Path, args: &[&str]) -> bool {
    let bin = if Path::new("/usr/bin/git").exists() { "/usr/bin/git" } else { "git" };
    std::process::Command::new(bin).args(args).current_dir(dir).output().is_ok_and(|o| o.status.success())
}

/// A new study at `<parent>/<name>` from `template`: copied, filled in, its
/// question as the first idea, its history begun.
pub fn create_study(template: &Path, parent: &Path, name: &str, question: &str, compute: bool, date: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give the study a name.".into());
    }
    if name.starts_with('.') || name.contains(['/', '\\', ':']) {
        return Err(format!("\"{name}\" can't be a folder's name: no slashes or colons, and not starting with a dot."));
    }
    if !template.join("CLAUDE.md").is_file() {
        return Err(format!("The study template is missing from the app ({}).", template.display()));
    }
    let root = parent.join(name);
    if root.exists() {
        if !root.is_dir() {
            return Err(format!("{} is already there and is not a folder.", root.display()));
        }
        let held: Vec<String> = std::fs::read_dir(&root)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !ALLOWED_THERE.contains(&n.as_str()))
            .collect();
        if !held.is_empty() {
            return Err(format!("{} already holds files ({}). Choose another name or place.", root.display(), held.join(", ")));
        }
    }
    copy_dir(template, &root, true, compute)?;
    let question = question.trim();
    fill(&root, name, if question.is_empty() { "Not yet written." } else { question })?;
    if !question.is_empty() {
        let s = slug(name);
        let idea = format!("# {s}\n\n## {date}\n\n{question}\n\n---\n\n### Agent notes\n\nWritten by Researcher's New study, from the words typed into it.\n");
        std::fs::write(root.join("ideas").join(format!("{}.md", if s.is_empty() { "question" } else { &s })), idea).map_err(|e| e.to_string())?;
    }
    if git(&root, &["init", "-q"]) && git(&root, &["add", "-A"]) {
        git(&root, &["commit", "-q", "-m", &format!("A study begun: {name}")]);
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::{create_study, open, put_first, read_recent};

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("researcher-test-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn forgetting_takes_it_off_the_list_and_leaves_the_folder() {
        let base = scratch("forget");
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let file = base.join("recent.json");
        let (a_text, b_text) = (a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned());
        std::fs::write(&file, serde_json::to_string(&[&a_text, &b_text]).unwrap()).unwrap();
        assert_eq!(super::forget(&file, Some(&a_text)).unwrap(), vec![b_text]);
        assert!(super::forget(&file, None).unwrap().is_empty());
        assert!(a.is_dir(), "the folder itself stays");
    }

    #[test]
    fn the_opened_folder_comes_first_once_and_the_list_is_kept_short() {
        let list: Vec<String> = (0..12).map(|i| format!("/f{i}")).collect();
        let out = put_first(list, "/f5");
        assert_eq!(out[0], "/f5");
        assert_eq!(out.iter().filter(|p| *p == "/f5").count(), 1);
        assert_eq!(out.len(), 10);
    }

    #[test]
    fn opening_writes_the_list_and_a_gone_folder_is_left_out() {
        let base = scratch("recent");
        let a = base.join("a");
        let b = base.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let file = base.join("data").join("recent.json");
        open(a.to_str().unwrap(), &file).unwrap();
        let (_, info) = open(b.to_str().unwrap(), &file).unwrap();
        assert_eq!(info.name, "b");
        assert!(info.recent[0].ends_with("/b") && info.recent[1].ends_with("/a"));
        std::fs::write(&file, format!("[\"{}\", \"/no/such/folder\"]", a.display())).unwrap();
        assert_eq!(read_recent(&file).len(), 1);
        assert!(open("/no/such/folder", &file).is_err());
    }

    fn template() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/researcher/template")
    }

    #[test]
    fn a_new_study_is_the_template_filled_in_with_its_first_idea_and_commit() {
        let base = scratch("study");
        let made = create_study(&template(), &base.join("Research"), "basel-rate", "how fast the Basel series approaches pi^2/6", true, "2026-11-26").unwrap();
        let claude = std::fs::read_to_string(made.join("CLAUDE.md")).unwrap();
        assert!(claude.starts_with("# basel-rate"));
        assert!(claude.contains("how fast the Basel series approaches pi^2/6"));
        assert!(!claude.contains("{{"));
        let idea = std::fs::read_to_string(made.join("ideas/basel-rate.md")).unwrap();
        assert!(idea.contains("## 2026-11-26\n\nhow fast the Basel series approaches pi^2/6"));
        // The plugin switched on for the study, the hidden rules there, the computing workspace with it.
        let settings = std::fs::read_to_string(made.join(".claude/settings.json")).unwrap();
        assert!(settings.contains("researcher@researcher"));
        assert!(made.join(".claude/rules/ideas.md").is_file() && made.join(".gitignore").is_file());
        assert!(made.join("compute/Cargo.toml").is_file());
        assert!(made.join(".git").is_dir());
    }

    #[test]
    fn a_study_without_numbers_has_no_compute_and_a_folder_with_files_is_refused() {
        let base = scratch("words");
        let made = create_study(&template(), &base, "reading", "", false, "2026-11-26").unwrap();
        assert!(!made.join("compute").exists());
        assert!(std::fs::read_to_string(made.join("CLAUDE.md")).unwrap().contains("Not yet written."));
        // A folder holding only the plugin's settings and a history takes a study.
        let ready = base.join("ready");
        std::fs::create_dir_all(ready.join(".claude")).unwrap();
        assert!(create_study(&template(), &base, "ready", "q", false, "2026-11-26").is_ok());
        // One with a file of the user's is refused, the file kept.
        let taken = base.join("taken");
        std::fs::create_dir_all(&taken).unwrap();
        std::fs::write(taken.join("notes.md"), "mine").unwrap();
        assert!(create_study(&template(), &base, "taken", "q", false, "2026-11-26").unwrap_err().contains("already holds"));
        assert_eq!(std::fs::read_to_string(taken.join("notes.md")).unwrap(), "mine");
        for bad in ["", " ", "a/b", "..", ".hidden", "x:y"] {
            assert!(create_study(&template(), &base, bad, "q", false, "2026-11-26").is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_slug_is_lowercase_words_joined_by_hyphens() {
        assert_eq!(super::slug("Basel Rate (2)"), "basel-rate-2");
    }
}
