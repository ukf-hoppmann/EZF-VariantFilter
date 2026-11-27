//! Checks the mechanically checkable rules of `docs/development/architecture.md`:
//! R-LAYER-1/2 (import direction), R-LAYER-3 (model files do not use contract types), R-ERR-1 (one place for error enums, no catch-all arm in the translation),
//! R-CACHE-1/5/6 (what the sub-caches hold, one place for session data), R-ERR-3 (no panics in production code), R-CONC-3 (no process-wide state) and R-LAYER-4
//! (no tests under `src/`).
//!
//! The checks read the source files under `src/`. Comment lines are ignored.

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

/// The one place of all error enums (R-ERR-1).
const ERROR_FILE: &str = "Domain/Error.rs";

#[test]
fn error_enums_live_only_in_the_one_error_file() {
    let mut violations = Vec::new();
    for file in source_files() {
        if file.path.ends_with(ERROR_FILE) {
            continue;
        }
        for (number, line) in &file.lines {
            let trimmed = line.trim_start();
            let declaration = trimmed.strip_prefix("pub enum ").or_else(|| trimmed.strip_prefix("enum "));
            if let Some(rest) = declaration {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if name.contains("Error") {
                    violations.push(format!("{}:{number}: enum {name} is outside {ERROR_FILE}", file.path.display()));
                }
            }
        }
    }
    report(&violations, "R-ERR-1 (one place for error enums)");
}

#[test]
fn error_translation_has_no_catch_all_arm() {
    let api = source_files()
        .into_iter()
        .find(|file| file.path.ends_with("Api/mod.rs"))
        .expect("Api/mod.rs exists");
    let start = api.lines
        .iter()
        .position(|(_, line)| line.starts_with("pub fn error_response("))
        .expect("error_response exists");
    let body: Vec<&(usize, String)> = api.lines[start..]
        .iter()
        .take_while(|(index, line)| *index == api.lines[start].0 || line != "}")
        .collect();
    let mut violations = Vec::new();
    for (number, line) in body {
        let trimmed = line.trim_start();
        if trimmed.contains("=>") && !trimmed.starts_with("VariantFilterError::") {
            violations.push(format!("{}:{number}: arm is not an entry of VariantFilterError: {trimmed}", api.path.display()));
        }
    }
    report(&violations, "R-ERR-1 (no catch-all arm in error_response)");
}

#[test]
fn the_filtered_and_the_table_view_sub_caches_hold_no_records() {
    // R-CACHE-1, R-CACHE-5 and R-CACHE-6: only ids, identity data and small facts; records are
    // read from the dataset of `raw`. The files of these sub-caches are their entries and their
    // accesses.
    const FORBIDDEN: [&str; 4] = ["SnvRawData", "SnvDataset", "serde_json::Value", "to_value"];
    const CACHES: [&str; 6] = [
        "Application/filtered_cache.rs",
        "Application/table_view_cache.rs",
        "Application/session_cache/filtered.rs",
        "Application/session_cache/table_view.rs",
        "Application/state_cache.rs",
        "Application/session_cache/state.rs",
    ];
    let mut violations = Vec::new();
    let mut found = Vec::new();
    for file in source_files() {
        let Some(cache) = CACHES.iter().find(|cache| file.path.ends_with(cache)) else {
            continue;
        };
        found.push(*cache);
        for (number, line) in &file.lines {
            for forbidden in FORBIDDEN {
                if line.contains(forbidden) {
                    violations.push(format!("{}:{number}: {forbidden}", file.path.display()));
                }
            }
        }
    }
    for cache in CACHES {
        assert!(found.contains(&cache), "{cache} must exist");
    }
    report(&violations, "R-CACHE-1 / R-CACHE-5 / R-CACHE-6");
}

#[test]
fn session_data_is_kept_only_in_the_session_cache() {
    // R-CACHE-6: the map of session entries exists once, inside the session cache module. No
    // other file keeps a map keyed by session or an own lock around one, and the entry type does
    // not leave the module.
    let mut violations = Vec::new();
    for file in source_files() {
        let inside = file.path.components().any(|part| part.as_os_str() == "session_cache");
        for (number, line) in &file.lines {
            let keeps_map = line.contains("Mutex<") && line.contains("HashMap<String");
            let uses_entry = line.contains("SessionEntry") || line.contains("Slot<");
            if !inside && (keeps_map || uses_entry) {
                violations.push(format!("{}:{number}: {}", file.path.display(), line.trim()));
            }
            if inside && line.contains("pub ") && line.contains("SessionEntry") {
                violations.push(format!("{}:{number}: SessionEntry must stay private", file.path.display()));
            }
        }
    }
    report(&violations, "R-CACHE-6");
}

#[test]
fn lookup_data_is_built_only_when_a_dataset_is_loaded() {
    // R-CACHE-4: the lookups of a dataset are built in the load, before `publish`. A filter
    // request, the Api, and the cache only read them.
    let mut violations = Vec::new();
    let mut found = false;
    for file in source_files() {
        let in_load = file.path.ends_with("Application/load.rs");
        for (number, line) in &file.lines {
            if line.contains("SnvLookups::build(") {
                if in_load {
                    found = true;
                } else {
                    violations.push(format!("{}:{number}: SnvLookups::build", file.path.display()));
                }
            }
        }
    }
    assert!(found, "Application/load.rs must build the lookups");
    report(&violations, "R-CACHE-4");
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

#[test]
fn source_files_contain_no_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = Vec::new();
    collect(&root, &mut paths);
    paths.sort();
    let mut violations = Vec::new();
    for path in paths {
        let text = fs::read_to_string(&path).expect("source file is readable");
        for (index, line) in text.lines().enumerate() {
            let code = line.trim();
            if code.starts_with("#[cfg(test)]") || code.starts_with("#[test]") {
                violations.push(format!("{}:{}: {}", path.display(), index + 1, code));
            }
        }
    }
    assert!(violations.is_empty(), "tests belong under tests/, not src/:\n{}", violations.join("\n"));
}
