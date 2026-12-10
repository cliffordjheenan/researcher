mod files;
mod folder;
mod run;
mod terminal;
mod test_door;
mod tree;

use folder::FolderInfo;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{ipc::Channel, AppHandle, Manager, State};
use terminal::{Term, TermEvent};

/// The study open in the window and the terminal running in it, if any
/// (tauri-docs, develop/state-management.mdx: state behind a Mutex, read
/// in commands).
#[derive(Default)]
struct AppState {
  folder: Mutex<Option<PathBuf>>,
  term: Mutex<Option<Term>>,
  /// Watching the open study's files (tree.rs); dropped, it stops.
  watcher: Mutex<Option<notify::RecommendedWatcher>>,
}

fn recent_file(app: &AppHandle) -> Result<PathBuf, String> {
  app.path().app_data_dir().map(|d| d.join("recent.json")).map_err(|e| e.to_string())
}

/// The studies opened before, newest first (folder.rs).
#[tauri::command]
fn recent_folders(app: AppHandle) -> Result<Vec<String>, String> {
  Ok(folder::read_recent(&recent_file(&app)?))
}

/// Takes `path` off the recent list, or every one with none; the folders stay (folder.rs).
#[tauri::command]
fn forget_recent(app: AppHandle, path: Option<String>) -> Result<Vec<String>, String> {
  folder::forget(&recent_file(&app)?, path.as_deref())
}

/// File > Show Archive in Finder: the study's .archive/ -- what Claude moved there rather than deleting -- shown in
/// the Finder, or the study's folder when it has none. `open -R` "Reveals the file(s) in the Finder instead of opening
/// them" (`man open`); Thrifty Builder's archive.rs.
#[tauri::command]
fn reveal_archive(state: State<AppState>) -> Result<(), String> {
  let root = open_root(&state)?;
  let archive = root.join(".archive");
  let path = if archive.is_dir() { archive } else { root };
  let out = std::process::Command::new("/usr/bin/open").arg("-R").arg(&path).output().map_err(|e| e.to_string())?;
  if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// Where New study puts a study unless told otherwise: "Research" in
/// Documents (the home folder without one).
#[tauri::command]
fn default_parent(app: AppHandle) -> Result<String, String> {
  let base = app.path().document_dir().or_else(|_| app.path().home_dir()).map_err(|e| e.to_string())?;
  Ok(base.join("Research").display().to_string())
}

/// Opens the study at `path`: it becomes the window's, and the newest of
/// the recent list. Any terminal running for the one before is stopped.
#[tauri::command]
fn open_folder(app: AppHandle, state: State<AppState>, path: String) -> Result<FolderInfo, String> {
  let (root, info) = folder::open(&path, &recent_file(&app)?)?;
  if let Some(old) = state.term.lock().unwrap().take() {
    old.stop();
  }
  *state.watcher.lock().unwrap() = Some(tree::watch(app, root.clone())?);
  *state.folder.lock().unwrap() = Some(root);
  Ok(info)
}

/// Makes a study from the plugin's template, bundled with the app (folder.rs) and
/// opens it.
#[tauri::command]
fn new_study(app: AppHandle, state: State<AppState>, parent: String, name: String, question: String, compute: bool) -> Result<FolderInfo, String> {
  let template = plugin_root(&app)?.join("template");
  let root = folder::create_study(&template, std::path::Path::new(&parent), &name, &question, compute, &folder::today())?;
  open_folder(app, state, root.display().to_string())
}

/// Back to the start screen: the terminal stopped, no study open.
#[tauri::command]
fn close_folder(state: State<AppState>) {
  if let Some(old) = state.term.lock().unwrap().take() {
    old.stop();
  }
  *state.watcher.lock().unwrap() = None;
  *state.folder.lock().unwrap() = None;
}

fn open_root(state: &State<AppState>) -> Result<PathBuf, String> {
  state.folder.lock().unwrap().clone().ok_or_else(|| "No study is open".to_string())
}

/// A file's text (files.rs).
#[tauri::command]
fn read_text(state: State<AppState>, path: String) -> Result<String, String> {
  files::read_text(&open_root(&state)?, &path)
}

/// A file's bytes as they are -- a picture -- sent as an array buffer, not
/// JSON (tauri-docs, develop/calling-rust.mdx, "Returning Array Buffers").
#[tauri::command]
fn read_bytes(state: State<AppState>, path: String) -> Result<tauri::ipc::Response, String> {
  files::read_bytes(&open_root(&state)?, &path).map(tauri::ipc::Response::new)
}

/// The open folder's files as a tree (tree.rs).
#[tauri::command]
fn list_tree(state: State<AppState>) -> Result<tree::FileNode, String> {
  Ok(tree::tree(&open_root(&state)?))
}

/// The researcher plugin as bundled with the app (tauri.conf.json, bundle.resources: the repository's
/// plugins/researcher/ as `researcher/`): its template, and its rules, hooks, scripts and skills, shown in the
/// window's Researcher tab.
fn plugin_root(app: &AppHandle) -> Result<PathBuf, String> {
  Ok(app.path().resource_dir().map_err(|e| e.to_string())?.join("researcher"))
}

/// The plugin's files as a tree, for the Researcher tab.
#[tauri::command]
fn plugin_tree(app: AppHandle) -> Result<tree::FileNode, String> {
  Ok(tree::tree(&plugin_root(&app)?))
}

/// A plugin file's text (files.rs), read only.
#[tauri::command]
fn plugin_text(app: AppHandle, path: String) -> Result<String, String> {
  files::read_text(&plugin_root(&app)?, &path)
}

/// What Run would do for a file in the open study, if it is a test or a proof (run.rs).
#[tauri::command]
fn run_info(state: State<AppState>, path: String) -> Result<Option<run::Runnable>, String> {
  Ok(run::runnable(&open_root(&state)?, &path))
}

/// Runs a file's test or proof in the open study; its output is also appended to runs/ (run.rs). Off the main
/// thread, so the window stays live while it runs.
#[tauri::command]
async fn run_file(state: State<'_, AppState>, path: String) -> Result<run::RunRecord, String> {
  let root = open_root(&state)?;
  tauri::async_runtime::spawn_blocking(move || run::run(&root, &path)).await.map_err(|e| e.to_string())?
}

/// A file's last run, from runs/, by whoever ran it (run.rs).
#[tauri::command]
fn last_run(state: State<AppState>, path: String) -> Result<Option<run::RunRecord>, String> {
  Ok(run::last(&open_root(&state)?, &path))
}

/// The open study's files at `study://localhost/<path>`, for a model's page (models/<name>/index.html) and what it
/// reads; inside the study only (files.rs, resolve). Tauri's custom protocol (tauri 2.12, App::register_uri_scheme_protocol:
/// "Pages loaded from a custom protocol will have a different Origin", on macOS `<scheme>://localhost/<path>`).
fn study_file(app: &AppHandle, request: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
  let fail = |status: u16, text: &str| tauri::http::Response::builder().status(status).header("Content-Type", "text/plain").body(text.as_bytes().to_vec()).unwrap();
  let Some(root) = app.state::<AppState>().folder.lock().unwrap().clone() else { return fail(404, "No study is open.") };
  let raw = request.uri().path().trim_start_matches('/');
  let rel = percent_decode(raw);
  let Ok(path) = files::resolve(&root, &rel) else { return fail(404, "Not in the study.") };
  let Ok(bytes) = std::fs::read(&path) else { return fail(404, "Not found.") };
  let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
  let mime = match ext.as_str() {
    "html" | "htm" => "text/html; charset=utf-8",
    "js" | "mjs" => "text/javascript; charset=utf-8",
    "css" => "text/css; charset=utf-8",
    "json" => "application/json",
    "csv" | "txt" | "log" | "md" => "text/plain; charset=utf-8",
    "svg" => "image/svg+xml",
    "png" => "image/png",
    "jpg" | "jpeg" => "image/jpeg",
    "wasm" => "application/wasm",
    _ => "application/octet-stream",
  };
  tauri::http::Response::builder().header("Content-Type", mime).body(bytes).unwrap()
}

/// `%20` and the like in an address, back to the characters.
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let mut out = Vec::with_capacity(b.len());
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
        out.push(v);
        i += 3;
        continue;
      }
    }
    out.push(b[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}

#[derive(serde::Serialize)]
struct Started {
  id: u64,
}

/// Starts Claude Code in the open folder, stopping one already running; its
/// output and its end come over `on_event`. Returns its id, which the other
/// commands name.
#[tauri::command]
fn term_start(state: State<AppState>, cols: u16, rows: u16, on_event: Channel<TermEvent>) -> Result<Started, String> {
  let root = open_root(&state)?;
  let mut slot = state.term.lock().unwrap();
  if let Some(old) = slot.take() {
    old.stop();
  }
  let term = Term::start(&root, cols, rows, None, on_event)?;
  let id = term.id;
  *slot = Some(term);
  Ok(Started { id })
}

/// Keys typed, to the shell whose id is given; none other.
#[tauri::command]
fn term_write(state: State<AppState>, id: u64, data: String) -> Result<(), String> {
  match state.term.lock().unwrap().as_mut() {
    Some(t) if t.id == id => t.write(&data),
    _ => Ok(()),
  }
}

#[tauri::command]
fn term_resize(state: State<AppState>, id: u64, cols: u16, rows: u16) -> Result<(), String> {
  match state.term.lock().unwrap().as_ref() {
    Some(t) if t.id == id => t.resize(cols, rows),
    _ => Ok(()),
  }
}

#[tauri::command]
fn term_stop(state: State<AppState>) {
  if let Some(t) = state.term.lock().unwrap().take() {
    t.stop();
  }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .register_uri_scheme_protocol("study", |ctx, request| study_file(ctx.app_handle(), &request))
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      app.manage(AppState::default());
      // A development build only: the door a developer's own Claude Code types into the terminal through (test_door.rs).
      app.manage(test_door::Door::default());
      if cfg!(debug_assertions) {
        if let Ok(data) = app.path().app_data_dir() {
          if let Err(e) = test_door::open(app.handle().clone(), &data) {
            eprintln!("The test door did not open: {e}");
          }
        }
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![recent_folders, forget_recent, reveal_archive, default_parent, open_folder, new_study, close_folder, list_tree, read_text, read_bytes, term_start, term_write, term_resize, term_stop, test_door::test_door_screen, plugin_tree, plugin_text, run_info, run_file, last_run])
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    // Quitting stops the terminal the app started.
    .run(|app, event| {
      if let tauri::RunEvent::Exit = event {
        if let Some(t) = app.state::<AppState>().term.lock().unwrap().take() {
          t.stop();
        }
      }
    });
}
