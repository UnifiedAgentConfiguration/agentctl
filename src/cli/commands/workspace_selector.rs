use devforge_agentctl::{console, workspace::Workspace, Result};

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
