//! Auto-record durable failure lessons under `.brief-map/decisions/`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

/// When validate/gate fails, write a stable lesson file so the next agent session sees it.
///
/// - No-op when `errors` is empty.
/// - Disabled when `REPO_BRIEF_DISABLE_AUTO_LESSONS` is set.
/// - Stable path `auto-{kind}-{hash}.md` so the same failure does not flood the directory.
pub fn maybe_record_failure_lesson(
    root: &Path,
    kind: &str,
    errors: &[String],
) -> Option<String> {
    if errors.is_empty() {
        return None;
    }
    if std::env::var_os("REPO_BRIEF_DISABLE_AUTO_LESSONS").is_some() {
        return None;
    }

    let fingerprint = fingerprint(errors);
    let relative = format!(".brief-map/decisions/auto-{kind}-{fingerprint}.md");
    let target = root.join(&relative);
    if target.is_file() {
        return Some(relative);
    }

    let title = format!("Auto lesson: {kind} failed");
    let bullets = errors
        .iter()
        .take(12)
        .map(|error| format!("- {error}"))
        .collect::<Vec<_>>()
        .join("\n");
    let content = format!(
        "# {title}\n\n## Rationale\nRecorded automatically after `{kind}` reported errors:\n\n{bullets}\n\n## Source references\n- `repo-brief {kind}`\n"
    );

    if let Some(parent) = target.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return None;
    }
    if std::fs::write(&target, content).is_err() {
        return None;
    }
    prune_auto_lessons(root, 12);
    Some(relative)
}

/// Keep only the newest `keep` auto-*.md failure lessons.
pub fn prune_auto_lessons(root: &Path, keep: usize) {
    let dir = root.join(".brief-map/decisions");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let mut autos = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("auto-") || !name.ends_with(".md") {
                return None;
            }
            let path = entry.path();
            let modified = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()?;
            Some((modified, path))
        })
        .collect::<Vec<_>>();
    if autos.len() <= keep {
        return;
    }
    autos.sort_by(|left, right| right.0.cmp(&left.0));
    for (_, path) in autos.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}

fn fingerprint(errors: &[String]) -> String {
    let mut hasher = DefaultHasher::new();
    for error in errors {
        error.hash(&mut hasher);
    }
    format!("{:08x}", hasher.finish() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn records_once_for_same_errors() {
        let root = std::env::temp_dir().join(format!(
            "repo-brief-auto-lesson-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let errors = vec!["boundary violation: a -> b".to_owned()];
        let first = maybe_record_failure_lesson(&root, "validate", &errors).expect("written");
        assert!(root.join(&first).is_file());
        let second = maybe_record_failure_lesson(&root, "validate", &errors).expect("existing");
        assert_eq!(first, second);
        let count = fs::read_dir(root.join(".brief-map/decisions"))
            .unwrap()
            .count();
        assert_eq!(count, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_when_no_errors() {
        let root = std::env::temp_dir().join(format!(
            "repo-brief-auto-lesson-empty-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        assert!(maybe_record_failure_lesson(&root, "gate", &[]).is_none());
        let _ = fs::remove_dir_all(&root);
    }
}
