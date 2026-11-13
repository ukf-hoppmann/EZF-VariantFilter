//! Checks the mechanically checkable rules of `docs/development/architecture.md`:
//! R-LAYER-1/2 (import direction), R-LAYER-3 (model files do not use contract types), R-ERR-3 (no panics in production code) and
//! R-CONC-3 (no process-wide state).
//!
//! The checks read the source files under `src/`. Production code of a file is
//! everything before its first `#[cfg(test)]` line; inline test modules sit at
//! the end of their files. Comment lines are ignored.

use std::{ collections::BTreeSet, fs, path::{ Path, PathBuf } };

const MODULES: [&str; 5] = ["Api", "Adapters", "Application", "Domain", "Support"];
const SDK: &str = "SDK";

/// Allowed references per owner (R-LAYER-1, R-LAYER-2).
fn allowed(owner: &str) -> &'static [&'static str] {
    match owner {
        "lib" => &["Api", "Application", SDK],
        "Api" => &["Api", "Application", "Domain", "Adapters", SDK],
        "Application" => &["Application", "Domain"],
        "Adapters" => &["Adapters", "Application", "Domain", "Support", SDK],
        "Domain" => &["Domain"],
        "Support" => &["Support"],
        other => panic!("unknown module owner {other}"),
    }
}

struct SourceFile {
    path: PathBuf,
    owner: String,
    /// (line number, code) of production lines without comment lines.
    lines: Vec<(usize, String)>,
}

fn source_files() -> Vec<SourceFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let relative = path.strip_prefix(&root).expect("collected below src");
            let owner = match relative.components().count() {
                1 => "lib".to_owned(),
                _ => relative.components().next().expect("checked count")
                    .as_os_str().to_string_lossy().into_owned(),
            };
            let text = fs::read_to_string(&path).expect("source file is readable");
            let lines = text
                .lines()
                .enumerate()
                .take_while(|(_, line)| line.trim() != "#[cfg(test)]")
                .filter(|(_, line)| !line.trim_start().starts_with("//"))
                .map(|(index, line)| (index + 1, line.to_owned()))
                .collect();
            SourceFile { path, owner, lines }
        })
        .collect()
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("source directory is readable") {
        let path = entry.expect("directory entry is readable").path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// Modules and the SDK referenced by one line of code.
fn references(line: &str) -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    for module in MODULES {
        let pattern = format!("{module}::");
        let mut rest = line;
        while let Some(position) = rest.find(&pattern) {
            let before = rest[..position].chars().next_back();
            if !before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                found.insert(module);
            }
            rest = &rest[position + pattern.len()..];
        }
    }
    if line.contains("PluginContracts") || line.contains("DatabaseContracts") {
        found.insert(SDK);
    }
    found
}

fn report(violations: &[String], rule: &str) {
    assert!(violations.is_empty(), "{rule} violated:\n{}", violations.join("\n"));
}

#[test]
fn imports_follow_the_layer_table() {
    let mut violations = Vec::new();
    for file in source_files() {
        let allowed = allowed(&file.owner);
        for (number, line) in &file.lines {
            for reference in references(line) {
                if !allowed.contains(&reference) {
                    violations.push(format!(
                        "{}:{number}: {} must not reference {reference}",
                        file.path.display(),
                        file.owner
                    ));
                }
            }
        }
    }
    report(&violations, "R-LAYER-1/R-LAYER-2");
}

/// Contract files inside `Domain`; every other `Domain` file is a model/rule file.
const CONTRACT_FILES: [&str; 2] = ["SnvFilter.rs", "SnvLoad.rs"];

#[test]
fn domain_rule_files_do_not_use_contract_types() {
    let mut violations = Vec::new();
    for file in source_files().into_iter().filter(|file| file.owner == "Domain") {
        let name = file.path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        if name == "mod.rs" || CONTRACT_FILES.contains(&name) {
            continue;
        }
        for (number, line) in &file.lines {
            for contract in ["SnvFilter", "SnvLoad"] {
                if line.contains(contract) {
                    violations.push(format!("{}:{number}: references {contract}", file.path.display()));
                }
            }
        }
    }
    report(&violations, "R-LAYER-3");
}

#[test]
fn production_code_does_not_panic() {
    const FORBIDDEN: [&str; 4] = [".unwrap()", "panic!(", "todo!(", "unimplemented!("];
    let mut violations = Vec::new();
    for file in source_files() {
        for (number, line) in &file.lines {
            for forbidden in FORBIDDEN {
                if line.contains(forbidden) {
                    violations.push(format!("{}:{number}: {forbidden}", file.path.display()));
                }
            }
        }
    }
    report(&violations, "R-ERR-3");
}

#[test]
fn no_process_wide_state() {
    const FORBIDDEN: [&str; 5] = ["OnceLock", "OnceCell", "thread_local!", "lazy_static!", "static mut "];
    let mut violations = Vec::new();
    for file in source_files() {
        for (number, line) in &file.lines {
            let trimmed = line.trim_start();
            let static_lock = (trimmed.starts_with("static ") || trimmed.starts_with("pub static "))
                && (line.contains("Mutex") || line.contains("RwLock") || line.contains("Atomic"));
            for forbidden in FORBIDDEN {
                if line.contains(forbidden) {
                    violations.push(format!("{}:{number}: {forbidden}", file.path.display()));
                }
            }
            if static_lock {
                violations.push(format!("{}:{number}: static with interior mutability", file.path.display()));
            }
        }
    }
    report(&violations, "R-CONC-3");
}

#[test]
fn every_source_file_belongs_to_a_known_module() {
    for file in source_files() {
        assert!(
            file.owner == "lib" || MODULES.contains(&file.owner.as_str()),
            "{} lies outside the modules of the layer table",
            file.path.display()
        );
    }
}
