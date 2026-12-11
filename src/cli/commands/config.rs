use super::super::*;
use super::update;
use std::fs;

pub(crate) fn run(args: &Args) -> Result<i32> {
    let mut root = None;
    let mut target = None;
    let mut values = args.command[1..].iter();
    while let Some(value) = values.next() {
        match value.as_str() {
            "--target" => {
                target = Some(PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| err(2, "--target needs a path"))?,
                ))
            }
            other if other.starts_with('-') => {
                return Err(err(2, format!("Unknown config option '{other}'")))
            }
            other if root.is_none() => root = Some(PathBuf::from(other)),
            _ => {
                return Err(err(
                    2,
                    "Usage: agentctl config [PROJECT_CONFIG_DIR] [--target DIR]",
                ))
            }
        }
    }
    if args.json || !console::is_interactive() {
        return Err(err(2, "agentctl config requires an interactive terminal."));
    }
    let root = root
        .or_else(|| selected().ok().map(|w| w.config_root))
        .unwrap_or(cwd()?);
    if !root.exists() {
        fs::create_dir_all(&root)
            .map_err(|e| err(11, format!("Cannot create {}: {e}", root.display())))?;
    }
    let root = config::canonical(&root)?;
    if !root.join("project.yaml").exists() {
        for relative in [
            "openspec/specs",
            "docs/arc42",
            "docs/adrs",
            "instructions",
            "skills",
        ] {
            fs::create_dir_all(root.join(relative))
                .map_err(|e| err(11, format!("Cannot create default {relative}: {e}")))?;
        }
        let config_file = root.join("openspec/config.yaml");
        if !config_file.exists() {
            fs::write(&config_file, "schema: spec-driven\n")
                .map_err(|e| err(11, format!("Cannot create {}: {e}", config_file.display())))?;
        }
        let instructions = root.join("instructions/AGENTS.md");
        if !instructions.exists() {
            fs::write(&instructions, "# Project instructions\n")
                .map_err(|e| err(11, format!("Cannot create {}: {e}", instructions.display())))?;
        }
    }
    let target = target.or_else(|| {
        workspace::get(&root)
            .ok()
            .flatten()
            .and_then(|w| w.target_root)
    });
    let Some(result) = console::config_screen::run(&root, target)? else {
        return Ok(0);
    };
    let proposed = config::validate_text(&root, &result.yaml)?;
    if let Some(documentation) = &proposed.manifest.project.documentation {
        for document in [&documentation.arc42, &documentation.adr] {
            if !document.enabled {
                continue;
            }
            let directory = root.join(config::safe_relative(&document.path, "documentation path")?);
            fs::create_dir_all(&directory)
                .map_err(|e| err(11, format!("Cannot create {}: {e}", directory.display())))?;
            if !config::inside(&config::canonical(&directory)?, &root) {
                return Err(err(
                    11,
                    format!(
                        "Documentation path {} escapes the private project",
                        directory.display()
                    ),
                ));
            }
        }
    }
    let manifest = root.join("project.yaml");
    let original = fs::read(&manifest).ok();
    let tmp = manifest.with_extension("yaml.agentctl-new");
    fs::write(&tmp, &result.yaml)
        .map_err(|e| err(11, format!("Cannot write {}: {e}", tmp.display())))?;
    if let Err(error) = fs::rename(&tmp, &manifest) {
        // Windows cannot replace an existing file with rename.
        fs::write(&manifest, &result.yaml).map_err(|e| {
            err(
                11,
                format!("Cannot save {}: {e} ({error})", manifest.display()),
            )
        })?;
        let _ = fs::remove_file(&tmp);
    }
    if let Err(error) = config::load(&root) {
        if let Some(original) = original {
            let _ = fs::write(&manifest, original);
        } else {
            let _ = fs::remove_file(&manifest);
        }
        return Err(error);
    }
    if result.configure_profiles {
        let current = config::load(&root)?;
        agentctl::profiles::sync_manifest_selections(&current)?;
    }
    if result.apply {
        let target = result
            .target
            .as_ref()
            .ok_or_else(|| err(2, "Select a target directory before applying"))?;
        let update_args = Args {
            json: false,
            quiet: args.quiet,
            command: vec![
                "update".into(),
                root.display().to_string(),
                "--target".into(),
                target.display().to_string(),
            ],
        };
        update::run(&update_args)?;
        if !args.quiet {
            console::format::success(format!("Saved {}", manifest.display()));
        }
        return Ok(0);
    }
    emit(
        args,
        "config",
        json!({
            "directory": root,
            "target": result.target,
            "applied": result.apply,
            "checkoutPrepared": result.checkout,
            "changes": [format!("Saved {}", manifest.display())]
        }),
        0,
    );
    Ok(0)
}
