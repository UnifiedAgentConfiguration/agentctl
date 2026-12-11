use super::catalog::{self, MarketplaceInfo};
use super::tui::{self, Tui};
use crate::config;
use crate::project;
use crate::{err, Result};
use crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Direction, Layout};
use serde_yaml::{Mapping, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub struct ConfigResult {
    pub yaml: String,
    pub target: Option<PathBuf>,
    pub apply: bool,
    pub checkout: bool,
    pub configure_profiles: bool,
}
const SECTIONS: [&str; 10] = [
    "Information",
    "Agents",
    "Environment variables",
    "Specification",
    "Marketplaces",
    "Plugins",
    "Repository",
    "Project paths",
    "Profiles",
    "Skills",
];
fn section_index(context: &str) -> usize {
    match context {
        "agents" => 1,
        "environmentVariables" => 2,
        "arc42" | "adr" | "specification" | "documentation" => 3,
        "marketplaces" | "artefacts" => 4,
        "plugins" => 5,
        "repository" => 6,
        "paths" => 7,
        "profiles" => 8,
        "skills" => 9,
        _ => 0,
    }
}
fn default_manifest(root: &Path) -> String {
    let name = root
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("new-project");
    let id = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    format!("kind: project\napiVersion: uac@v1.0.0\nid: {id:?}\nname: {name:?}\nversion: 0.1.0\nagents:\n  - id: codex\n  - id: claude-code\nenvironmentVariables: []\nspecification:\n  - arc42: true\n    path: docs/arc42\n  - adrs: true\n    path: docs/adrs\n  - spec-driven: true\n    framework: openspec\nmarketplaces: []\nplugins: []\nproject:\n  repository:\n    type: github\n    source: ''\n  profiles: []\n  skills: []\n  paths: []\n")
}

fn key(name: &str) -> Value {
    Value::String(name.into())
}
fn get<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    value.as_mapping()?.get(key(name))
}
fn get_mut<'a>(value: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    value.as_mapping_mut()?.get_mut(key(name))
}
fn section_mut(yaml: &mut Value, selected: usize) -> Option<&mut Value> {
    let field = match selected {
        2 => "environmentVariables",
        4 => "marketplaces",
        5 => "plugins",
        6 => "repository",
        7 => "paths",
        9 => "skills",
        _ => return None,
    };
    if selected == 4 {
        get_mut(yaml, field)
    } else {
        get_mut(yaml, "project").and_then(|p| get_mut(p, field))
    }
}
fn string(value: &Value) -> String {
    match value {
        Value::String(v) => v.clone(),
        Value::Null => "Not set".into(),
        Value::Sequence(v) => format!("{} entries", v.len()),
        Value::Mapping(v) => format!("{} fields", v.len()),
        other => serde_yaml::to_string(other)
            .unwrap_or_default()
            .trim()
            .into(),
    }
}
fn template(kind: &str) -> Value {
    let pairs: &[(&str, Value)] = match kind {
        "marketplaces" => &[
            ("type", key("github")),
            ("source", key("")),
            ("ref", Value::Null),
            ("sparse", Value::Null),
            ("agentctl", Value::Bool(true)),
            ("plugins", Value::Bool(true)),
            ("agents", Value::Sequence(vec![])),
            (
                "artefacts",
                Value::Sequence(["agents", "plugins", "mcp", "skills"].map(key).to_vec()),
            ),
        ],
        "paths" => &[
            ("path", key("")),
            ("environmentVariables", Value::Sequence(vec![])),
            ("profiles", Value::Sequence(vec![])),
            ("skills", Value::Sequence(vec![])),
        ],
        "environmentVariables" => &[("key", key("")), ("value", key(""))],
        "plugins" => &[
            ("id", key("")),
            ("version", Value::Null),
            ("agents", Value::Sequence(vec![])),
        ],
        "profiles" => &[("id", key(""))],
        "skills" => &[
            ("type", key("local")),
            ("source", key("")),
            ("name", key("")),
            ("ref", Value::Null),
        ],
        _ => return key(""),
    };
    let mut map = Mapping::new();
    for (name, value) in pairs {
        map.insert(key(name), value.clone());
    }
    Value::Mapping(map)
}
fn fill_optional(node: &mut Value, context: &str) {
    let Value::Mapping(map) = node else { return };
    if let Value::Mapping(defaults) = template(context) {
        for (k, v) in defaults {
            let value = if context == "marketplaces" && k == key("agentctl") {
                Value::Bool(false)
            } else {
                v
            };
            map.entry(k).or_insert(value);
        }
    }
    if context == "repository" {
        map.entry(key("ref")).or_insert(Value::Null);
    }
    if context == "specification" {
        map.entry(key("path")).or_insert(key("openspec"));
        map.entry(key("enabled")).or_insert(Value::Bool(true));
    }
}
fn labels(map: &Mapping) -> Vec<String> {
    map.keys().map(string).collect()
}
fn summary(value: &Value) -> Vec<String> {
    match value {
        Value::Mapping(map) => map
            .iter()
            .map(|(k, v)| format!("{:<23} {}", string(k), string(v)))
            .collect(),
        Value::Sequence(seq) => seq
            .iter()
            .enumerate()
            .map(|(i, v)| {
                format!(
                    "{:>2}  {}",
                    i + 1,
                    match v {
                        Value::Mapping(map) => map
                            .get(key("source"))
                            .or_else(|| map.get(key("path")))
                            .or_else(|| map.get(key("id")))
                            .or_else(|| map.get(key("name")))
                            .or_else(|| map.get(key("key")))
                            .map(string)
                            .unwrap_or_else(|| string(v)),
                        _ => string(v),
                    }
                )
            })
            .collect(),
        _ => vec![string(value)],
    }
}
fn option_values(context: &str, field: &str) -> Option<Vec<String>> {
    match field {
        "type" if context == "repository" || context == "marketplaces" || context == "skills" => {
            Some(vec!["github".into(), "remote".into(), "local".into()])
        }
        "type" if context == "specification" => Some(vec!["openspec".into(), "speckit".into()]),
        "enabled" | "agentctl" | "plugins" => Some(vec!["true".into(), "false".into()]),
        _ => None,
    }
}
fn scalar_from_text(old: &Value, value: String) -> Value {
    match old {
        Value::Bool(_) => Value::Bool(value == "true"),
        Value::Number(_) => serde_yaml::from_str::<Value>(&value).unwrap_or(Value::String(value)),
        Value::Null if value.is_empty() => Value::Null,
        _ => Value::String(value),
    }
}
#[allow(clippy::too_many_arguments)]
fn edit_scalar(
    tui: &mut Tui,
    node: &mut Value,
    context: &str,
    field: &str,
    names: &[String],
    selected: usize,
    root: &Path,
    target: Option<&Path>,
    source_type: Option<&str>,
) -> Result<()> {
    if let Some(options) = option_values(context, field) {
        let current = options.iter().position(|v| *v == string(node)).unwrap_or(0);
        if let Some(choice) = tui.select_field(
            "CONFIG",
            names,
            selected,
            &options,
            current,
            false,
            &[current],
        )? {
            *node = scalar_from_text(node, options[choice[0]].clone());
        }
        return Ok(());
    }
    if field == "path" && context == "paths" {
        if let Some(target) = target.filter(|p| p.is_dir()) {
            if let Some(chosen) = tui.browse(target, "Select a project directory")? {
                match chosen.strip_prefix(target) {
                    Ok(relative) if !relative.as_os_str().is_empty() => {
                        *node = key(&relative.to_string_lossy());
                    }
                    _ => {
                        let _ = tui.confirm(
                            "CONFIG",
                            "Choose a directory below the target root",
                            &["Continue editing"],
                        )?;
                    }
                }
            }
            return Ok(());
        }
        let _ = tui.confirm(
            "CONFIG",
            "Prepare a target checkout before selecting project paths",
            &["Continue editing"],
        )?;
        return Ok(());
    }
    if field == "source" && source_type == Some("local") {
        let start = if context == "repository" {
            root.parent().unwrap_or(root)
        } else {
            root
        };
        if let Some(chosen) = tui.browse(start, "Select a local source directory")? {
            *node = key(&chosen.display().to_string());
        }
        return Ok(());
    }
    if field == "path" && matches!(context, "specification" | "arc42" | "adr") {
        if let Some(chosen) = tui.browse(root, "Select specification directory")? {
            if let Ok(relative) = chosen.strip_prefix(root) {
                *node = key(&relative.to_string_lossy());
            }
        }
        return Ok(());
    }
    let initial = if node.is_null() {
        String::new()
    } else {
        string(node)
    };
    if let Some(value) = tui.edit_field("CONFIG", names, selected, &initial)? {
        *node = scalar_from_text(node, value);
    }
    Ok(())
}
fn edit_node(
    tui: &mut Tui,
    node: &mut Value,
    context: &str,
    root: &Path,
    target: Option<&Path>,
    depth: usize,
) -> Result<()> {
    if depth > 8 {
        return Err(err(11, "Configuration nesting is too deep"));
    }
    fill_optional(node, context);
    let mut selected = 0usize;
    let notice = String::new();
    loop {
        match node {
            Value::Mapping(map) => {
                let names = labels(map);
                if names.is_empty() {
                    return Ok(());
                }
                selected = selected.min(names.len() - 1);
                let field = &names[selected];
                let value = map.get(key(field)).cloned().unwrap_or(Value::Null);
                let details = summary(&value);
                tui.draw(|frame| {
                    let body = tui::shell(
                        frame,
                        "CONFIG",
                        &format!("{}  /  {}", context, field),
                        &format!("Configure {field}"),
                        "↑↓ Field  ·  Enter / → Edit  ·  ← / Esc Back",
                        root.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .as_ref(),
                        if notice.is_empty() {
                            "Unsaved"
                        } else {
                            &notice
                        },
                    );
                    let [left, right] = tui::columns(body);
                    tui::list_focus(
                        frame,
                        left,
                        "SECTIONS",
                        &SECTIONS.map(str::to_owned),
                        section_index(context),
                        tui::TEAL,
                        false,
                    );
                    let panes = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Percentage(55), Constraint::Min(6)])
                        .split(right);
                    tui::list_focus(
                        frame,
                        panes[0],
                        &context.to_uppercase(),
                        &names,
                        selected,
                        tui::TEAL,
                        true,
                    );
                    tui::details(frame, panes[1], &field.to_uppercase(), &details);
                })?;
                match tui.key()?.code {
                    KeyCode::Up => selected = selected.saturating_sub(1),
                    KeyCode::Down => selected = (selected + 1).min(names.len() - 1),
                    KeyCode::Left | KeyCode::Esc => return Ok(()),
                    KeyCode::Enter | KeyCode::Right => {
                        let field = names[selected].clone();
                        let source_type = map
                            .get(key("type"))
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        let value = map.get_mut(key(&field)).expect("displayed field");
                        if value.is_mapping() || value.is_sequence() {
                            edit_node(tui, value, &field, root, target, depth + 1)?;
                        } else {
                            edit_scalar(
                                tui,
                                value,
                                context,
                                &field,
                                &names,
                                selected,
                                root,
                                target,
                                source_type.as_deref(),
                            )?;
                        }
                    }
                    _ => {}
                }
            }
            Value::Sequence(seq) => {
                if matches!(context, "agents" | "artefacts") {
                    let options: Vec<String> = if context == "agents" {
                        vec!["codex".into(), "claude-code".into()]
                    } else {
                        vec![
                            "agents".into(),
                            "plugins".into(),
                            "mcp".into(),
                            "skills".into(),
                        ]
                    };
                    let checked = options
                        .iter()
                        .enumerate()
                        .filter_map(|(i, v)| {
                            seq.iter()
                                .any(|entry| entry.as_str() == Some(v.as_str()))
                                .then_some(i)
                        })
                        .collect::<Vec<_>>();
                    if let Some(choice) = tui.select_field(
                        "CONFIG",
                        &[context.to_owned()],
                        0,
                        &options,
                        0,
                        true,
                        &checked,
                    )? {
                        if !choice.is_empty() {
                            *seq = choice.iter().map(|i| key(&options[*i])).collect();
                        }
                    }
                    return Ok(());
                }
                let names = seq
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let label = summary(v).first().cloned().unwrap_or_default();
                        format!("{:>2}  {label}", i + 1)
                    })
                    .collect::<Vec<_>>();
                let mut rows = names.clone();
                rows.push("＋  Add entry".into());
                selected = selected.min(rows.len() - 1);
                let detail = seq
                    .get(selected)
                    .map(summary)
                    .unwrap_or_else(|| vec!["Add a new entry".into()]);
                tui.draw(|frame| {
                    let body = tui::shell(
                        frame,
                        "CONFIG",
                        &format!("{}  /  entries", context),
                        &format!("Configure {context}"),
                        "↑↓ Entry  ·  Enter / → Open  ·  a Add  ·  x Remove  ·  ← / Esc Back",
                        root.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .as_ref(),
                        if notice.is_empty() {
                            "Unsaved"
                        } else {
                            &notice
                        },
                    );
                    let [left, right] = tui::columns(body);
                    tui::list_focus(
                        frame,
                        left,
                        "SECTIONS",
                        &SECTIONS.map(str::to_owned),
                        section_index(context),
                        tui::TEAL,
                        false,
                    );
                    let panes = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Percentage(55), Constraint::Min(6)])
                        .split(right);
                    tui::list_focus(
                        frame,
                        panes[0],
                        &context.to_uppercase(),
                        &rows,
                        selected,
                        tui::TEAL,
                        true,
                    );
                    tui::details(frame, panes[1], "DETAILS", &detail);
                })?;
                match tui.key()?.code {
                    KeyCode::Up => selected = selected.saturating_sub(1),
                    KeyCode::Down => selected = (selected + 1).min(rows.len() - 1),
                    KeyCode::Left | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('a') => {
                        seq.push(template(context));
                        selected = seq.len() - 1;
                    }
                    KeyCode::Char('x') if selected < seq.len() => {
                        seq.remove(selected);
                        selected = selected.min(seq.len());
                    }
                    KeyCode::Enter | KeyCode::Right if selected == seq.len() => {
                        seq.push(template(context));
                        selected = seq.len() - 1;
                    }
                    KeyCode::Enter | KeyCode::Right => {
                        if let Some(entry) = seq.get_mut(selected) {
                            if entry.is_mapping() || entry.is_sequence() {
                                edit_node(tui, entry, context, root, target, depth + 1)?;
                            } else {
                                let initial = string(entry);
                                if let Some(value) =
                                    tui.edit_field("CONFIG", &rows, selected, &initial)?
                                {
                                    *entry = key(&value);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => return Ok(()),
        }
    }
}

fn marketplace_parts(entry: &Value) -> (String, String, Option<String>) {
    let kind = get(entry, "type")
        .and_then(Value::as_str)
        .unwrap_or("github")
        .to_owned();
    let source = get(entry, "source")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let reference = get(entry, "ref").and_then(Value::as_str).map(str::to_owned);
    (kind, source, reference)
}

fn refresh_marketplaces(
    tui: &mut Tui,
    root: &Path,
    yaml: &Value,
    previous: &[MarketplaceInfo],
) -> Result<Vec<MarketplaceInfo>> {
    let entries = get(yaml, "marketplaces")
        .and_then(Value::as_sequence)
        .cloned()
        .unwrap_or_default();
    let mut result = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        let (kind, source, reference) = marketplace_parts(entry);
        let sparse = get(entry, "sparse").and_then(Value::as_str);
        let signature = format!(
            "{kind}|{source}|{}|{}",
            reference.as_deref().unwrap_or(""),
            sparse.unwrap_or("")
        );
        if let Some(cached) = previous.get(i).filter(|info| info.signature == signature) {
            result.push(cached.clone());
            continue;
        }
        tui.draw(|frame| {
            let body = tui::shell(
                frame,
                "CONFIG",
                "FETCHING MARKETPLACES",
                &format!("Reading Marketplace {} / {}", i + 1, entries.len()),
                "Fetching catalog metadata",
                root.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .as_ref(),
                &source,
            );
            let [left, right] = tui::columns(body);
            let labels = entries
                .iter()
                .map(|value| marketplace_parts(value).1)
                .collect::<Vec<_>>();
            tui::list_focus(frame, left, "MARKETPLACES", &labels, i, tui::TEAL, false);
            tui::details(
                frame,
                right,
                "CATALOG",
                &["Fetching source, plugins, profiles, and skills".into()],
            );
        })?;
        result.push(catalog::fetch(
            root,
            &kind,
            &source,
            reference.as_deref(),
            sparse,
        ));
    }
    Ok(result)
}

fn prepare_checkout(
    tui: &mut Tui,
    root: &Path,
    yaml: &Value,
    target: &mut Option<PathBuf>,
) -> Result<bool> {
    let Some(chosen) = target.as_ref() else {
        return Ok(false);
    };
    if tui.confirm(
        "CONFIG",
        "Prepare the repository checkout now?",
        &["Checkout now", "Later"],
    )? != Some(0)
    {
        return Ok(false);
    }
    let text = serde_yaml::to_string(yaml).map_err(|e| err(11, e.to_string()))?;
    let result = config::validate_text(root, &text)
        .and_then(|current| config::repository_source(&current))
        .and_then(|source| project::checkout::ensure_checkout(chosen, &source));
    match result {
        Ok((actual, _)) => {
            *target = Some(actual);
            Ok(true)
        }
        Err(error) => {
            let _ = tui.confirm("CONFIG", &error.message, &["Continue editing"])?;
            Ok(false)
        }
    }
}

fn edit_plugin(tui: &mut Tui, entry: &mut Value, infos: &[MarketplaceInfo]) -> Result<()> {
    fill_optional(entry, "plugins");
    let Some(map) = entry.as_mapping_mut() else {
        return Ok(());
    };
    let labels = ["Marketplace", "Plugin ID", "Version", "Agents"].map(str::to_owned);
    let current_id = map
        .get(key("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let current_market = current_id
        .split_once('@')
        .map(|(_, market)| market)
        .unwrap_or("");
    let available = infos
        .iter()
        .enumerate()
        .filter(|(_, info)| info.name.is_some() && !info.plugins.is_empty())
        .collect::<Vec<_>>();
    if available.is_empty() {
        let _ = tui.confirm(
            "CONFIG",
            "No indexed Marketplace plugins are available",
            &["Continue editing"],
        )?;
        return Ok(());
    }
    let choices = available
        .iter()
        .map(|(_, info)| info.name.clone().unwrap_or_default())
        .collect::<Vec<_>>();
    let selected = choices
        .iter()
        .position(|name| name == current_market)
        .unwrap_or(0);
    let Some(market_choice) =
        tui.select_field("CONFIG", &labels, 0, &choices, selected, false, &[selected])?
    else {
        return Ok(());
    };
    let (_, info) = available[market_choice[0]];
    let plugin_choices = info
        .plugins
        .iter()
        .map(|(id, name)| format!("{name}  ({id})"))
        .collect::<Vec<_>>();
    let current_plugin = current_id.split_once('@').map(|(id, _)| id).unwrap_or("");
    let selected = info
        .plugins
        .iter()
        .position(|(id, _)| id == current_plugin)
        .unwrap_or(0);
    let Some(plugin_choice) = tui.select_field(
        "CONFIG",
        &labels,
        1,
        &plugin_choices,
        selected,
        false,
        &[selected],
    )?
    else {
        return Ok(());
    };
    map.insert(
        key("id"),
        key(&format!(
            "{}@{}",
            info.plugins[plugin_choice[0]].0,
            info.name.as_deref().unwrap_or_default()
        )),
    );
    let version = map
        .get(key("version"))
        .filter(|v| !v.is_null())
        .map(string)
        .unwrap_or_default();
    if let Some(value) = tui.edit_field("CONFIG", &labels, 2, &version)? {
        map.insert(
            key("version"),
            if value.is_empty() {
                Value::Null
            } else {
                key(&value)
            },
        );
    }
    Ok(())
}

fn specification_fields() -> [String; 6] {
    [
        "Arc42 · enabled",
        "Arc42 · path",
        "ADRs · enabled",
        "ADRs · path",
        "Spec-driven · enabled",
        "Spec-driven · framework",
    ]
    .map(str::to_owned)
}

fn specification_field_mut(yaml: &mut Value, index: usize) -> Option<&mut Value> {
    let project = get_mut(yaml, "project")?;
    if index < 4 {
        let documentation = get_mut(project, "documentation")?;
        let document = get_mut(documentation, if index < 2 { "arc42" } else { "adr" })?;
        get_mut(
            document,
            if index.is_multiple_of(2) {
                "enabled"
            } else {
                "path"
            },
        )
    } else {
        let spec = get_mut(project, "specification")?;
        get_mut(spec, if index == 4 { "enabled" } else { "type" })
    }
}
fn skill_locations(yaml: &Value) -> Vec<(Option<usize>, usize, String)> {
    let mut result = Vec::new();
    let Some(project) = get(yaml, "project") else {
        return result;
    };
    if let Some(skills) = get(project, "skills").and_then(Value::as_sequence) {
        for (index, skill) in skills.iter().enumerate() {
            let name = get(skill, "name").map(string).unwrap_or_default();
            result.push((None, index, format!("{name}  ·  Global")));
        }
    }
    if let Some(paths) = get(project, "paths").and_then(Value::as_sequence) {
        for (path_index, path) in paths.iter().enumerate() {
            let scope = get(path, "path").map(string).unwrap_or_default();
            if let Some(skills) = get(path, "skills").and_then(Value::as_sequence) {
                for (index, skill) in skills.iter().enumerate() {
                    let name = get(skill, "name").map(string).unwrap_or_default();
                    result.push((Some(path_index), index, format!("{name}  ·  {scope}")));
                }
            }
        }
    }
    result
}
fn skill_list_mut(yaml: &mut Value, path_index: Option<usize>) -> Option<&mut Vec<Value>> {
    let project = get_mut(yaml, "project")?;
    let node = if let Some(path_index) = path_index {
        get_mut(project, "paths")?
            .as_sequence_mut()?
            .get_mut(path_index)?
    } else {
        project
    };
    get_mut(node, "skills")?.as_sequence_mut()
}
fn path_choices(yaml: &Value) -> Vec<String> {
    let mut choices = vec!["Global".into()];
    if let Some(paths) = get(yaml, "project")
        .and_then(|p| get(p, "paths"))
        .and_then(Value::as_sequence)
    {
        choices.extend(
            paths
                .iter()
                .filter_map(|path| get(path, "path").and_then(Value::as_str).map(str::to_owned)),
        );
    }
    choices
}
fn profile_scopes(yaml: &Value, id: &str) -> Vec<usize> {
    let Some(project) = get(yaml, "project") else {
        return Vec::new();
    };
    let mut scopes = Vec::new();
    let has_id = |node: &Value| get(node, "id").and_then(Value::as_str) == Some(id);
    if get(project, "profiles")
        .and_then(Value::as_sequence)
        .is_some_and(|items| items.iter().any(has_id))
    {
        scopes.push(0);
    }
    if let Some(paths) = get(project, "paths").and_then(Value::as_sequence) {
        for (index, path) in paths.iter().enumerate() {
            if get(path, "profiles")
                .and_then(Value::as_sequence)
                .is_some_and(|items| items.iter().any(has_id))
            {
                scopes.push(index + 1);
            }
        }
    }
    scopes
}
fn profile_entry(id: &str) -> Value {
    let mut map = Mapping::new();
    map.insert(key("id"), key(id));
    Value::Mapping(map)
}
fn set_profile_scopes(yaml: &mut Value, id: &str, scopes: &[usize]) {
    let Some(project) = get_mut(yaml, "project") else {
        return;
    };
    let update = |node: &mut Value, selected: bool| {
        if let Some(map) = node.as_mapping_mut() {
            let list = map
                .entry(key("profiles"))
                .or_insert(Value::Sequence(Vec::new()));
            if let Some(items) = list.as_sequence_mut() {
                items.retain(|entry| get(entry, "id").and_then(Value::as_str) != Some(id));
                if selected {
                    items.push(profile_entry(id));
                }
            }
        }
    };
    update(project, scopes.contains(&0));
    if let Some(paths) = get_mut(project, "paths").and_then(Value::as_sequence_mut) {
        for (index, path) in paths.iter_mut().enumerate() {
            update(path, !scopes.contains(&0) && scopes.contains(&(index + 1)));
        }
    }
}
fn profile_options(infos: &[MarketplaceInfo]) -> Vec<(String, String, String, String, bool)> {
    infos
        .iter()
        .flat_map(|info| {
            let market = info.name.clone().unwrap_or_else(|| {
                info.signature
                    .split('|')
                    .nth(1)
                    .unwrap_or("")
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .to_owned()
            });
            info.profiles
                .iter()
                .map(move |(id, name, category, forced)| {
                    (
                        format!("{id}@{market}"),
                        name.clone(),
                        category.clone(),
                        market.clone(),
                        *forced,
                    )
                })
        })
        .collect()
}
fn edit_skill_entry(
    tui: &mut Tui,
    yaml: &mut Value,
    selected: usize,
    root: &Path,
    target: Option<&Path>,
) -> Result<()> {
    let locations = skill_locations(yaml);
    let (old_scope, mut entry) = if let Some((scope, index, _)) = locations.get(selected) {
        let entry = skill_list_mut(yaml, *scope)
            .and_then(|v| v.get(*index))
            .cloned()
            .unwrap_or_else(|| template("skills"));
        (*scope, entry)
    } else {
        (None, template("skills"))
    };
    edit_node(tui, &mut entry, "skills", root, target, 0)?;
    let levels = path_choices(yaml);
    let old_level = old_scope.map_or(0, |i| i + 1);
    let choice = tui.select_field(
        "CONFIG",
        &["Level".into()],
        0,
        &levels,
        old_level,
        false,
        &[old_level],
    )?;
    let level = choice.and_then(|v| v.first().copied()).unwrap_or(old_level);
    if let Some((scope, index, _)) = locations.get(selected) {
        if let Some(list) = skill_list_mut(yaml, *scope) {
            list.remove(*index);
        }
    }
    if let Some(list) = skill_list_mut(yaml, if level == 0 { None } else { Some(level - 1) }) {
        list.push(entry);
    }
    Ok(())
}

fn section_details(
    yaml: &Value,
    selected: usize,
    target: Option<&Path>,
    infos: &[MarketplaceInfo],
) -> Vec<String> {
    let project = get(yaml, "project");
    match selected {
        0 => ["id", "name", "version"]
            .iter()
            .map(|field| {
                format!(
                    "{field:<16} {}",
                    get(yaml, field).map(string).unwrap_or_default()
                )
            })
            .collect(),
        1 => ["codex", "claude-code"]
            .iter()
            .map(|agent| {
                let enabled = get(yaml, "agents")
                    .and_then(Value::as_sequence)
                    .is_some_and(|v| v.iter().any(|e| e.as_str() == Some(agent)));
                format!("{}  {}", if enabled { "[✓]" } else { "[ ]" }, agent)
            })
            .collect(),
        2 => project
            .and_then(|p| get(p, "environmentVariables"))
            .map(summary)
            .unwrap_or_default(),
        3 => {
            let documentation = project.and_then(|p| get(p, "documentation"));
            let spec = project.and_then(|p| get(p, "specification"));
            let entry = |name: &str, field: &str| {
                documentation
                    .and_then(|d| get(d, name))
                    .and_then(|d| get(d, field))
                    .map(string)
                    .unwrap_or_default()
            };
            vec![
                format!("Arc42 · enabled    {}", entry("arc42", "enabled")),
                format!("Arc42 · path       {}", entry("arc42", "path")),
                format!("ADRs · enabled     {}", entry("adr", "enabled")),
                format!("ADRs · path        {}", entry("adr", "path")),
                format!(
                    "Spec-driven       {}",
                    spec.and_then(|s| get(s, "enabled"))
                        .map(string)
                        .unwrap_or_default()
                ),
                format!(
                    "Framework         {}",
                    spec.and_then(|s| get(s, "type"))
                        .map(string)
                        .unwrap_or_default()
                ),
            ]
        }
        4 => get(yaml, "marketplaces")
            .and_then(Value::as_sequence)
            .map(|entries| {
                entries
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| {
                        let info = infos.get(i);
                        let source = get(entry, "source").map(string).unwrap_or_default();
                        let name = info.and_then(|v| v.name.as_deref()).unwrap_or(&source);
                        let status = info.map(|v| v.status.as_str()).unwrap_or("Not fetched");
                        format!("{name}  ·  {status}")
                    })
                    .collect()
            })
            .unwrap_or_default(),
        5 => project
            .and_then(|p| get(p, "plugins"))
            .map(summary)
            .unwrap_or_default(),
        6 => {
            let mut rows = project
                .and_then(|p| get(p, "repository"))
                .map(summary)
                .unwrap_or_default();
            rows.push(format!(
                "Target directory        {}",
                target
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Not selected".into())
            ));
            rows
        }
        7 => project
            .and_then(|p| get(p, "paths"))
            .map(summary)
            .unwrap_or_default(),
        8 => {
            let levels = path_choices(yaml);
            let rows = profile_options(infos)
                .into_iter()
                .map(|(id, name, category, market, forced)| {
                    let scopes = profile_scopes(yaml, &id);
                    let level = if forced {
                        "Global".into()
                    } else if scopes.is_empty() {
                        "Off".into()
                    } else {
                        scopes
                            .iter()
                            .filter_map(|i| levels.get(*i))
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    format!("{category}  ·  {name}  ·  {level}  @  {market}")
                })
                .collect::<Vec<_>>();
            if rows.is_empty() {
                vec!["No indexed profiles".into()]
            } else {
                rows
            }
        }
        _ => skill_locations(yaml)
            .into_iter()
            .map(|(_, _, label)| label)
            .collect(),
    }
}

pub fn run(root: &Path, initial_target: Option<PathBuf>) -> Result<Option<ConfigResult>> {
    let path = root.join("project.yaml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => default_manifest(root),
        Err(e) => return Err(err(11, format!("Cannot read {}: {e}", path.display()))),
    };
    let mut yaml: Value = config::normalize_manifest(
        serde_yaml::from_str(&text)
            .map_err(|e| err(11, format!("Cannot parse {}: {e}", path.display())))?,
    );
    if let Some(map) = yaml.as_mapping_mut() {
        map.entry(key("version")).or_insert(key("0.1.0"));
        map.entry(key("marketplaces"))
            .or_insert(Value::Sequence(vec![]));
        if let Some(project) = map.get_mut(key("project")).and_then(Value::as_mapping_mut) {
            for field in ["environmentVariables", "plugins", "skills", "paths"] {
                project.entry(key(field)).or_insert(Value::Sequence(vec![]));
            }
            project.entry(key("documentation")).or_insert_with(|| serde_yaml::from_str(
                "arc42: {enabled: true, path: docs/arc42}\nadr: {enabled: true, path: docs/adrs}\n").expect("default documentation"));
            if let Some(spec) = project.get_mut(key("specification")) {
                fill_optional(spec, "specification");
            }
            if let Some(repository) = project.get_mut(key("repository")) {
                fill_optional(repository, "repository");
            }
        }
    }
    let mut tui = Tui::new()?;
    let mut infos = refresh_marketplaces(&mut tui, root, &yaml, &[])?;
    let mut target = initial_target;
    let mut checkout = false;
    let mut configure_profiles = false;
    let mut selected = 0usize;
    let mut focus_right = false;
    let mut right_cursor = 0usize;
    let sections = SECTIONS;
    let mut notice = String::new();
    loop {
        tui.pin_navigation(&SECTIONS, selected);
        let details = section_details(&yaml, selected, target.as_deref(), &infos);
        let collection = matches!(selected, 2 | 4 | 5 | 7 | 9);
        let mut rows = details.clone();
        if collection {
            rows.push("＋ Add entry".into());
        }
        if rows.is_empty() {
            rows.push("No entries".into());
        }
        right_cursor = right_cursor.min(rows.len() - 1);
        tui.draw(|frame| {
            let body = tui::shell(
                frame,
                "CONFIG",
                "PROJECT CONFIGURATION",
                "Choose a section to review or edit",
                if focus_right && collection {
                    "↑↓ Entry  ·  Enter Open  ·  a Add  ·  x Remove  ·  ← Back  ·  f Finish"
                } else if focus_right {
                    "↑↓ Field  ·  Space Toggle  ·  Enter Edit  ·  ← Back  ·  f Finish"
                } else {
                    "↑↓ Section  ·  Enter / → Details  ·  f Finish  ·  Esc Cancel"
                },
                get(&yaml, "id").map(string).unwrap_or_default().as_str(),
                if notice.is_empty() {
                    "Unsaved"
                } else {
                    &notice
                },
            );
            let [left, right] = tui::columns(body);
            tui::list_focus(
                frame,
                left,
                "SECTIONS",
                &sections.map(str::to_owned),
                selected,
                tui::TEAL,
                !focus_right,
            );
            tui::list_focus(
                frame,
                right,
                &sections[selected].to_uppercase(),
                &rows,
                right_cursor,
                tui::PURPLE,
                focus_right,
            );
        })?;
        match tui.key()?.code {
            KeyCode::Up if focus_right => right_cursor = right_cursor.saturating_sub(1),
            KeyCode::Down if focus_right => right_cursor = (right_cursor + 1).min(rows.len() - 1),
            KeyCode::Up => {
                selected = selected.saturating_sub(1);
                right_cursor = 0;
            }
            KeyCode::Down => {
                selected = (selected + 1).min(sections.len() - 1);
                right_cursor = 0;
            }
            KeyCode::Left | KeyCode::Esc if focus_right => focus_right = false,
            KeyCode::Esc => return Ok(None),
            KeyCode::Char('a') if focus_right && collection => {
                if selected == 9 {
                    right_cursor = skill_locations(&yaml).len();
                    edit_skill_entry(&mut tui, &mut yaml, right_cursor, root, target.as_deref())?;
                    continue;
                }
                if let Some(seq) = section_mut(&mut yaml, selected).and_then(Value::as_sequence_mut)
                {
                    let kind = match selected {
                        2 => "environmentVariables",
                        4 => "marketplaces",
                        5 => "plugins",
                        7 => "paths",
                        _ => "skills",
                    };
                    seq.push(template(kind));
                    right_cursor = seq.len() - 1;
                    if selected == 4 {
                        infos = refresh_marketplaces(&mut tui, root, &yaml, &infos)?;
                    }
                }
            }
            KeyCode::Char('x') if focus_right && collection => {
                if selected == 9 {
                    let locations = skill_locations(&yaml);
                    if let Some((scope, index, _)) = locations.get(right_cursor) {
                        if let Some(list) = skill_list_mut(&mut yaml, *scope) {
                            list.remove(*index);
                        }
                        right_cursor = right_cursor.min(skill_locations(&yaml).len());
                    }
                    continue;
                }
                if let Some(seq) = section_mut(&mut yaml, selected).and_then(Value::as_sequence_mut)
                {
                    if right_cursor < seq.len() {
                        seq.remove(right_cursor);
                        right_cursor = right_cursor.min(seq.len());
                    }
                    if selected == 4 {
                        infos = refresh_marketplaces(&mut tui, root, &yaml, &[])?;
                    }
                }
            }
            KeyCode::Char('f') => {
                let choice = tui.confirm(
                    "CONFIG",
                    "Save project.yaml and apply it to the target?",
                    &["Save and apply", "Save only", "Continue editing"],
                )?;
                if let Some(choice @ (0 | 1)) = choice {
                    let serialized = serde_yaml::to_string(&config::public_manifest(yaml.clone()))
                        .map_err(|e| err(11, format!("Cannot serialize project.yaml: {e}")))?;
                    if let Err(error) = config::validate_text(root, &serialized) {
                        let _ = tui.confirm("CONFIG", &error.message, &["Continue editing"])?;
                        notice = error.message;
                        continue;
                    }
                    if choice == 0 && target.is_none() {
                        selected = 6;
                        right_cursor = 3;
                        notice = "Select a target directory before applying".into();
                        continue;
                    }
                    return Ok(Some(ConfigResult {
                        yaml: serialized,
                        target,
                        apply: choice == 0,
                        checkout,
                        configure_profiles,
                    }));
                }
            }
            KeyCode::Enter | KeyCode::Right if !focus_right => {
                focus_right = true;
                right_cursor = 0;
            }
            KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') if focus_right => {
                notice.clear();
                match selected {
                    0 => {
                        let fields = ["id", "name", "version"].map(str::to_owned);
                        if let Some(value) = get_mut(&mut yaml, &fields[right_cursor]) {
                            edit_scalar(
                                &mut tui,
                                value,
                                "information",
                                &fields[right_cursor],
                                &fields,
                                right_cursor,
                                root,
                                target.as_deref(),
                                None,
                            )?;
                        }
                    }
                    1 => {
                        if let Some(value) = get_mut(&mut yaml, "agents") {
                            edit_node(&mut tui, value, "agents", root, target.as_deref(), 0)?;
                        }
                    }
                    3 => {
                        let fields = specification_fields();
                        let context = match right_cursor {
                            0 | 1 => "arc42",
                            2 | 3 => "adr",
                            _ => "specification",
                        };
                        let field = if right_cursor == 5 {
                            "type"
                        } else if right_cursor.is_multiple_of(2) {
                            "enabled"
                        } else {
                            "path"
                        };
                        if let Some(value) = specification_field_mut(&mut yaml, right_cursor) {
                            edit_scalar(
                                &mut tui,
                                value,
                                context,
                                field,
                                &fields,
                                right_cursor,
                                root,
                                target.as_deref(),
                                None,
                            )?;
                        }
                        if right_cursor == 5 {
                            let system = get(&yaml, "project")
                                .and_then(|p| get(p, "specification"))
                                .and_then(|s| get(s, "type"))
                                .and_then(Value::as_str)
                                .unwrap_or("openspec");
                            let path = if system == "speckit" {
                                ".specify"
                            } else {
                                "openspec"
                            };
                            fs::create_dir_all(root.join(path)).map_err(|e| {
                                err(11, format!("Cannot create specification directory: {e}"))
                            })?;
                            if let Some(spec) = get_mut(&mut yaml, "project")
                                .and_then(|p| get_mut(p, "specification"))
                            {
                                spec.as_mapping_mut()
                                    .expect("specification")
                                    .insert(key("path"), key(path));
                            }
                        }
                    }
                    6 => {
                        let repo = section_mut(&mut yaml, 6).expect("repository");
                        fill_optional(repo, "repository");
                        let map_len = repo.as_mapping().map(Mapping::len).unwrap_or(0);
                        if right_cursor >= map_len {
                            let start = target
                                .as_deref()
                                .filter(|p| p.is_dir())
                                .or_else(|| root.parent())
                                .unwrap_or(root);
                            if let Some(chosen) = tui.browse(start, "Select target directory")? {
                                target = Some(chosen);
                                checkout |= prepare_checkout(&mut tui, root, &yaml, &mut target)?;
                            }
                        } else {
                            let map = repo.as_mapping_mut().expect("repository fields");
                            let fields = labels(map);
                            let field = fields[right_cursor].clone();
                            let kind = map
                                .get(key("type"))
                                .and_then(Value::as_str)
                                .map(str::to_owned);
                            let value = map.get_mut(key(&field)).expect("field");
                            edit_scalar(
                                &mut tui,
                                value,
                                "repository",
                                &field,
                                &fields,
                                right_cursor,
                                root,
                                target.as_deref(),
                                kind.as_deref(),
                            )?;
                            if matches!(field.as_str(), "type" | "source" | "ref")
                                && target.is_some()
                            {
                                checkout |= prepare_checkout(&mut tui, root, &yaml, &mut target)?;
                            }
                        }
                    }
                    8 => {
                        let options = profile_options(&infos);
                        if let Some((id, name, _, _, false)) = options.get(right_cursor) {
                            let levels = path_choices(&yaml);
                            let checked = profile_scopes(&yaml, id);
                            if let Some(mut choice) = tui.select_field(
                                "CONFIG",
                                std::slice::from_ref(name),
                                0,
                                &levels,
                                0,
                                true,
                                &checked,
                            )? {
                                if choice.contains(&0) {
                                    choice = vec![0];
                                }
                                set_profile_scopes(&mut yaml, id, &choice);
                                configure_profiles = true;
                            }
                        }
                    }
                    9 => {
                        edit_skill_entry(
                            &mut tui,
                            &mut yaml,
                            right_cursor,
                            root,
                            target.as_deref(),
                        )?;
                    }
                    _ => {
                        let kind = match selected {
                            2 => "environmentVariables",
                            4 => "marketplaces",
                            5 => "plugins",
                            7 => "paths",
                            _ => "paths",
                        };
                        if let Some(seq) =
                            section_mut(&mut yaml, selected).and_then(Value::as_sequence_mut)
                        {
                            if right_cursor >= seq.len() {
                                seq.push(template(kind));
                                right_cursor = seq.len() - 1;
                            }
                            if let Some(entry) = seq.get_mut(right_cursor) {
                                if selected == 5 {
                                    edit_plugin(&mut tui, entry, &infos)?;
                                } else {
                                    edit_node(&mut tui, entry, kind, root, target.as_deref(), 0)?;
                                }
                            }
                        }
                        if selected == 4 {
                            infos = refresh_marketplaces(&mut tui, root, &yaml, &infos)?;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
