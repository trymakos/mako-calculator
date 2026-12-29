//! Everything the calculator shows must come from its local catalog, so it can be said in
//! another language. This reads the app and core sources and fails on words written outside
//! `i18n.rs`.

use std::path::{Path, PathBuf};

const ID_PREFIXES: [&str; 10] = [
    "btn-", "key-", "menu-", "prog-", "sci-", "history-", "display-", "calc-", "keypad-",
    "sidebar-",
];

/// Technical formats that read the same in every language.
const TECHNICAL_FORMATS: [&str; 2] = ["{} U+{:04X}", "{} 0x{:02X}"];

/// Technical literals that read the same in every language.
const TECHNICAL_LITERALS: [&str; 2] = ["0x", "0X"];

/// Canonical tokens produced by `calc-core` and localized by the app before display.
const CORE_CANONICAL_TOKENS: [&str; 6] = ["AND", "OR", "XOR", "NOR", "Mod", "CTL"];

/// Math notation whose alphabetic tokens read the same in every language.
const NOTATION_WORDS: [&str; 13] = [
    "x",
    "y",
    "e",
    "ln",
    "log",
    "EE",
    "\u{02b8}",
    "\u{02e3}",
    "\u{1d67}",
    "x\u{02b8}",
    "y\u{02e3}",
    "e\u{02e3}",
    "log\u{1d67}",
];

#[test]
fn all_user_facing_text_comes_from_the_catalog() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let app_src = manifest.join("src");
    let core_src = manifest.join("..").join("calc-core").join("src");
    let mut loose = Vec::new();
    for (src, in_core) in [(app_src, false), (core_src, true)] {
        let mut files = Vec::new();
        rust_files(&src, &mut files);
        files.sort();
        for file in files {
            let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !in_core && (name == "i18n.rs" || name == "main.rs") {
                continue;
            }
            let code = std::fs::read_to_string(&file).expect("read source");
            let relative = file.strip_prefix(&src).unwrap_or(&file).display();
            for (line, text) in loose_texts(&code, in_core) {
                loose.push(format!("{relative}:{line}: {text:?}"));
            }
        }
    }

    assert!(
        loose.is_empty(),
        "text outside the catalog; add fields to src/i18n.rs (EN_US and PT_BR) and read them via strings(ctx.locale):\n{}",
        loose.join("\n")
    );
}

#[test]
fn guard_flags_loose_words_and_allows_ids_shortcuts_and_notation() {
    let code = r#"
        // "Commented words" are not shown.
        let a = "2nd";
        let b = "HEX";
        let c = "Hello";
        let d = "btn-history";
        let e = "Ctrl+C";
        let f = "x²";
        let g = "log₁₀";
        let h = "e";
        let i = "{} U+{:04X}";
        let j = "00";
    "#;
    let found: Vec<String> = loose_texts(code, false)
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(found, ["2nd", "HEX", "Hello"]);
}

#[test]
fn guard_allows_core_canonical_tokens_and_internal_formats_only_in_core() {
    let core = r#"
        const A: &str = "AND";
        const B: &str = "CTL";
        const F: &str = "{expr} =";
        const H: &str = "0X";
        const E: &str = "Error";
        const L: &str = "Hello";
    "#;
    let found: Vec<String> = loose_texts(core, true)
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(found, ["Error", "Hello"]);

    let app = r#"
        const A: &str = "AND";
        const B: &str = "CTL";
    "#;
    let app_found: Vec<String> = loose_texts(app, false)
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(app_found, ["AND", "CTL"]);
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read source directory") {
        let path = entry.expect("read directory entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

fn loose_texts(code: &str, in_core: bool) -> Vec<(usize, String)> {
    let code = code.replace("\r\n", "\n");
    let code = code.split("#[cfg(test)]\n").next().unwrap_or_default();
    literals(code)
        .into_iter()
        .filter(|(_, text)| !is_allowed(text, in_core))
        .map(|(start, text)| (code[..start].matches('\n').count() + 1, text))
        .collect()
}

fn is_allowed(text: &str, in_core: bool) -> bool {
    if in_core
        && (text.contains('{') || text.contains('}') || CORE_CANONICAL_TOKENS.contains(&text))
    {
        return true;
    }
    if text.chars().count() <= 1 || !text.chars().any(char::is_alphabetic) {
        return true;
    }
    if TECHNICAL_LITERALS.contains(&text) {
        return true;
    }
    if ID_PREFIXES.iter().any(|prefix| text.starts_with(prefix)) {
        return true;
    }
    if ["Ctrl+", "Shift+", "Alt+", "Win+"]
        .iter()
        .any(|prefix| text.starts_with(prefix))
    {
        return true;
    }
    if TECHNICAL_FORMATS.contains(&text) {
        return true;
    }
    notation(text)
}

fn notation(text: &str) -> bool {
    let mut seen = false;
    for word in text.split(|ch: char| !ch.is_alphabetic()) {
        if word.is_empty() {
            continue;
        }
        if !NOTATION_WORDS.contains(&word) {
            return false;
        }
        seen = true;
    }
    seen
}

/// Every string literal of `code` and where it starts.
fn literals(code: &str) -> Vec<(usize, String)> {
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &code[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if let Some(raw) = rest.strip_prefix("r#\"") {
            let end = raw.find("\"#").unwrap_or(raw.len());
            found.push((at, raw[..end].to_string()));
            at += 3 + end + 2;
        } else if let Some(raw) = rest.strip_prefix("r\"") {
            let end = raw.find('"').unwrap_or(raw.len());
            found.push((at, raw[..end].to_string()));
            at += 2 + end + 1;
        } else if rest.starts_with("'\"'") || rest.starts_with("'\\\"'") {
            at += 1 + rest[1..].find('\'').unwrap_or(0) + 1;
        } else if bytes[at] == b'"' {
            let mut end = 1;
            while end < rest.len() && rest.as_bytes()[end] != b'"' {
                end += if rest.as_bytes()[end] == b'\\' { 2 } else { 1 };
            }
            let end = end.min(rest.len());
            found.push((at, rest[1..end].to_string()));
            at += end + 1;
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}
