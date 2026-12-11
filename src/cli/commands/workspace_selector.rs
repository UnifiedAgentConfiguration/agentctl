use agentctl::{config, console, err, workspace, workspace::Workspace, Result};

pub(super) fn loadable() -> Result<Vec<Workspace>> {
    let mut entries = workspace::list()?
        .into_iter()
        .filter(|entry| entry.target_root.is_some())
        .filter(|entry| {
            workspace::path_status(entry)
                .is_ok_and(|status| status.private_exists && status.checkout_exists == Some(true))
        })
        .collect::<Vec<_>>();
    let current_id = std::env::var("AGENTCTL_WORKSPACE_ID").ok();
    let current_dir = std::env::current_dir()
        .ok()
        .and_then(|path| config::canonical(&path).ok());
    entries.sort_by_key(|entry| {
        let current = current_id.as_deref() == Some(&entry.id)
            || (current_id.is_none()
                && current_dir.as_ref().is_some_and(|path| {
                    path.starts_with(&entry.config_root)
                        || entry
                            .target_root
                            .as_ref()
                            .is_some_and(|root| path.starts_with(root))
                }));
        (
            !current,
            entry.project_id.to_lowercase(),
            entry.config_root.clone(),
        )
    });
    if entries.is_empty() {
        return Err(err(
            10,
            "No loadable workspaces found. Run 'agentctl workspace list' to inspect registrations.",
        ));
    }
    Ok(entries)
}

pub(super) fn pick(entries: &[Workspace]) -> Result<usize> {
    let rows = entries
        .iter()
        .map(|entry| {
            format!(
                "{}  {}  [private: {}]",
                entry.project_id,
                entry
                    .target_root
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                entry.config_root.display()
            )
        })
        .collect::<Vec<_>>();
    Ok(console::select("Select a workspace", &rows, false)?[0])
}
