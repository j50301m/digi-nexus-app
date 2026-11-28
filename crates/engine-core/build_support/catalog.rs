use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Fragment {
    path: PathBuf,
    source: String,
}

struct Assembly {
    source: String,
    mapping: String,
}

fn read_text(path: &Path) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!("{}: expected a regular file", path.display()));
    }
    let source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if source.trim().is_empty()
        || source.contains('\r')
        || source.starts_with('\u{feff}')
        || !source.ends_with('\n')
    {
        return Err(format!(
            "{}: expected nonempty UTF-8, LF lines and a final newline",
            path.display()
        ));
    }
    Ok(source)
}

fn fragments(root: &Path, directory: &Path) -> Result<Vec<Fragment>, String> {
    let dir = root.join(directory);
    let metadata = fs::symlink_metadata(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(format!("{}: expected a regular directory", dir.display()));
    }
    let manifest = read_text(&dir.join("order.txt"))?;
    let mut names = BTreeSet::new();
    let mut result = Vec::new();
    for name in manifest.lines() {
        if !name.ends_with(".inc")
            || name.len() <= 4
            || !name[..name.len() - 4]
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        {
            return Err(format!("{}: invalid fragment name {name:?}", dir.display()));
        }
        if !names.insert(name.to_owned()) {
            return Err(format!("{}: duplicate fragment {name}", dir.display()));
        }
        let path = directory.join(name);
        result.push(Fragment {
            source: read_text(&root.join(&path))?,
            path,
        });
    }
    let mut inventory = BTreeSet::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| format!("{}: non-UTF-8 directory entry", dir.display()))?;
        if name != "order.txt" {
            inventory.insert(name);
        }
    }
    if inventory != names {
        return Err(format!(
            "{}: manifest/inventory mismatch; unlisted: {:?}; missing: {:?}",
            dir.display(),
            inventory.difference(&names).collect::<Vec<_>>(),
            names.difference(&inventory).collect::<Vec<_>>()
        ));
    }
    Ok(result)
}

fn assemble(fragments: &[Fragment], macro_name: &str) -> Assembly {
    let mut source = format!("{macro_name}! {{\n");
    let mut mapping = String::from("catalog-sources-v1\n");
    let mut start = 2;
    for fragment in fragments {
        let lines = fragment.source.bytes().filter(|b| *b == b'\n').count();
        mapping.push_str(&format!(
            "{start}\t{}\t{}\n",
            start + lines - 1,
            fragment.path.display()
        ));
        source.push_str(&fragment.source);
        start += lines;
    }
    source.push_str("}\n");
    Assembly { source, mapping }
}

fn check_syntax(
    root: &Path,
    fragments: &[Fragment],
    glue: &Path,
    name: &str,
    out: &Path,
) -> Result<(), String> {
    let glue = read_text(&root.join(glue))?;
    let matchers: Vec<_> = glue
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_suffix(" => {").filter(|s| s.starts_with('(')))
        .collect();
    let [matcher] = matchers.as_slice() else {
        return Err(format!("{name}: expected one original macro matcher"));
    };
    let header = format!(
        "macro_rules! {name} {{ {matcher} => {{ const _: () = assert!(!stringify!($($module)*).is_empty(), \"empty catalog fragment\"); }}; }}\n{name}! {{\n"
    );
    let path = out.join(format!("{name}_syntax.rs"));
    for fragment in fragments {
        fs::write(&path, format!("{header}{}}}\n", fragment.source)).map_err(|e| e.to_string())?;
        let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .args([
                "--edition=2024",
                "--crate-type=lib",
                "--emit=metadata",
                "--error-format=short",
            ])
            .arg(&path)
            .arg("-o")
            .arg(out.join(format!("{name}_syntax.rmeta")))
            .output()
            .map_err(|e| format!("{name}: cannot run Rust syntax check: {e}"))?;
        if !output.status.success() {
            let diagnostics = String::from_utf8_lossy(&output.stderr);
            let prefix = format!("{}:", path.display());
            let mapped = diagnostics
                .lines()
                .map(|message| {
                    if let Some(rest) = message.strip_prefix(&prefix)
                        && let Some((number, detail)) = rest.split_once(':')
                        && let Ok(number) = number.parse::<usize>()
                    {
                        return format!(
                            "{}:{}:{detail}",
                            root.join(&fragment.path).display(),
                            number.saturating_sub(2).max(1)
                        );
                    }
                    message.to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n");
            return Err(format!(
                "{name}: incomplete or invalid catalog fragment in {}\n{mapped}",
                root.join(&fragment.path).display()
            ));
        }
    }
    Ok(())
}

pub fn generate(
    root: &Path,
    directory: &Path,
    glue: &Path,
    macro_name: &str,
    out: &Path,
) -> Result<(), String> {
    println!("cargo:rerun-if-changed={}", root.join(directory).display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join(directory).join("order.txt").display()
    );
    println!("cargo:rerun-if-changed={}", root.join(glue).display());
    let fragments = fragments(root, directory)?;
    for fragment in &fragments {
        println!(
            "cargo:rerun-if-changed={}",
            root.join(&fragment.path).display()
        );
    }
    check_syntax(root, &fragments, glue, macro_name, out)?;
    let assembly = assemble(&fragments, macro_name);
    let target = out.join(format!("{macro_name}_catalog_data.rs"));
    fs::write(&target, assembly.source).map_err(|e| e.to_string())?;
    fs::write(target.with_extension("sources.tsv"), assembly.mapping).map_err(|e| e.to_string())?;
    Ok(())
}
