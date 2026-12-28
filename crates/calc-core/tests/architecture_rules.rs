use std::fs;
use std::path::{Path, PathBuf};

const MAX_LINES: usize = 500;
const FORBIDDEN_DEPS: &[&str] = &[
    "windows",
    "windows-sys",
    "winapi",
    "wayland-client",
    "x11rb",
    "wgpu",
    "tiny-skia",
    "softbuffer",
    "winit",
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
    let mut files = Vec::new();
    walk_files(&workspace_root(), &mut files);
    let mut violations = Vec::new();
    for manifest in files
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml"))
    {
        let text = fs::read_to_string(&manifest).expect("read Cargo.toml");
        for line in text.lines() {
            let trimmed = line.trim_start();
            for dep in FORBIDDEN_DEPS {
                if let Some(rest) = trimmed.strip_prefix(dep)
                    && rest.trim_start().starts_with('=')
                {
                    violations.push(format!(
                        "{}: forbidden direct dep `{dep}`",
                        manifest.display()
                    ));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Forbidden dependencies found:\n{}",
        violations.join("\n")
    );
}

#[test]
fn no_relative_sdk_path_in_cargo_toml() {
    let root_toml = workspace_root().join("Cargo.toml");
    let text = fs::read_to_string(&root_toml).expect("read root Cargo.toml");
    assert!(
        !text.contains("../mako-sdk"),
        "Root Cargo.toml must depend on mako-sdk via git (use gitignored .cargo/config.toml [patch] locally)"
    );
}
