use std::fs;
use std::path::{Path, PathBuf};

const MAX_LINES: usize = 500;
const FORBIDDEN_DEPS: &[&str] = &[
    "windows",
    "windows-sys",
    "windows_sys",
    "winapi",
    "wayland-client",
    "x11rb",
    "wgpu",
    "tiny-skia",
    "softbuffer",
    "winit",
    "arboard",
];
const SDK_DEPS: [&str; 5] = [
    "mako-core",
    "mako-theme",
    "mako-ui",
    "mako-platform",
    "mako-test",
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("calc-core lives under <workspace>/crates/calc-core")
        .to_path_buf()
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| n == "target" || n == ".git")
            {
                continue;
            }
            walk_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn manifest_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk_files(&workspace_root(), &mut files);
    files
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|n| n == "Cargo.toml"))
        .collect()
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (index, ch) in line.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..index],
            _ => {}
        }
    }
    line
}

fn dependency_table_info(header: &str) -> (bool, Vec<String>) {
    let inner = header.trim().trim_start_matches('[').trim_end_matches(']');
    let parts: Vec<&str> = inner
        .split('.')
        .map(|part| part.trim().trim_matches(|ch| ch == '\'' || ch == '"'))
        .collect();
    let in_dependency_table = parts.iter().any(|part| {
        matches!(
            *part,
            "dependencies" | "dev-dependencies" | "build-dependencies"
        )
    });
    let mut tokens = Vec::new();
    if in_dependency_table {
        for part in parts {
            if FORBIDDEN_DEPS.contains(&part) {
                tokens.push(part.to_string());
            }
        }
    }
    (in_dependency_table, tokens)
}

/// Tokens from dependency tables that name a forbidden crate (key, alias package, or workspace key).
fn forbidden_tokens_in_manifest(text: &str) -> Vec<String> {
    let mut in_dependency_table = false;
    let mut found = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            let (in_deps, header_tokens) = dependency_table_info(line);
            in_dependency_table = in_deps;
            found.extend(header_tokens);
            continue;
        }
        if !in_dependency_table {
            continue;
        }
        for token in line.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'))
        {
            if FORBIDDEN_DEPS.contains(&token) {
                found.push(token.to_string());
            }
        }
    }
    found
}

#[test]
fn no_rust_file_exceeds_500_lines() {
    let mut files = Vec::new();
    walk_files(&workspace_root(), &mut files);
    let mut violations = Vec::new();
    for file in files
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
    {
        let lines = fs::read_to_string(&file).expect("read .rs").lines().count();
        if lines > MAX_LINES {
            violations.push(format!("{} ({lines} > {MAX_LINES})", file.display()));
        }
    }
    assert!(
        violations.is_empty(),
        "Files over {MAX_LINES} lines:\n{}",
        violations.join("\n")
    );
}

#[test]
fn all_crates_forbid_unsafe_code() {
    let crates_dir = workspace_root().join("crates");
    let mut files = Vec::new();
    walk_files(&crates_dir, &mut files);
    let mut missing = Vec::new();
    for entry in files.into_iter().filter(|p| {
        p.file_name()
            .is_some_and(|n| n == "lib.rs" || n == "main.rs")
    }) {
        let text = fs::read_to_string(&entry).expect("read crate root");
        if !text.contains("#![forbid(unsafe_code)]") {
            missing.push(entry.display().to_string());
        }
    }
    assert!(
        missing.is_empty(),
        "Missing #![forbid(unsafe_code)]:\n{}",
        missing.join("\n")
    );
}

#[test]
fn no_forbidden_os_or_raw_render_dependencies() {
    let mut violations = Vec::new();
    for manifest in manifest_files() {
        let text = fs::read_to_string(&manifest).expect("read Cargo.toml");
        let found = forbidden_tokens_in_manifest(&text);
        if !found.is_empty() {
            violations.push(format!("{}: {}", manifest.display(), found.join(", ")));
        }
    }
    assert!(
        violations.is_empty(),
        "Forbidden dependencies found:\n{}",
        violations.join("\n")
    );
}

#[test]
fn dependency_gate_catches_renamed_workspace_and_inline_forms() {
    let sample = r#"
        [dependencies]
        renamed = { package = "windows-sys", version = "0.61" }
        winapi.workspace = true
        windows_sys.workspace = true
        arboard = "3.7"
        ordinary = "1"

        [features]
        default = ["windows"]
    "#;
    let found = forbidden_tokens_in_manifest(sample);
    assert!(found.contains(&"windows-sys".to_string()));
    assert!(found.contains(&"winapi".to_string()));
    assert!(found.contains(&"windows_sys".to_string()));
    assert!(found.contains(&"arboard".to_string()));
    assert!(!found.contains(&"ordinary".to_string()));
    assert!(
        !found.contains(&"windows".to_string()),
        "a feature name outside dependency tables must not trip the gate"
    );

    let target = r#"
        [target.'cfg(windows)'.dependencies]
        win = { package = "winit", version = "0.30" }
    "#;
    assert!(forbidden_tokens_in_manifest(target).contains(&"winit".to_string()));

    let subtables = r#"
        [target.'cfg(windows)'.dev-dependencies]
        winapi = "0.3"
        [dependencies.windows-sys]
        version = "0.61"
        [target.'cfg(windows)'.dependencies.winapi]
        version = "0.3"
        [workspace.dependencies.arboard]
        version = "3.7"
        [target.'cfg(windows)'.build-dependencies]
        softbuffer = "0.4"
    "#;
    let found = forbidden_tokens_in_manifest(subtables);
    for dep in ["winapi", "windows-sys", "arboard", "softbuffer"] {
        assert!(
            found.contains(&dep.to_string()),
            "{dep} was not caught in subtable/target forms: {found:?}"
        );
    }
}

#[test]
fn no_relative_sdk_path_in_cargo_toml() {
    let mut violations = Vec::new();
    for manifest in manifest_files() {
        let text = fs::read_to_string(&manifest).expect("read Cargo.toml");
        if text.contains("../mako-sdk") {
            violations.push(manifest.display().to_string());
        }
    }
    assert!(
        violations.is_empty(),
        "Cargo.toml must depend on mako-sdk via git, never a relative path (use gitignored .cargo/config.toml [patch] locally):\n{}",
        violations.join("\n")
    );
}

#[test]
fn sdk_dependencies_are_tag_pinned() {
    let root_toml = workspace_root().join("Cargo.toml");
    let text = fs::read_to_string(&root_toml).expect("read root Cargo.toml");
    let mut tags = std::collections::BTreeSet::new();
    for dep in SDK_DEPS {
        let prefix = format!("{dep} = ");
        let line = text
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("{dep} must be in root [workspace.dependencies]"));
        assert!(
            line.contains("git = \"https://github.com/trymakos/mako-sdk.git\""),
            "{dep} must use the mako-sdk git URL: {line}"
        );
        assert!(
            line.contains("tag = \""),
            "{dep} must be pinned by tag: {line}"
        );
        assert!(
            !line.contains("branch =") && !line.contains("path ="),
            "{dep} must not use a branch or path pin: {line}"
        );
        let tag = line
            .split("tag = \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("tag value");
        tags.insert(tag.to_string());
    }
    assert_eq!(
        tags.len(),
        1,
        "all SDK dependencies must pin the same tag: {tags:?}"
    );
}
