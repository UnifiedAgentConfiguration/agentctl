use super::format;
use super::input::{ask, is_interactive};
use super::picker::select;
use crate::config::canonical;
use crate::{err, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub fn browse_private(start: &Path) -> Result<PathBuf> {
    if !is_interactive() {
        return Err(err(
            2,
            "Private project selection needs a terminal. Pass PROJECT_CONFIG_DIR explicitly.",
        ));
    }
    let mut current = canonical(start)?;
    loop {
        let mut directories = fs::read_dir(&current)
            .map_err(|e| err(10, format!("Cannot list {}: {e}", current.display())))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.is_dir() && path.file_name().is_none_or(|name| name != ".git"))
            .collect::<Vec<_>>();
        directories.sort();
        let mut rows = vec![
            "..  Parent directory".to_owned(),
            "Use this directory".to_owned(),
            "Create a project configuration folder here".to_owned(),
        ];
        rows.extend(directories.iter().map(|path| {
            format!(
                "{}/",
                path.file_name().unwrap_or_default().to_string_lossy()
            )
        }));
        match select(
            &format!("Private project directory: {}", current.display()),
            &rows,
            false,
        )?[0]
        {
            0 => {
                current.pop();
            }
            1 => return Ok(current),
            2 => {
                let name = ask("Private project folder name: ")?;
                let relative =
                    crate::config::safe_relative(&name, "project configuration folder name")?;
                if relative.components().count() != 1 || name == "." {
                    return Err(err(2, "Enter one directory name without '/' or '..'."));
                }
                return Ok(current.join(name));
            }
            index => current = canonical(&directories[index - 3])?,
        }
    }
}

pub fn browse_target(private_root: &Path, repository: &str) -> Result<PathBuf> {
    if !is_interactive() {
        return Err(err(2, "Setup needs a checkout target, but this terminal is not interactive. Rerun with --target /absolute/path/to/code-checkout."));
    }
    let default_name = repository
        .trim_end_matches('/')
        .rsplit(['/', ':'])
        .next()
        .unwrap_or("project")
        .trim_end_matches(".git");
    let mut current = canonical(private_root.parent().unwrap_or(private_root))?;
    loop {
        let mut directories = fs::read_dir(&current)
            .map_err(|e| err(10, format!("Cannot list {}: {e}", current.display())))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.is_dir() && path.file_name().is_none_or(|name| name != ".git"))
            .collect::<Vec<_>>();
        directories.sort();
        let mut rows = vec![
            "..  Parent directory".to_owned(),
            "Use this directory as an existing checkout".to_owned(),
            "Create checkout under this directory".to_owned(),
            "Create a directory here".to_owned(),
        ];
        rows.extend(directories.iter().map(|path| {
            format!(
                "{}/",
                path.file_name().unwrap_or_default().to_string_lossy()
            )
        }));
        match select(
            &format!("Checkout directory: {}", current.display()),
            &rows,
            false,
        )?[0]
        {
            0 => {
                current.pop();
            }
            1 => return Ok(current),
            2 => {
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
            3 => {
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
            index => current = canonical(&directories[index - 4])?,
        }
    }
}
