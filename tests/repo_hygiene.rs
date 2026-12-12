//! Repository hygiene: what `Test-PublicRepo.ps1` checked in 1.x, as a test every build runs.
//! Tracked files must not carry machine paths, private emails or secrets, and relative
//! Markdown links must resolve.
use std::{path::Path, process::Command};

fn tracked() -> Vec<String> {
    let out = Command::new("git").args(["ls-files", "-z"]).current_dir(env!("CARGO_MANIFEST_DIR")).output().expect("git runs");
    assert!(out.status.success(), "git ls-files failed");
    String::from_utf8(out.stdout).unwrap().split('\0').filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

fn text_files() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    tracked()
        .into_iter()
        .filter(|f| [".rs", ".toml", ".md", ".yml", ".yaml", ".json", ".svg", ".txt"].iter().any(|e| f.ends_with(e)))
        .filter_map(|f| std::fs::read_to_string(root.join(&f)).ok().map(|t| (f, t)))
        .collect()
}

#[test]
fn no_forbidden_file_types_are_tracked() {
    let bad = [".env", ".pfx", ".p12", ".pem", ".key", ".reg", ".log", ".zip", ".pdb"];
    let hits: Vec<String> = tracked().into_iter().filter(|f| bad.iter().any(|b| f.ends_with(b)) || f.starts_with("target/")).collect();
    assert!(hits.is_empty(), "forbidden files tracked: {hits:?}");
}

#[test]
fn no_machine_paths_emails_or_secrets() {
    let me = file!().replace('\\', "/");
    let mut hits = Vec::new();
    for (name, text) in text_files() {
        if me.ends_with(&name) {
            continue;
        }
        let lower = text.to_lowercase();
        // A user's profile folder, written either way.
        if lower.contains(&["c:", "\\users\\"].concat()) || lower.contains(&["c:", "/users/"].concat()) {
            hits.push(format!("{name}: user profile path"));
        }
        if text.contains(&["BEGIN ", "PRIVATE KEY"].concat()) {
            hits.push(format!("{name}: private key"));
        }
        for prefix in ["ghp_", "gho_", "ghs_", "github_pat_"] {
            if let Some(i) = text.find(prefix)
                && text[i + prefix.len()..].chars().take(20).filter(char::is_ascii_alphanumeric).count() == 20
            {
                hits.push(format!("{name}: token"));
            }
        }
        for word in text.split(|c: char| c.is_whitespace() || "<>()[]\"'`,;".contains(c)) {
            if let Some((user, host)) = word.split_once('@')
                && !user.is_empty()
                && host.contains('.')
                && !host.ends_with("anthropic.com")
                && !host.ends_with("users.noreply.github.com")
                && !host.starts_with("example.")
                && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            {
                hits.push(format!("{name}: email address"));
            }
        }
    }
    assert!(hits.is_empty(), "{hits:#?}");
}

#[test]
fn relative_markdown_links_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut broken = Vec::new();
    for (name, text) in text_files().into_iter().filter(|(n, _)| n.ends_with(".md")) {
        let dir = root.join(&name).parent().unwrap().to_path_buf();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("](") {
            rest = &rest[i + 2..];
            let Some(end) = rest.find(')') else { break };
            let target = rest[..end].split('#').next().unwrap_or("");
            rest = &rest[end..];
            if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            if !dir.join(target).exists() {
                broken.push(format!("{name}: {target}"));
            }
        }
    }
    assert!(broken.is_empty(), "{broken:#?}");
}
