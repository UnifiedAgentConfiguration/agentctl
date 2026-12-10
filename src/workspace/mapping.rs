use super::state::{lock, save, Link, Workspace};
use crate::config::{canonical, git_source, inside, load, repository_source, Config, SpecSystem};
use crate::{err, Result};
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn remote_matches(target: &Path, expected: &str) -> Result<()> {
    let output = Command::new("git")
        .arg("-C")
        .arg(target)
        .args(["remote", "get-url", "origin"])
        .output()
        .map_err(|e| {
            err(
                11,
                format!("Cannot run Git: {e}. Install Git and ensure it is on PATH."),
            )
        })?;
    if !output.status.success() {
        return Err(err(11, format!("Git checkout {} has no origin remote. Add one with 'git -C {} remote add origin {expected}' or choose the correct checkout.", target.display(), target.display())));
    }
    let actual = String::from_utf8(output.stdout)
        .map_err(|e| err(11, format!("Invalid Git remote output: {e}")))?;
    let expected = git_source(expected)?;
    let actual = git_source(actual.trim())?;
    if expected.repository != actual.repository {
        return Err(err(
            11,
            format!(
                "Git checkout {} has origin '{}', but project.yaml declares '{}'. Correct project.repository or select the matching checkout.",
                target.display(), actual.repository, expected.repository
            ),
        ));
    }
    Ok(())
}

pub(super) fn project_roots(config: &Config, target: &Path) -> Result<Vec<PathBuf>> {
    let mut roots = vec![target.to_path_buf()];
    let mut seen = BTreeSet::from([target.to_path_buf()]);
    if !config.manifest.project.paths.is_empty() {
        for project in &config.manifest.project.paths {
            let relative = crate::config::safe_relative(&project.path, "project path")?;
            let root = canonical(&target.join(relative)).map_err(|e| err(11, format!("Project path '{}' is not available in checkout {}: {} Create the directory or remove the path from project.yaml.", project.path, target.display(), e.message)))?;
            if root == target {
                continue;
            }
            if !inside(&root, target) || !root.is_dir() || !seen.insert(root.clone()) {
                return Err(err(
                    11,
                    format!("Project path '{}' is duplicated, not a directory, or escapes checkout {}. Correct project.paths[].path.", project.path, target.display()),
                ));
            }
            roots.push(root);
        }
    }
    Ok(roots)
}

pub(super) fn links(config: &Config, roots: &[PathBuf], target: &Path) -> Result<Vec<Link>> {
    let mut result = Vec::new();
    for root in roots {
        for (name, source, directory) in [
            ("AGENTS.md", &config.agents_file, false),
            ("CLAUDE.md", &config.claude_file, false),
        ] {
            let dest = root.join(name);
            result.push(Link {
                source: source.clone(),
                relative: dest
                    .strip_prefix(target)
                    .expect("inside target")
                    .to_path_buf(),
                target: dest,
                directory,
            });
        }
        if config.manifest.project.specification.system == SpecSystem::Openspec {
            let dest = root.join(&config.manifest.project.specification.path);
            result.push(Link {
                source: config.spec_dir.clone(),
                relative: dest
                    .strip_prefix(target)
                    .expect("inside target")
                    .to_path_buf(),
                target: dest,
                directory: true,
            });
        }
    }
    Ok(result)
}

pub(super) fn tracked(target: &Path, relative: &Path) -> Result<bool> {
    let name = relative
        .to_str()
        .ok_or_else(|| err(11, "Git path is not UTF-8"))?
        .replace('\\', "/");
    let output = Command::new("git")
        .arg("--literal-pathspecs")
        .arg("-C")
        .arg(target)
        .args(["ls-files", "--error-unmatch", "--"])
        .arg(name)
        .output()
        .map_err(|e| err(11, format!("Cannot run git: {e}")))?;
    Ok(output.status.success())
}

pub(super) fn exclude_path(target: &Path) -> Result<PathBuf> {
    let output = Command::new("git")
        .arg("-C")
        .arg(target)
        .args(["rev-parse", "--git-path", "info/exclude"])
        .output()
        .map_err(|e| err(11, format!("Cannot run git: {e}")))?;
    if !output.status.success() {
        return Err(err(11, "Target is not a Git worktree"));
    }
    let value = String::from_utf8(output.stdout).map_err(|e| err(11, e.to_string()))?;
    let path = PathBuf::from(value.trim());
    Ok(if path.is_absolute() {
        path
    } else {
        target.join(path)
    })
}

pub(super) fn exclusion(relative: &Path) -> Result<String> {
    let path = relative
        .to_str()
        .ok_or_else(|| err(11, "Git exclusion path is not UTF-8"))?;
    let mut output = String::from("/");
    for c in path.replace('\\', "/").chars() {
        if matches!(c, '#' | '!' | '[' | ']' | '*' | '?' | '\\' | ' ') {
            output.push('\\');
        }
        output.push(c);
    }
    Ok(output)
}

pub(super) fn excluded(path: &Path, entry: &str) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    let text = fs::read_to_string(path)
        .map_err(|e| err(17, format!("Cannot read Git exclusions: {e}")))?;
    Ok(text.lines().any(|line| line == entry))
}

fn add_exclusion(path: &Path, entry: &str) -> Result<()> {
    if excluded(path, entry)? {
        return Ok(());
    }
    let old = if path.exists() {
        fs::read_to_string(path).map_err(|e| err(14, e.to_string()))?
    } else {
        String::new()
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| err(14, e.to_string()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| err(14, e.to_string()))?;
    if !old.is_empty() && !old.ends_with('\n') {
        file.write_all(b"\n").map_err(|e| err(14, e.to_string()))?;
    }
    file.write_all(format!("{entry}\n").as_bytes())
        .map_err(|e| err(14, e.to_string()))?;
    Ok(())
}

pub(super) fn link_valid(link: &Link) -> bool {
    fs::symlink_metadata(&link.target)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
        && fs::read_link(&link.target).ok().as_ref() == Some(&link.source)
        && link.target.exists()
}

fn validate_link(link: &Link, old: &[Link], target: &Path) -> Result<()> {
    if tracked(target, &link.relative)? {
        return Err(err(
            14,
            format!("Destination {} is tracked by Git. Remove or relocate the project-owned file before setup; AgentCtl will not replace it.", link.target.display()),
        ));
    }
    let parent = canonical(link.target.parent().expect("link parent"))?;
    if !inside(&parent, target) {
        return Err(err(14, "Link parent escapes repository"));
    }
    if fs::symlink_metadata(&link.target).is_ok()
        && !(link_valid(link)
            && old
                .iter()
                .any(|prior| prior.target == link.target && prior.source == link.source))
    {
        return Err(err(
            14,
            format!(
                "Destination {} already exists or its symlink was changed. Review it and remove it manually before rerunning setup; AgentCtl will not overwrite it.",
                link.target.display()
            ),
        ));
    }
    Ok(())
}

fn create_link(link: &Link) -> Result<()> {
    #[cfg(unix)]
    let outcome = std::os::unix::fs::symlink(&link.source, &link.target);
    #[cfg(windows)]
    let outcome = if link.directory {
        std::os::windows::fs::symlink_dir(&link.source, &link.target)
    } else {
        std::os::windows::fs::symlink_file(&link.source, &link.target)
    };
    outcome.map_err(|e| err(14, format!("Cannot create {} -> {}: {e}. On Windows enable Developer Mode or symlink privileges.", link.target.display(), link.source.display())))
}

pub fn setup(
    workspace: &Workspace,
    target: &Path,
    dry_run: bool,
) -> Result<(Workspace, Vec<String>)> {
    let config = load(&workspace.config_root)?;
    let target = canonical(target)?;
    if !target.is_dir() {
        return Err(err(11, "Setup target must be a directory"));
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(&target)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| err(11, format!("Cannot run git: {e}")))?;
    if !output.status.success()
        || canonical(Path::new(String::from_utf8_lossy(&output.stdout).trim()))? != target
    {
        return Err(err(11, format!("Setup target {} is not the Git worktree root. Pass the repository root directory to --target.", target.display())));
    }
    remote_matches(&target, &repository_source(&config)?)?;
    let roots = project_roots(&config, &target)?;
    let desired = links(&config, &roots, &target)?;
    if let Some(previous) = &workspace.target_root {
        if previous != &target {
            return Err(err(
                10,
                "This private project is already bound to another checkout. Use that checkout, or remove its machine-local workspace state after reviewing existing links before binding a new target.",
            ));
        }
        if workspace.links.iter().any(|old| {
            !desired
                .iter()
                .any(|new| old.target == new.target && old.source == new.source)
        }) {
            return Err(err(
                14,
                "The desired link set changed from the installed workspace. Review existing links and remove stale managed links before rerunning setup.",
            ));
        }
    }
    let exclude = exclude_path(&target)?;
    for link in &desired {
        validate_link(link, &workspace.links, &target)?;
    }
    let mut changes = Vec::new();
    for link in &desired {
        if !link_valid(link) {
            changes.push(format!(
                "link {} -> {}",
                link.target.display(),
                link.source.display()
            ));
        }
        let entry = exclusion(&link.relative)?;
        if !excluded(&exclude, &entry)? {
            changes.push(format!("exclude {entry}"));
        }
    }
    let mut updated = workspace.clone();
    updated.repository_source = repository_source(&config)?;
    updated.manifest_digest = config.digest;
    updated.target_root = Some(target.clone());
    updated.project_roots = roots;
    updated.links = desired;
    if dry_run {
        return Ok((updated, changes));
    }
    let _guard = lock(workspace)?;
    for link in &updated.links {
        validate_link(link, &workspace.links, &target)?;
    }
    for link in &updated.links {
        if !link_valid(link) {
            create_link(link)?;
        }
        add_exclusion(&exclude, &exclusion(&link.relative)?)?;
    }
    save(&updated)?;
    Ok((updated, changes))
}
