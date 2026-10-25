use super::*;

fn prompt(config_root: &Path, workspace: &Path) -> String {
    load_from_roots(Some(config_root), Some(workspace)).unwrap()
}

#[test]
fn managed_instructions_prefer_managed_global_and_expand_shared_repo_rules() {
    let home = tempfile::tempdir().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    for (directory, text) in [
        (".claude", "legacy rule"),
        (".rust-chatbot/.claude", "managed rule"),
    ] {
        let path = home.path().join(directory);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("CLAUDE.md"), text).unwrap();
    }
    std::fs::write(
        workspace.path().join("CLAUDE.md"),
        "@AGENTS.md\n\nClaude rule",
    )
    .unwrap();
    std::fs::write(workspace.path().join("AGENTS.md"), "shared rule").unwrap();
    let result = prompt(home.path(), workspace.path());
    assert_eq!(
        result,
        "managed rule\n\nshared rule\n\nClaude rule"
    );
    assert!(!result.contains("legacy rule"));
}

#[test]
fn managed_instructions_fall_back_to_legacy_and_bound_import_cycles() {
    let home = tempfile::tempdir().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    std::fs::write(home.path().join(".claude/CLAUDE.md"), "legacy rule").unwrap();
    std::fs::write(workspace.path().join("CLAUDE.md"), "@AGENTS.md").unwrap();
    std::fs::write(
        workspace.path().join("AGENTS.md"),
        "shared rule\n@CLAUDE.md",
    )
    .unwrap();
    let result = prompt(home.path(), workspace.path());
    assert!(result.contains("legacy rule"));
    assert_eq!(result.matches("shared rule").count(), 1);
    assert!(!result.contains("@CLAUDE.md"));
}

#[test]
fn managed_instructions_keep_code_examples_and_missing_imports_literal() {
    let home = tempfile::tempdir().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    std::fs::write(
        workspace.path().join("CLAUDE.md"),
        "```text\n@AGENTS.md\n```\n@missing.md",
    )
    .unwrap();
    std::fs::write(workspace.path().join("AGENTS.md"), "must not expand").unwrap();
    let result = prompt(home.path(), workspace.path());
    assert_eq!(result, "```text\n@AGENTS.md\n```\n@missing.md");
}

#[test]
fn managed_instructions_expand_only_four_import_levels() {
    let home = tempfile::tempdir().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    std::fs::write(workspace.path().join("CLAUDE.md"), "@level1.md").unwrap();
    for level in 1..=5 {
        std::fs::write(
            workspace.path().join(format!("level{level}.md")),
            format!("level {level}\n@level{}.md", level + 1),
        )
        .unwrap();
    }
    let result = prompt(home.path(), workspace.path());
    assert!(result.contains("level 4"));
    assert!(!result.contains("level 5"));
}

#[test]
fn instruction_resolution_requires_a_regular_in_scope_file() {
    let outside = tempfile::tempdir().unwrap();
    let scope = outside.path().join("scope");
    std::fs::create_dir(&scope).unwrap();
    let file = outside.path().join("example.md");
    std::fs::write(&file, "example").unwrap();
    let root = scope.canonicalize().unwrap();
    assert_eq!(
        scoped_instruction_path(&file, &root).unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let permitted_root = outside.path().canonicalize().unwrap();
    assert!(scoped_instruction_path(&file, &permitted_root).is_ok());
    assert!(scoped_instruction_path(&scope, &permitted_root).is_err());
}
