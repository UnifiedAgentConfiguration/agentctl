use super::mapping::{
    exclude_path, excluded, exclusion, link_valid, links, project_roots, remote_matches, tracked,
};
use super::state::Workspace;
use crate::config::{load, repository_source};
use crate::Result;

pub fn doctor(workspace: &Workspace) -> Result<(Vec<crate::Check>, i32)> {
    let config = load(&workspace.config_root)?;
    let mut checks = Vec::new();
    let target = match &workspace.target_root {
        Some(target) => target,
        None => {
            checks.push(crate::Check::fail(
                "workspace.target",
                "Run agentctl setup --target <repo>",
            ));
            return Ok((checks, 17));
        }
    };
    checks.push(crate::Check::new(
        "workspace.source",
        repository_source(&config)? == workspace.repository_source,
        "Repository source matches workspace state; rerun setup after changing project.repository",
    ));
    checks.push(crate::Check::new(
        "workspace.manifest",
        config.digest == workspace.manifest_digest,
        "Project manifest matches installed state; rerun setup after editing project.yaml",
    ));
    checks.push(crate::Check::new(
        "repository.origin",
        remote_matches(target, &repository_source(&config)?).is_ok(),
        "Target Git origin matches project.repository; correct the origin or project.yaml if this fails",
    ));
    let expected_roots = project_roots(&config, target);
    let expected_links = expected_roots
        .as_ref()
        .ok()
        .and_then(|roots| links(&config, roots, target).ok());
    checks.push(crate::Check::new(
        "workspace.layout",
        expected_roots
            .as_ref()
            .is_ok_and(|roots| roots == &workspace.project_roots)
            && expected_links.as_ref().is_some_and(|links| {
                links.len() == workspace.links.len()
                    && links
                        .iter()
                        .zip(&workspace.links)
                        .all(|(a, b)| a.source == b.source && a.target == b.target)
            }),
        "Project paths and links match project.yaml; create missing project directories or rerun setup",
    ));
    let exclude = exclude_path(target)?;
    for link in &workspace.links {
        let ok = link_valid(link)
            && !tracked(target, &link.relative)?
            && excluded(&exclude, &exclusion(&link.relative)?)?;
        checks.push(crate::Check::new(
            format!("link.{}", link.relative.display()),
            ok,
            format!("Managed link {} points to {} and is Git-excluded; rerun setup or inspect this path if it fails", link.target.display(), link.source.display()),
        ));
    }
    for root in &workspace.project_roots {
        for agent in &config.manifest.agents {
            let native = if agent == "claude-code" {
                "claude"
            } else {
                "codex"
            };
            checks.push(crate::Check::new(
                format!("marketplace.{}.{}", root.display(), native),
                crate::runtime::marketplaces_current(native, root, &config),
                format!(
                    "Configured {native} marketplaces applied for {}",
                    root.display()
                ),
            ));
            checks.push(crate::Check::new(
                format!("plugins.{}.{}", root.display(), native),
                crate::runtime::plugins_current(native, root, target, &config),
                format!("Configured {native} plugins installed for {}. If a requested version differs, update the plugin or marketplace with the native CLI; otherwise rerun setup after reviewing the managed home.", root.display()),
            ));
            if native == "claude" {
                checks.push(crate::Check::new(
                    format!("claude.settings.{}", root.display()),
                    crate::runtime::claude_home_clean(root, target, &config),
                    format!("Managed Claude settings clean for {}", root.display()),
                ));
            }
        }
    }
    let code = if checks.iter().all(|c| c.status == "PASS") {
        0
    } else {
        17
    };
    Ok((checks, code))
}
