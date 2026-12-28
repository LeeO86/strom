//! MXL domain identity. BCP-007-03 identifies a domain by the UUID in
//! `domain_def.json`, not by the path it is mounted at.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::Deserialize;
use tracing::{info, warn};
use uuid::Uuid;

/// One MXL domain this process can read or write.
#[derive(Debug, Clone)]
pub struct MxlDomain {
    pub id: Uuid,
    pub label: String,
    pub description: String,
    pub path: PathBuf,
}

impl MxlDomain {
    /// The label, or the description when the label is empty.
    pub fn name(&self) -> &str {
        if self.label.is_empty() {
            &self.description
        } else {
            &self.label
        }
    }
}

#[derive(Debug, Deserialize)]
struct DomainDef {
    id: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    description: String,
}

/// The last problem logged per domain path. The domains are scanned every
/// second, so a broken domain is logged once, and again only when its problem changes.
static REPORTED_PROBLEMS: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();

/// What to log for one domain path after a scan.
#[derive(Debug, PartialEq)]
enum ProblemLog {
    Nothing,
    NotUsable,
    UsableAgain,
}

/// Remember `problem` for `path` and say what to log: a new or changed problem
/// is logged, the same problem again is not, and a fixed one is logged once.
fn note_problem(
    reported: &mut HashMap<PathBuf, String>,
    path: &Path,
    problem: Option<&str>,
) -> ProblemLog {
    match problem {
        Some(problem) => {
            if reported.get(path).map(String::as_str) == Some(problem) {
                return ProblemLog::Nothing;
            }
            reported.insert(path.to_path_buf(), problem.to_string());
            ProblemLog::NotUsable
        }
        None if reported.remove(path).is_some() => ProblemLog::UsableAgain,
        None => ProblemLog::Nothing,
    }
}

/// Read `domain_def.json` from each configured directory.
pub fn scan_domains(paths: &[PathBuf]) -> Vec<MxlDomain> {
    let mut reported = REPORTED_PROBLEMS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut found = Vec::new();
    for path in paths {
        let result = read_domain(path);
        let problem = result.as_ref().err().map(String::as_str);
        match note_problem(&mut reported, path, problem) {
            ProblemLog::Nothing => {}
            ProblemLog::NotUsable => warn!(
                "MXL domain {} is not usable for NMOS: {}",
                path.display(),
                problem.unwrap_or_default()
            ),
            ProblemLog::UsableAgain => {
                info!("MXL domain {} is no longer broken for NMOS", path.display())
            }
        }
        if let Ok(Some(domain)) = result {
            tracing::debug!(
                "NMOS MXL domain {} ({}) at {}",
                domain.id,
                domain.name(),
                domain.path.display()
            );
            found.push(domain);
        }
    }
    found.sort_by_key(|domain| domain.id);
    found.dedup_by_key(|domain| domain.id);
    found
}

fn read_domain(path: &Path) -> Result<Option<MxlDomain>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let def_path = path.join("domain_def.json");
    if !def_path.is_file() {
        return Err("domain_def.json is missing".to_string());
    }
    let text = fs::read_to_string(&def_path).map_err(|err| err.to_string())?;
    let def: DomainDef = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    let id = Uuid::parse_str(def.id.trim()).map_err(|err| format!("id: {err}"))?;
    Ok(Some(MxlDomain {
        id,
        label: def.label,
        description: def.description,
        path: path.to_path_buf(),
    }))
}

/// The id in the `domain_def.json` of `path`, if there is a valid one.
pub fn domain_id_at(path: &Path) -> Option<Uuid> {
    read_domain(path).ok().flatten().map(|domain| domain.id)
}

/// A flow directory created by libmxl is `{flow-id}.mxl-flow`.
pub fn domain_has_flow(domain: &Path, flow_id: Uuid) -> bool {
    domain.join(format!("{flow_id}.mxl-flow")).is_dir()
}

/// Key libmxl reads from a domain `options.json`.
pub const HISTORY_DURATION_OPTION: &str = "urn:x-mxl:option:history_duration/v1.0";

/// libmxl's built-in history when `options.json` does not set one (200 ms).
pub const DEFAULT_HISTORY_DURATION_NS: u64 = 200_000_000;

/// Every child directory of `root` that has a readable `domain_def.json`.
/// Mirror domains (`mirror-*`) are included. The root itself is not a domain.
pub fn scan_domain_root(root: &Path) -> Vec<MxlDomain> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            paths.push(path);
        }
    }
    scan_domains(&paths)
}

/// Create this function's output domain once.
///
/// An existing `domain_def.json` with the same id is left untouched. A
/// different id is an error and the file is not overwritten. `options.json`
/// is written only when it is missing.
pub fn ensure_output_domain(
    dir: &Path,
    id: Uuid,
    label: &str,
    history_duration_ns: u64,
) -> Result<(), String> {
    if is_mxl_root(dir) {
        return Err(format!(
            "refusing to use {} as an output domain; it is an MXL root",
            dir.display()
        ));
    }
    fs::create_dir_all(dir).map_err(|err| format!("create {}: {err}", dir.display()))?;
    let def_path = dir.join("domain_def.json");
    if def_path.is_file() {
        match read_domain(dir) {
            Ok(Some(existing)) if existing.id == id => {}
            Ok(Some(existing)) => {
                return Err(format!(
                    "domain {} already has id {}, not {id}; not overwriting",
                    dir.display(),
                    existing.id
                ));
            }
            Ok(None) => {
                write_domain_def(&def_path, id, label)?;
            }
            Err(err) => return Err(format!("{}: {err}", def_path.display())),
        }
    } else {
        write_domain_def(&def_path, id, label)?;
    }
    let options_path = dir.join("options.json");
    if !options_path.exists() {
        let body = serde_json::json!({ HISTORY_DURATION_OPTION: history_duration_ns });
        fs::write(&options_path, body.to_string())
            .map_err(|err| format!("write {}: {err}", options_path.display()))?;
    }
    Ok(())
}

fn write_domain_def(path: &Path, id: Uuid, label: &str) -> Result<(), String> {
    let body = serde_json::json!({
        "id": id.to_string(),
        "label": label,
        "description": "Strom MXL output domain",
        "tags": {}
    });
    fs::write(
        path,
        serde_json::to_string_pretty(&body).unwrap_or_else(|_| body.to_string()),
    )
    .map_err(|err| format!("write {}: {err}", path.display()))
}

/// Delete this function's own output domain after its writers are closed.
/// Never deletes an MXL root, a domain with another id, one that contains
/// another domain, or one that somebody still writes to, for example a second
/// instance with the same settings.
pub fn remove_output_domain(dir: &Path, scan_root: &Path, own_id: Uuid) -> Result<(), String> {
    if is_mxl_root(dir) || dir == scan_root {
        return Err(format!(
            "refusing to delete {} because it is an MXL root",
            dir.display()
        ));
    }
    if !dir.exists() {
        return Ok(());
    }
    let skipped = if domain_id_at(dir) != Some(own_id) {
        Some("its domain_def.json has another id or is missing")
    } else if contains_domain(dir) {
        Some("another domain is inside")
    } else if has_active_writer(dir) {
        Some("another process writes to it")
    } else {
        None
    };
    if let Some(reason) = skipped {
        warn!(
            "domain_cleanup_skipped: {} is kept, {reason}",
            dir.display()
        );
        return Ok(());
    }
    fs::remove_dir_all(dir).map_err(|err| format!("remove {}: {err}", dir.display()))
}

fn contains_domain(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().join("domain_def.json").exists())
    })
}

/// MXL writers hold a shared lock on the `data` file of their flow.
fn has_active_writer(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            fs::File::open(entry.path().join("data"))
                .is_ok_and(|data| matches!(data.try_lock(), Err(fs::TryLockError::WouldBlock)))
        })
    })
}

fn is_mxl_root(dir: &Path) -> bool {
    dir == Path::new("/")
        || dir == Path::new("/Volumes/mxl")
        || dir == Path::new("/dev/shm/mxl")
        || dir == Path::new("/dev/shm")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_domain_is_logged_once_per_problem() {
        let mut reported = HashMap::new();
        let path = Path::new("/mxl/cam1");
        let missing = Some("domain_def.json is missing");
        assert_eq!(
            note_problem(&mut reported, path, missing),
            ProblemLog::NotUsable
        );
        assert_eq!(
            note_problem(&mut reported, path, missing),
            ProblemLog::Nothing
        );
        assert_eq!(
            note_problem(&mut reported, path, Some("id: invalid")),
            ProblemLog::NotUsable
        );
        assert_eq!(
            note_problem(&mut reported, path, None),
            ProblemLog::UsableAgain
        );
        assert_eq!(note_problem(&mut reported, path, None), ProblemLog::Nothing);
        assert_eq!(
            note_problem(&mut reported, path, missing),
            ProblemLog::NotUsable
        );
    }

    #[test]
    fn scan_includes_mirror_directories() {
        let root = tempfile::tempdir().unwrap();
        let mirror = root.path().join("mirror-studio");
        std::fs::create_dir_all(&mirror).unwrap();
        std::fs::write(
            mirror.join("domain_def.json"),
            r#"{"id":"3310f209-9351-47c0-b9a2-14c59b6a4c23","label":"Mirror","description":"","tags":{}}"#,
        )
        .unwrap();
        let found = scan_domain_root(root.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].label, "Mirror");
    }

    #[test]
    fn existing_domain_id_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let id = Uuid::parse_str("3310f209-9351-47c0-b9a2-14c59b6a4c23").unwrap();
        std::fs::write(
            dir.path().join("domain_def.json"),
            r#"{"id":"11111111-1111-4111-8111-111111111111","label":"Other","description":"","tags":{}}"#,
        )
        .unwrap();
        let err = ensure_output_domain(dir.path(), id, "Strom", DEFAULT_HISTORY_DURATION_NS);
        assert!(err.is_err());
        let text = std::fs::read_to_string(dir.path().join("domain_def.json")).unwrap();
        assert!(text.contains("11111111-1111-4111-8111-111111111111"));
        assert!(!dir.path().join("options.json").exists());
    }

    #[test]
    fn options_json_is_written_once() {
        let dir = tempfile::tempdir().unwrap();
        let id = Uuid::parse_str("3310f209-9351-47c0-b9a2-14c59b6a4c23").unwrap();
        ensure_output_domain(dir.path(), id, "Strom", 100).unwrap();
        let first = std::fs::read_to_string(dir.path().join("options.json")).unwrap();
        ensure_output_domain(dir.path(), id, "Strom", 999).unwrap();
        let second = std::fs::read_to_string(dir.path().join("options.json")).unwrap();
        assert_eq!(first, second);
        assert!(first.contains("100"));
        let removed = remove_output_domain(dir.path(), &dir.path().join(".."), id);
        assert!(removed.is_ok());
        assert!(!dir.path().exists());
    }

    #[test]
    fn a_domain_in_use_or_of_another_owner_is_kept() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("out");
        let id = Uuid::new_v4();
        ensure_output_domain(&dir, id, "Strom", 100).unwrap();
        let remove = |id| remove_output_domain(&dir, root.path(), id).unwrap();

        remove(Uuid::new_v4());
        assert!(dir.exists(), "another id");

        let inner = dir.join("inner");
        ensure_output_domain(&inner, Uuid::new_v4(), "Other", 100).unwrap();
        remove(id);
        assert!(inner.exists(), "another domain inside");
        fs::remove_dir_all(&inner).unwrap();

        let flow = dir.join(format!("{}.mxl-flow", Uuid::new_v4()));
        fs::create_dir(&flow).unwrap();
        let writer = fs::File::create(flow.join("data")).unwrap();
        writer.lock_shared().unwrap();
        remove(id);
        assert!(dir.exists(), "active writer");

        drop(writer);
        remove(id);
        assert!(!dir.exists());
    }

    #[test]
    fn mxl_root_is_not_deleted() {
        let err = remove_output_domain(
            Path::new("/Volumes/mxl"),
            Path::new("/Volumes/mxl"),
            Uuid::nil(),
        );
        assert!(err.is_err());
    }
}
