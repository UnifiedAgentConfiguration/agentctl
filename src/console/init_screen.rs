use super::init::InitAnswers;
use super::tui::{self, Tui};
use crate::config::git_source;
use crate::{err, Result};
use crossterm::event::KeyCode;
use std::path::Path;

fn valid_source(kind: &str, value: &str) -> bool {
    if kind == "local" {
        return !value.trim().is_empty() && !value.chars().any(char::is_control);
    }
    let Ok(parsed) = git_source(value) else {
        return false;
    };
    let shorthand = !parsed.source.contains("://") && !parsed.source.starts_with("git@");
    shorthand == (kind == "github")
}

pub fn run(_root: &Path, mut answers: InitAnswers) -> Result<InitAnswers> {
    let mut tui = Tui::new()?;
    let mut selected = 0usize;
    let mut notice = String::new();
    loop {
        let labels = [
            "Config directory",
            "Project ID",
            "Project name",
            "Repository type",
            "Repository source",
            "Agents",
            "Specification system",
        ]
        .map(str::to_owned);
        let values = [
            answers.root.display().to_string(),
            answers.id.clone(),
            answers.name.clone(),
            answers.repository_type.clone(),
            if answers.repository.is_empty() {
                "Not set".into()
            } else {
                answers.repository.clone()
            },
            answers.agents.join(", "),
            answers.specification_type.clone(),
        ];
        let details = match selected {
            3 => ["github", "remote", "local"]
                .iter()
                .map(|kind| {
                    format!(
                        "{} {kind}",
                        if *kind == answers.repository_type {
                            "●"
                        } else {
                            "○"
                        }
                    )
                })
                .collect::<Vec<_>>(),
            5 => ["codex", "claude-code"]
                .iter()
                .map(|agent| {
                    format!(
                        "{} {agent}",
                        if answers.agents.iter().any(|a| a == agent) {
                            "●"
                        } else {
                            "○"
                        }
                    )
                })
                .collect(),
            6 => ["openspec", "speckit"]
                .iter()
                .map(|system| {
                    format!(
                        "{} {system}",
                        if *system == answers.specification_type {
                            "●"
                        } else {
                            "○"
                        }
                    )
                })
                .collect(),
            _ => vec![values[selected].clone()],
        };
        tui.draw(|frame| {
            let body = tui::shell(
                frame,
                "INIT",
                "01 / 01  ·  Project details",
                "Choose a field to configure the new project",
                "↑↓ Field  ·  Enter / → Edit  ·  f Finish  ·  Esc Cancel",
                &answers.id,
                if notice.is_empty() {
                    "Unsaved"
                } else {
                    &notice
                },
            );
            let [left, right] = tui::columns(body);
            tui::list(frame, left, "PROJECT DETAILS", &labels, selected, tui::TEAL);
            tui::details(frame, right, &labels[selected].to_uppercase(), &details);
        })?;
        match tui.key()?.code {
            KeyCode::Up => selected = selected.saturating_sub(1),
            KeyCode::Down => selected = (selected + 1).min(labels.len() - 1),
            KeyCode::Esc => return Err(err(2, "Initialization cancelled.")),
            KeyCode::Char('f') => {
                if answers.repository.is_empty() {
                    notice = "Set a repository source before finishing".into();
                    selected = 4;
                    continue;
                }
                if tui.confirm(
                    "INIT",
                    "Create this project configuration?",
                    &["Create project", "Continue editing"],
                )? == Some(0)
                {
                    return Ok(answers);
                }
            }
            KeyCode::Enter | KeyCode::Right => {
                notice.clear();
                match selected {
                    0 => {
                        let start = if answers.root.is_dir() {
                            answers.root.as_path()
                        } else {
                            answers
                                .root
                                .parent()
                                .filter(|p| p.is_dir())
                                .unwrap_or(Path::new("."))
                        };
                        if let Some(path) = tui.browse(start, "Select the config directory")? {
                            answers.root = path;
                        }
                    }
                    1 | 2 | 4 => {
                        let initial = match selected {
                            1 => &answers.id,
                            2 => &answers.name,
                            _ => &answers.repository,
                        };
                        if selected == 4 && answers.repository_type == "local" {
                            if let Some(path) =
                                tui.browse(Path::new("."), "Select repository source")?
                            {
                                answers.repository = path.display().to_string();
                            }
                        } else if let Some(value) =
                            tui.edit_field("INIT", &labels, selected, initial)?
                        {
                            let valid = match selected {
                                1 => {
                                    !value.is_empty()
                                        && value.chars().all(|c| {
                                            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'
                                        })
                                }
                                2 => !value.is_empty(),
                                _ => {
                                    !value.is_empty()
                                        && valid_source(&answers.repository_type, &value)
                                }
                            };
                            if valid {
                                match selected {
                                    1 => answers.id = value,
                                    2 => answers.name = value,
                                    _ => answers.repository = value,
                                }
                            } else {
                                notice = "Invalid value for this field".into();
                            }
                        }
                    }
                    3 | 6 => {
                        let choices = if selected == 3 {
                            vec!["github".into(), "remote".into(), "local".into()]
                        } else {
                            vec!["openspec".into(), "speckit".into()]
                        };
                        let current = choices
                            .iter()
                            .position(|v| *v == values[selected])
                            .unwrap_or(0);
                        if let Some(choice) = tui.select_field(
                            "INIT",
                            &labels,
                            selected,
                            &choices,
                            current,
                            false,
                            &[current],
                        )? {
                            if selected == 3 {
                                if answers.repository_type != choices[choice[0]] {
                                    answers.repository_type = choices[choice[0]].clone();
                                    answers.repository.clear();
                                }
                            } else {
                                answers.specification_type = choices[choice[0]].clone();
                                answers.specification_path = if choice[0] == 0 {
                                    "openspec"
                                } else {
                                    ".specify"
                                }
                                .into();
                            }
                        }
                    }
                    5 => {
                        let choices = vec!["codex".into(), "claude-code".into()];
                        let checked = choices
                            .iter()
                            .enumerate()
                            .filter_map(|(i, v)| answers.agents.contains(v).then_some(i))
                            .collect::<Vec<_>>();
                        if let Some(choice) = tui
                            .select_field("INIT", &labels, selected, &choices, 0, true, &checked)?
                        {
                            if choice.is_empty() {
                                notice = "Choose at least one agent".into();
                            } else {
                                answers.agents =
                                    choice.iter().map(|i| choices[*i].clone()).collect();
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
