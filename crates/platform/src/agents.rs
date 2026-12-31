//! The threads of T3 Code, from the database it keeps on this computer. Nothing is written there.
use crate::sqlite::Db;
use smooth_core::agents::Row;
use std::ffi::CStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The folder of T3 Code.
pub fn root() -> Option<PathBuf> {
    std::env::var_os("T3CODE_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(".t3")))
}
fn database(root: &Path) -> PathBuf {
    root.join(r"userdata\statev2.sqlite")
}

/// Changes whenever something was written, and costs next to nothing to ask for. `None` when T3 Code has
/// not been used on this computer.
pub fn stamp(root: &Path) -> Option<(u64, SystemTime)> {
    let db = database(root);
    // New entries go to a second file first, which is not there while the program is closed. The time
    // in the folder lags behind, only an open file tells the real one.
    let m = File::open(db.with_extension("sqlite-wal")).or_else(|_| File::open(&db)).ok()?.metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Only what has moved in the last days, and of a conversation nothing but its title.
const THREADS: &CStr = c"
SELECT t.thread_id, t.title,
  (SELECT p.title FROM projection_projects p WHERE p.project_id = t.project_id),
  CASE json_extract(t.payload_json, '$.lineage.relationshipToParent')
    WHEN 'subagent' THEN json_extract(t.payload_json, '$.lineage.parentThreadId') END,
  r.run_id, r.status,
  EXISTS (SELECT 1 FROM orchestration_v2_projection_runs q WHERE q.thread_id = t.thread_id AND q.status = 'queued'),
  (SELECT q.kind FROM orchestration_v2_projection_runtime_requests q
    WHERE q.thread_id = t.thread_id AND q.status = 'pending' ORDER BY q.created_at DESC LIMIT 1),
  (SELECT json_extract(p.payload_json, '$.pendingBackgroundTasks') FROM orchestration_v2_projection_provider_threads p
    WHERE p.provider_thread_id = t.active_provider_thread_id)
FROM orchestration_v2_projection_threads t
LEFT JOIN orchestration_v2_projection_runs r ON r.run_id = (
  SELECT l.run_id FROM orchestration_v2_projection_runs l
  WHERE l.thread_id = t.thread_id AND l.status <> 'queued' ORDER BY l.ordinal DESC LIMIT 1)
WHERE t.updated_at > strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-' || ?1 || ' days')
  AND t.archived_at IS NULL AND t.deleted_at IS NULL";

/// `None` when there is no such database, or one of a version this does not understand.
pub fn read(root: &Path) -> Option<Vec<Row>> {
    let rows = Db::open(&database(root))?.rows(THREADS, 2)?;
    let row = |v: Vec<String>| {
        let [id, title, project, parent, run, status, queued, request, background] = <[String; 9]>::try_from(v).ok()?;
        Some(Row { id, title, project, parent, run, status, queued: queued == "1", request, background })
    };
    rows.into_iter().map(row).collect()
}

/// The address that shows a thread in T3 Code.
pub fn link(root: &Path, thread: &str) -> Option<String> {
    let env = std::fs::read_to_string(root.join(r"userdata\environment-id")).ok()?;
    let e = smooth_core::search::encode;
    Some(format!("t3code://threads/{}/{}", e(env.trim()), e(thread)))
}

fn antigravity_brain() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(r".gemini\antigravity\brain"))
}

pub fn antigravity_recent() -> Vec<(String, String)> {
    let Some(dir) = antigravity_brain() else { return vec![] };
    let Ok(rd) = std::fs::read_dir(&dir) else { return vec![] };
    let mut items: Vec<_> = rd
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name == "tempmediaStorage" {
                return None;
            }
            let mod_time = e.metadata().ok()?.modified().ok()?;
            Some((mod_time, name, e.path().to_string_lossy().into_owned()))
        })
        .collect();
    items.sort_by_key(|a| std::cmp::Reverse(a.0));
    items.into_iter().take(8).map(|(_, n, p)| (n, p)).collect()
}

pub fn antigravity_active() -> Option<String> {
    let dir = antigravity_brain()?;
    let rd = std::fs::read_dir(&dir).ok()?;
    let now = SystemTime::now();
    let mut best: Option<(SystemTime, String)> = None;
    for e in rd.flatten() {
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "tempmediaStorage" {
            continue;
        }
        if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
            if now.duration_since(m).is_ok_and(|d| d.as_secs() < 60) && best.as_ref().is_none_or(|b| m > b.0) {
                best = Some((m, name));
            }
        }
    }
    best.map(|(_, n)| n)
}

/// Recent Antigravity artifacts (`.md`, `.png`, `.jpg`) across active sessions.
pub fn antigravity_artifacts() -> Vec<(String, String)> {
    let Some(dir) = antigravity_brain() else { return vec![] };
    let Ok(rd) = std::fs::read_dir(&dir) else { return vec![] };
    let mut files: Vec<(SystemTime, String, String)> = Vec::new();
    for ses in rd.flatten() {
        if !ses.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let sname = ses.file_name().to_string_lossy().into_owned();
        if sname.starts_with('.') || sname == "tempmediaStorage" {
            continue;
        }
        let Ok(sub) = std::fs::read_dir(ses.path()) else { continue };
        for f in sub.flatten() {
            if !f.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let name = f.file_name().to_string_lossy().into_owned();
            let low = name.to_ascii_lowercase();
            if !(low.ends_with(".md") || low.ends_with(".png") || low.ends_with(".jpg")) {
                continue;
            }
            if let Ok(m) = f.metadata().and_then(|m| m.modified()) {
                files.push((m, name, f.path().to_string_lossy().into_owned()));
            }
        }
    }
    files.sort_by_key(|a| std::cmp::Reverse(a.0));
    files.into_iter().take(6).map(|(_, n, p)| (n, p)).collect()
}
