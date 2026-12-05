//! Pure helpers for upgrading installed agent protocol text.

const LEGACY_PROTOCOL_HEADINGS: &[&str] = &["## OKF Repository Protocol", "## repo-brief Protocol"];

/// Upgrade document content to the current protocol section.
///
/// - If a known protocol heading exists and differs, replace that section.
/// - If no heading is present, append the protocol.
/// - Returns `None` when content is already up to date.
pub fn upgrade_protocol_document(content: &str, protocol: &str) -> Option<String> {
    let protocol = normalize_section(protocol);
    if find_protocol_heading(content).is_some() {
        replace_protocol_section(content, &protocol)
    } else {
        let updated = format!("{}\n\n{protocol}\n", content.trim_end());
        (updated != ensure_trailing_newline(content)).then_some(updated)
    }
}

/// Replace an existing protocol section. Returns `None` when missing or unchanged.
pub fn replace_protocol_section(content: &str, protocol: &str) -> Option<String> {
    let protocol = normalize_section(protocol);
    let (start, heading_len) = find_protocol_heading(content)?;
    let after_heading = start + heading_len;
    let section_end = content[after_heading..]
        .find("\n## ")
        .map(|rel| after_heading + rel + 1)
        .unwrap_or(content.len());

    let mut updated = String::with_capacity(content.len() + protocol.len());
    updated.push_str(&content[..start]);
    updated.push_str(&protocol);
    let rest = content[section_end..].trim_start_matches(['\r', '\n']);
    if !rest.is_empty() {
        if !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push('\n');
        updated.push_str(rest);
        if !updated.ends_with('\n') {
            updated.push('\n');
        }
    }

    let current = ensure_trailing_newline(content);
    (updated != current).then_some(updated)
}

/// True when the document's protocol section text differs from `protocol`.
pub fn protocol_section_differs(content: &str, protocol: &str) -> bool {
    replace_protocol_section(content, protocol).is_some()
        || find_protocol_heading(content).is_none()
}

fn find_protocol_heading(content: &str) -> Option<(usize, usize)> {
    LEGACY_PROTOCOL_HEADINGS
        .iter()
        .filter_map(|heading| content.find(heading).map(|start| (start, heading.len())))
        .min_by_key(|(start, _)| *start)
}

fn normalize_section(section: &str) -> String {
    let trimmed = section.trim_end_matches(['\r', '\n']);
    format!("{trimmed}\n")
}

fn ensure_trailing_newline(content: &str) -> String {
    if content.ends_with('\n') {
        content.to_owned()
    } else {
        format!("{content}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW_PROTOCOL: &str =
        "## repo-brief Protocol\n\nRead `.brief-map/lobby.md` if present.\n";
    const OLD_PROTOCOL: &str =
        "## OKF Repository Protocol\n\nThen retrieve repository context.\n";

    #[test]
    fn replaces_stale_protocol_section_preserving_prefix() {
        let current = format!("# Agents\n\nKeep me.\n\n{OLD_PROTOCOL}");
        let updated = upgrade_protocol_document(&current, NEW_PROTOCOL).expect("changed");
        assert!(updated.contains("Keep me."));
        assert!(updated.contains("lobby.md"));
        assert!(updated.contains("## repo-brief Protocol"));
        assert!(!updated.contains("retrieve repository context"));
        assert!(!updated.contains("## OKF Repository Protocol"));
    }

    #[test]
    fn no_ops_when_protocol_already_current() {
        let current = format!("# Agents\n\n{NEW_PROTOCOL}");
        assert!(upgrade_protocol_document(&current, NEW_PROTOCOL).is_none());
    }

    #[test]
    fn appends_when_heading_missing() {
        let current = "# Agents\n\nIntro only.\n";
        let updated = upgrade_protocol_document(current, NEW_PROTOCOL).expect("changed");
        assert!(updated.contains("Intro only."));
        assert!(updated.contains("lobby.md"));
    }

    #[test]
    fn protocol_section_differs_detects_stale_cursor_rule() {
        let stale = format!("---\nalwaysApply: true\n---\n\n{OLD_PROTOCOL}");
        assert!(protocol_section_differs(&stale, NEW_PROTOCOL));
        let fresh = format!("---\nalwaysApply: true\n---\n\n{NEW_PROTOCOL}");
        assert!(!protocol_section_differs(&fresh, NEW_PROTOCOL));
    }
}