use crate::session::ProviderSession;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(super) fn load_claude_md_instructions(session: Option<&ProviderSession>) -> Option<String> {
    let config_root = std::env::var_os("HOME").map(PathBuf::from);
    let workspace = session
        .and_then(|session| session.working_dir.as_deref())
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok());
    load_from_roots(config_root.as_deref(), workspace.as_deref())
}

fn load_from_roots(config_root: Option<&Path>, workspace: Option<&Path>) -> Option<String> {
    let mut paths = Vec::new();
    if let Some(config_root) = config_root {
        let managed = config_root.join(".rust-chatbot/.claude");
        let directory = if managed.join("CLAUDE.md").is_file() {
            managed
        } else {
            config_root.join(".claude")
        };
        paths.push((directory.join("CLAUDE.md"), directory));
    }
    if let Some(workspace) = workspace {
        paths.push((workspace.join("CLAUDE.md"), workspace.to_path_buf()));
        paths.push((workspace.join(".claude/CLAUDE.md"), workspace.to_path_buf()));
    }

    let mut sections = Vec::new();
    let mut seen = HashSet::new();
    for (path, root) in paths {
        let Ok(root) = root.canonicalize() else {
            continue;
        };
        let Ok(content) = read_instruction_file(&path, &root, 0, &mut seen) else {
            continue;
        };
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            sections.push(trimmed.to_string());
        }
    }
    (!sections.is_empty()).then(|| sections.join("\n\n"))
}

fn scoped_instruction_path(path: &Path, root: &Path) -> std::io::Result<PathBuf> {
    let canonical = path.canonicalize()?;
    if !canonical.starts_with(root) || !canonical.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "expected a regular instruction file inside the configured directory",
        ));
    }
    Ok(canonical)
}

// Bound recursive standalone @path imports, including cycles. Imports inside
// fenced code examples remain literal. Unreadable imports retain their text.
fn read_instruction_file(
    path: &Path,
    root: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
) -> std::io::Result<String> {
    let canonical = scoped_instruction_path(path, root)?;
    if seen.contains(&canonical) {
        return Ok(String::new());
    }
    let content = std::fs::read_to_string(&canonical)?;
    seen.insert(canonical.clone());
    let mut lines = Vec::new();
    let mut fence: Option<char> = None;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let marker = trimmed.chars().next().unwrap();
            if fence == Some(marker) {
                fence = None;
            } else if fence.is_none() {
                fence = Some(marker);
            }
            lines.push(line.to_string());
            continue;
        }
        if fence.is_none() {
            if let Some(import) = trimmed
                .strip_prefix('@')
                .filter(|p| !p.is_empty() && !p.contains(char::is_whitespace))
            {
                if depth < 4 {
                    let target = canonical.parent().unwrap().join(import);
                    if let Ok(expanded) = read_instruction_file(&target, root, depth + 1, seen) {
                        lines.push(expanded);
                        continue;
                    }
                }
            }
        }
        lines.push(line.to_string());
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
#[path = "instruction_tests.rs"]
mod instruction_tests;
