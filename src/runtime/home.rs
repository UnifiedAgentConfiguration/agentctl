use super::marketplaces::{applies, marketplace_marker, marketplaces, read_marketplace_marker};
use super::plugins::{module_for, plugin_marker, AppliedPlugin};
use crate::config::{canonical, Config};
use crate::{err, home, Result};
use md5::{Digest, Md5};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub fn dir_hash(directory: &Path) -> Result<String> {
    let path = canonical(directory)?;
    let text = path
        .to_str()
        .ok_or_else(|| err(10, "Working directory is not UTF-8"))?;
    Ok(format!("{:x}", Md5::digest(text.as_bytes())))
}

pub fn agent_home(agent: &str, directory: &Path) -> Result<PathBuf> {
    Ok(home()?
        .join(".agentctl")
        .join(agent)
        .join(dir_hash(directory)?))
}

fn ensure_claude_settings(path: &Path) -> Result<()> {
    let settings = path.join("settings.json");
    if settings.exists() {
        let value: Value = serde_json::from_slice(&fs::read(&settings).map_err(|e| err(15, e.to_string()))?)
            .map_err(|e| err(15, format!("Invalid Claude settings.json at {}: {e}. Remove unexpected settings from this managed home.", settings.display())))?;
        let object = value
            .as_object()
            .ok_or_else(|| err(15, "Claude settings.json must be an object"))?;
        if object
            .keys()
            .any(|key| key != "extraKnownMarketplaces" && key != "enabledPlugins")
        {
            return Err(err(15, format!("Managed Claude settings contain unexpected keys at {}. Remove the file or move personal settings to your personal Claude home.", settings.display())));
        }
    }
    Ok(())
}

pub fn ensure_home(agent: &str, directory: &Path) -> Result<PathBuf> {
    let path = agent_home(agent, directory)?;
    fs::create_dir_all(&path).map_err(|e| {
        err(
            15,
            format!(
                "Cannot create managed {agent} home {}: {e}. Check directory permissions.",
                path.display()
            ),
        )
    })?;
    if agent == "claude" {
        ensure_claude_settings(&path)?;
    }
    Ok(path)
}

pub fn claude_home_clean(directory: &Path, project_root: &Path, config: &Config) -> bool {
    let Ok(path) = agent_home("claude", directory) else {
        return false;
    };
    if marketplaces(config, "claude").is_empty() {
        !path.join("settings.json").exists()
    } else {
        let settings = path.join("settings.json");
        if !settings.exists() {
            return true;
        }
        let expected_plugins = module_for(config, project_root, directory)
            .map(|module| {
                module
                    .plugins
                    .iter()
                    .filter(|plugin| applies(&plugin.agents, "claude"))
                    .count()
            })
            .unwrap_or(0);
        let Some(value) = fs::read(&settings)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        else {
            return false;
        };
        let Ok(market_marker) = marketplace_marker("claude", directory) else {
            return false;
        };
        let Ok(markets) = read_marketplace_marker(&market_marker) else {
            return false;
        };
        let allowed_markets: std::collections::BTreeSet<_> =
            markets.iter().map(|m| m.native_name.as_str()).collect();
        let Ok(plugin_marker) = plugin_marker("claude", directory) else {
            return false;
        };
        let installed: Vec<AppliedPlugin> = if plugin_marker.exists() {
            let Ok(bytes) = fs::read(&plugin_marker) else {
                return false;
            };
            let Ok(items) = serde_json::from_slice(&bytes) else {
                return false;
            };
            items
        } else {
            Vec::new()
        };
        let allowed_plugins: std::collections::BTreeSet<_> = installed
            .iter()
            .filter_map(|p| p.key.split('|').next())
            .collect();
        value.as_object().is_some_and(|object| {
            object.iter().all(|(key, value)| {
                let allowed = if key == "extraKnownMarketplaces" {
                    &allowed_markets
                } else if key == "enabledPlugins" && expected_plugins > 0 {
                    &allowed_plugins
                } else {
                    return false;
                };
                value.as_object().is_some_and(|entries| {
                    entries.keys().all(|entry| allowed.contains(entry.as_str()))
                })
            })
        })
    }
}
