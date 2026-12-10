use super::format::{self, Tone};
use super::input::{ask, is_interactive};
use crate::config::{canonical, git_source};
use crate::{err, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub fn browse_target(private_root: &Path, repository: &str) -> Result<PathBuf> {
    if !is_interactive() {
        return Err(err(2, "Setup needs a checkout target, but this terminal is not interactive. Rerun with --target /absolute/path/to/code-checkout."));
    }
    let source = git_source(repository)?;
    let default_name = source.repository.rsplit('/').next().unwrap_or("project");
    let mut current = canonical(private_root.parent().unwrap_or(private_root))?;
    loop {
        format::heading("Checkout directory browser");
        format::labeled("Current", &current.display().to_string(), false);
        println!();
        let mut directories = fs::read_dir(&current)
            .map_err(|e| err(10, format!("Cannot list {}: {e}", current.display())))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.is_dir() && path.file_name().is_none_or(|name| name != ".git"))
            .collect::<Vec<_>>();
        directories.sort();
        for (index, path) in directories.iter().enumerate() {
            println!(
                "  {} {}/",
                format::paint(&format!("{:>2}.", index + 1), Tone::Info, false),
                path.file_name().unwrap_or_default().to_string_lossy()
            );
        }
        println!();
        for (key, label) in [
            ("s", "Select this directory as checkout parent"),
            ("c", "Use this directory as an existing checkout"),
            ("p", "Go to parent directory"),
            ("n", "Create a new directory here"),
            ("q", "Cancel setup"),
        ] {
            println!("  {}  {label}", format::paint(key, Tone::Info, false));
        }
        println!();
        let answer = ask("Choose a number or action: ")?;
        match answer.as_str() {
            "c" => return Ok(current),
            "s" => {
                let folder = ask(&format!("Checkout folder name [{default_name}]: "))?;
                let folder = if folder.is_empty() {
                    default_name.to_string()
                } else {
                    folder
                };
                let relative = crate::config::safe_relative(&folder, "checkout folder name")?;
                if relative.components().count() != 1 || folder == "." {
                    return Err(err(2, "Checkout folder name must be a single directory name. Use the browser to choose its parent."));
                }
                return Ok(current.join(folder));
            }
            "p" => {
                current.pop();
            }
            "n" => {
                let name = ask("New directory name: ")?;
                let relative = crate::config::safe_relative(&name, "new directory name")?;
                if relative.components().count() != 1 || name == "." {
                    return Err(err(2, "Enter one directory name without '/' or '..'."));
                }
                let new_path = current.join(name);
                fs::create_dir(&new_path).map_err(|e| {
                    err(
                        14,
                        format!(
                            "Cannot create {}: {e}. Choose another name or check permissions.",
                            new_path.display()
                        ),
                    )
                })?;
                format::success(format!("Created {}", new_path.display()));
                current = new_path;
            }
            "q" => return Err(err(2, "Setup cancelled; no checkout target was selected.")),
            _ => {
                if let Ok(index) = answer.parse::<usize>() {
                    if let Some(path) = index.checked_sub(1).and_then(|i| directories.get(i)) {
                        current = canonical(path)?;
                        continue;
                    }
                }
                format::warning(format!(
                    "Invalid selection '{answer}'. Choose a listed number or s, c, p, n, q."
                ));
            }
        }
    }
}
