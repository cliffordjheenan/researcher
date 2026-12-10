// Run: the test or proof in the picked file, run in the study, its whole output kept. A file is runnable when it is
//   compute/crates/<crate>/tests/<name>.rs     cargo test -p <package> --test <name>
//   compute/crates/<crate>/src/**.rs           cargo test -p <package> --lib, when the file holds a #[test]
//   compute/lean/**.lean                       lake env lean <file>, once Lean's Mathlib is fetched (the proofs
//                                              skill fetches it, with the user's go: several gigabytes)
// run from the folder each tool expects (compute/ for cargo, compute/lean/ for lake), through the user's own shell so
// cargo and lake are found as in their terminal. Every run is appended to the study's runs/YYYY-MM-DD.log in the
// researcher plugin's run-log format (plugins/researcher/scripts/run-log.mjs), so Claude reads the same record; the
// file's last run is found again there, by its command, including a run Claude made.

use serde::Serialize;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

const RULE: usize = 72;

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct Runnable {
    /// The folder it runs in, from the study.
    pub cwd: String,
    pub command: String,
    /// Why it cannot run yet, when it cannot.
    pub blocked: Option<String>,
}

#[derive(Clone, Serialize, Debug)]
pub struct RunRecord {
    pub when: String,
    pub command: String,
    pub ok: bool,
    pub output: String,
    /// Seconds it took, when the app ran it.
    pub seconds: Option<f64>,
}

/// The package name in a Cargo.toml's [package] section.
fn package_name(cargo_toml: &str) -> Option<String> {
    let mut in_package = false;
    for line in cargo_toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
        } else if in_package && t.starts_with("name") {
            return t.split('=').nth(1).map(|v| v.trim().trim_matches('"').to_string());
        }
    }
    None
}

/// What Run does for `rel`, a path from the study's folder; None when the file is not a test or a proof.
pub fn runnable(root: &Path, rel: &str) -> Option<Runnable> {
    let parts: Vec<&str> = rel.split('/').collect();
    if rel.ends_with(".rs") && parts.len() >= 5 && parts[0] == "compute" && parts[1] == "crates" {
        let crate_dir = root.join("compute/crates").join(parts[2]);
        let package = package_name(&std::fs::read_to_string(crate_dir.join("Cargo.toml")).ok()?)?;
        if parts[3] == "tests" && parts.len() == 5 {
            let name = parts[4].trim_end_matches(".rs");
            return Some(Runnable { cwd: "compute".into(), command: format!("cargo test -p {package} --test {name}"), blocked: None });
        }
        if parts[3] == "src" && std::fs::read_to_string(root.join(rel)).ok()?.contains("#[test]") {
            return Some(Runnable { cwd: "compute".into(), command: format!("cargo test -p {package} --lib"), blocked: None });
        }
        return None;
    }
    if rel.ends_with(".lean") && rel.starts_with("compute/lean/") && !rel.contains("/.lake/") {
        let file = &rel["compute/lean/".len()..];
        let fetched = root.join("compute/lean/.lake/packages/mathlib").is_dir();
        return Some(Runnable {
            cwd: "compute/lean".into(),
            command: format!("lake env lean {file}"),
            blocked: (!fetched).then(|| "Lean's Mathlib is not fetched yet. Ask Claude to set up Lean (the proofs skill): it downloads several gigabytes, once.".into()),
        });
    }
    None
}

/// The Mac's local time, as the run log writes it.
fn now() -> String {
    Command::new("/bin/date")
        .arg("+%Y-%m-%dT%H:%M:%S")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// One run-log entry, as the plugin's logger writes it.
fn entry(when: &str, cwd: &Path, command: &str, ok: bool, output: &str) -> String {
    let mut lines = vec!["=".repeat(RULE), when.to_string(), format!("cwd: {}", cwd.display())];
    if !ok {
        lines.push("EXIT NON-ZERO (Run): the command failed. For a test run this is a failed assertion or a build error; read the output below to tell which.".into());
    }
    lines.push(format!("$ {command}"));
    lines.push("-".repeat(RULE));
    lines.push(if output.trim().is_empty() { "(no output captured)".into() } else { output.to_string() });
    lines.push(String::new());
    lines.join("\n") + "\n"
}

/// Runs `rel`'s test or proof and appends its record to runs/; the record.
pub fn run(root: &Path, rel: &str) -> Result<RunRecord, String> {
    let r = runnable(root, rel).ok_or_else(|| format!("{rel} is not a test or a proof."))?;
    if let Some(why) = r.blocked {
        return Err(why);
    }
    let cwd = root.join(&r.cwd);
    let start = Instant::now();
    let when = now();
    // An interactive login shell, as the window's terminal starts one (terminal.rs), so PATH is the user's; colour off.
    let out = Command::new("/bin/zsh")
        .args(["-ilc", &format!("{} 2>&1", r.command)])
        .current_dir(&cwd)
        .env("CARGO_TERM_COLOR", "never")
        .env("NO_COLOR", "1")
        .output()
        .map_err(|e| format!("Could not start the run: {e}"))?;
    let output = String::from_utf8_lossy(&out.stdout).into_owned();
    let ok = out.status.success();
    let runs = root.join("runs");
    std::fs::create_dir_all(&runs).map_err(|e| e.to_string())?;
    let day = when.get(..10).unwrap_or("undated");
    use std::io::Write;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(runs.join(format!("{day}.log")))
        .and_then(|mut f| f.write_all(entry(&when, &cwd, &r.command, ok, &output).as_bytes()))
        .map_err(|e| format!("Ran, but could not write runs/{day}.log: {e}"))?;
    Ok(RunRecord { when, command: r.command, ok, output, seconds: Some(start.elapsed().as_secs_f64()) })
}

/// The newest record in runs/ of `rel`'s command, by whoever ran it.
pub fn last(root: &Path, rel: &str) -> Option<RunRecord> {
    let command = runnable(root, rel)?.command;
    let mut logs: Vec<_> = std::fs::read_dir(root.join("runs")).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "log")).collect();
    logs.sort();
    for log in logs.iter().rev() {
        let text = std::fs::read_to_string(log).ok()?;
        let rule = "=".repeat(RULE);
        for block in text.split(&format!("{rule}\n")).collect::<Vec<_>>().iter().rev() {
            let mut lines = block.lines();
            let when = lines.next().unwrap_or("").to_string();
            let rest: Vec<&str> = lines.collect();
            let Some(at) = rest.iter().position(|l| l.trim_start_matches("$ ").trim() == command && l.starts_with("$ ")) else { continue };
            let ok = !rest[..at].iter().any(|l| l.starts_with("EXIT NON-ZERO"));
            let body = rest.get(at + 2..).map(|b| b.join("\n")).unwrap_or_default();
            return Some(RunRecord { when, command, ok, output: body.trim_end().to_string(), seconds: None });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{last, runnable};

    fn study() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("researcher-run-{}", std::process::id()));
        let c = root.join("compute/crates/numerics");
        std::fs::create_dir_all(c.join("tests")).unwrap();
        std::fs::create_dir_all(c.join("src")).unwrap();
        std::fs::create_dir_all(root.join("compute/lean/Study")).unwrap();
        std::fs::write(c.join("Cargo.toml"), "[package]\nname = \"numerics\"\nversion = \"0.1.0\"\n\n[dependencies]\n").unwrap();
        std::fs::write(c.join("tests/roots.rs"), "#[test]\nfn t() {}\n").unwrap();
        std::fs::write(c.join("src/lib.rs"), "#[cfg(test)]\nmod t { #[test] fn a() {} }\n").unwrap();
        std::fs::write(c.join("src/plain.rs"), "pub fn f() {}\n").unwrap();
        std::fs::write(root.join("compute/lean/Study/Basel.lean"), "theorem x : True := trivial\n").unwrap();
        root
    }

    #[test]
    fn what_runs_for_each_kind_of_file() {
        let root = study();
        assert_eq!(runnable(&root, "compute/crates/numerics/tests/roots.rs").unwrap().command, "cargo test -p numerics --test roots");
        assert_eq!(runnable(&root, "compute/crates/numerics/src/lib.rs").unwrap().command, "cargo test -p numerics --lib");
        assert!(runnable(&root, "compute/crates/numerics/src/plain.rs").is_none());
        assert!(runnable(&root, "claims.md").is_none());
        let lean = runnable(&root, "compute/lean/Study/Basel.lean").unwrap();
        assert_eq!((lean.cwd.as_str(), lean.command.as_str()), ("compute/lean", "lake env lean Study/Basel.lean"));
        assert!(lean.blocked.unwrap().contains("not fetched"));
        std::fs::create_dir_all(root.join("compute/lean/.lake/packages/mathlib")).unwrap();
        assert!(runnable(&root, "compute/lean/Study/Basel.lean").unwrap().blocked.is_none());
    }

    #[test]
    fn the_last_run_is_found_in_the_log_by_its_command_newest_first() {
        let root = study();
        std::fs::create_dir_all(root.join("runs")).unwrap();
        let cwd = root.join("compute");
        let mut log = super::entry("2026-11-25T10:00:00", &cwd, "cargo test -p numerics --test roots", true, "old");
        log += &super::entry("2026-11-25T11:00:00", &cwd, "cargo test -p numerics --lib", true, "other");
        std::fs::write(root.join("runs/2026-11-25.log"), log).unwrap();
        std::fs::write(root.join("runs/2026-11-26.log"), super::entry("2026-11-26T09:00:00", &cwd, "cargo test -p numerics --test roots", false, "newest\nfailed")).unwrap();
        let r = last(&root, "compute/crates/numerics/tests/roots.rs").unwrap();
        assert_eq!((r.when.as_str(), r.ok, r.output.as_str()), ("2026-11-26T09:00:00", false, "newest\nfailed"));
        assert_eq!(last(&root, "compute/crates/numerics/src/lib.rs").unwrap().output, "other");
    }
}
