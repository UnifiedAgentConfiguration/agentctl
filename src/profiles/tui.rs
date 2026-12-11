use super::{Activation, Profile, Selection};
use crate::console::tui::{self, Tui};
use crate::{err, Result};
use crossterm::event::KeyCode;
use ratatui::layout::Constraint;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Cell, Row, Table, TableState};

#[derive(Clone)]
struct HookChoice {
    id: String,
    event: String,
    kind: &'static str,
    enabled: bool,
}

struct Group {
    selection: Selection,
    name: String,
    hooks: Vec<HookChoice>,
    forced: bool,
}

pub(super) fn select(
    profiles: &[Profile],
    previous: &[Selection],
    scopes: &[String],
    workspace: &str,
) -> Result<Vec<Selection>> {
    let mut offered = profiles.iter().collect::<Vec<_>>();
    offered.sort_by(|a, b| (&a.marketplace, &a.name).cmp(&(&b.marketplace, &b.name)));
    let mut matrix = offered
        .iter()
        .map(|p| {
            scopes
                .iter()
                .map(|scope| {
                    if p.activation == Activation::Forced {
                        scope == "."
                    } else {
                        previous.iter().any(|s| {
                            s.marketplace == p.marketplace && s.profile == p.id && s.scope == *scope
                        })
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for row in &mut matrix {
        if row[0] {
            for cell in row.iter_mut().skip(1) {
                *cell = false;
            }
        }
    }
    let mut tui = Tui::new()?;
    let mut row = 0usize;
    let mut col = 0usize;
    loop {
        tui.draw(|frame| {
            let body = tui::shell(
                frame,
                "SETUP",
                "2 / 3 · Conformance profiles",
                "Where should each profile be active?",
                "↑↓ Profile  ·  ←→ Scope  ·  Space Toggle  ·  Enter Hooks  ·  Esc Back",
                workspace,
                &format!("{} profiles", offered.len()),
            );
            let mut headings = vec![Cell::from("CATEGORY / PROFILE")];
            headings.extend(scopes.iter().map(|scope| {
                Cell::from(if scope == "." {
                    "GLOBAL".to_owned()
                } else {
                    scope.clone()
                })
            }));
            let header = Row::new(headings).style(
                Style::default()
                    .fg(tui::PURPLE)
                    .add_modifier(Modifier::BOLD),
            );
            let rows = offered
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let mut cells = vec![Cell::from(format!(
                        "{} / {}  ·  {}{}",
                        p.category,
                        p.name,
                        p.marketplace,
                        if p.activation == Activation::Forced {
                            "  [required]"
                        } else {
                            ""
                        }
                    ))];
                    cells.extend(scopes.iter().enumerate().map(|(j, _)| {
                        let mark = if matrix[i][j] || (j > 0 && matrix[i][0]) {
                            "[✓]"
                        } else {
                            "[×]"
                        };
                        let color = if j > 0 && matrix[i][0] {
                            tui::DIM
                        } else if matrix[i][j] {
                            tui::LIME
                        } else {
                            tui::RED
                        };
                        Cell::from(mark).style(Style::default().fg(color))
                    }));
                    Row::new(cells).height(2)
                })
                .collect::<Vec<_>>();
            let widths = std::iter::once(Constraint::Percentage(44))
                .chain((0..scopes.len()).map(|_| Constraint::Ratio(56, scopes.len() as u32 * 100)))
                .collect::<Vec<_>>();
            let mut state = TableState::default()
                .with_selected(Some(row))
                .with_selected_column(Some(col + 1));
            frame.render_stateful_widget(
                Table::new(rows, widths)
                    .header(header)
                    .block(tui::box_block("PROFILES BY MARKETPLACE", tui::TEAL))
                    .row_highlight_style(Style::default().bg(crate::ui::theme::SELECTED))
                    .column_highlight_style(Style::default().add_modifier(Modifier::BOLD))
                    .cell_highlight_style(
                        Style::default()
                            .bg(tui::TEAL)
                            .fg(tui::BG)
                            .add_modifier(Modifier::BOLD),
                    ),
                body,
                &mut state,
            );
        })?;
        match tui.key()?.code {
            KeyCode::Up => row = row.saturating_sub(1),
            KeyCode::Down => row = (row + 1).min(offered.len().saturating_sub(1)),
            KeyCode::Left => col = col.saturating_sub(1),
            KeyCode::Right => col = (col + 1).min(scopes.len() - 1),
            KeyCode::Char(' ')
                if !offered.is_empty() && offered[row].activation == Activation::Optional =>
            {
                if col == 0 {
                    matrix[row][0] = !matrix[row][0];
                    if matrix[row][0] {
                        for value in matrix[row].iter_mut().skip(1) {
                            *value = false;
                        }
                    }
                } else if !matrix[row][0] {
                    matrix[row][col] = !matrix[row][col];
                }
            }
            KeyCode::Enter => break,
            KeyCode::Esc => return Err(err(2, "Profile selection cancelled.")),
            _ => {}
        }
    }
    let mut groups = Vec::new();
    for (i, p) in offered.iter().enumerate() {
        for (j, scope) in scopes.iter().enumerate() {
            if !matrix[i][j] {
                continue;
            }
            let prior = previous
                .iter()
                .find(|s| s.marketplace == p.marketplace && s.profile == p.id && s.scope == *scope);
            let hooks = p
                .ai_hooks
                .iter()
                .map(|h| HookChoice {
                    id: format!("ai:{}", h.id),
                    event: h.event.clone(),
                    kind: "AI",
                    enabled: p.activation == Activation::Forced
                        || prior.is_some_and(|s| s.hooks.contains(&format!("ai:{}", h.id))),
                })
                .chain(
                    p.git_hooks
                        .iter()
                        .filter(|_| scope == ".")
                        .map(|h| HookChoice {
                            id: format!("git:{}", h.id),
                            event: h.event.clone(),
                            kind: "Git",
                            enabled: p.activation == Activation::Forced
                                || prior
                                    .is_some_and(|s| s.hooks.contains(&format!("git:{}", h.id))),
                        }),
                )
                .collect::<Vec<_>>();
            groups.push(Group {
                selection: Selection {
                    marketplace: p.marketplace.clone(),
                    profile: p.id.clone(),
                    scope: scope.clone(),
                    hooks: Vec::new(),
                },
                name: p.name.clone(),
                hooks,
                forced: p.activation == Activation::Forced,
            });
        }
    }
    if groups.iter().any(|g| !g.hooks.is_empty()) {
        select_hooks(&mut tui, &mut groups, workspace)?;
    } else if tui.confirm(
        "SETUP",
        "Apply these profile selections?",
        &["Apply selections", "Cancel"],
    )? != Some(0)
    {
        return Err(err(2, "Profile selection cancelled."));
    }
    Ok(groups
        .into_iter()
        .filter(|g| !g.forced)
        .map(|mut g| {
            g.selection.hooks = g
                .hooks
                .into_iter()
                .filter_map(|h| h.enabled.then_some(h.id))
                .collect();
            g.selection
        })
        .collect())
}

fn select_hooks(tui: &mut Tui, groups: &mut [Group], workspace: &str) -> Result<()> {
    let mut group = 0usize;
    let mut hook = 0usize;
    let mut focus_hooks = false;
    loop {
        tui.draw(|frame| {
            let body = tui::shell(
                frame,
                "SETUP",
                "3 / 3 · Hooks",
                "Which hooks should be active?",
                "↑↓ Select  ·  ←→ Switch pane  ·  Space Toggle  ·  Enter Apply  ·  Esc Back",
                workspace,
                &format!("{} profile scopes", groups.len()),
            );
            let [left, right] = tui::columns(body);
            let labels = groups
                .iter()
                .map(|g| {
                    format!(
                        "{}  /  {}@{}{}",
                        if g.selection.scope == "." {
                            "ROOT"
                        } else {
                            &g.selection.scope
                        },
                        g.name,
                        g.selection.marketplace,
                        if g.forced { " [required]" } else { "" }
                    )
                })
                .collect::<Vec<_>>();
            tui::list_focus(
                frame,
                left,
                "PATH / PROFILE",
                &labels,
                group,
                tui::TEAL,
                !focus_hooks,
            );
            let hooks = &groups[group].hooks;
            let lines = if hooks.is_empty() {
                vec!["No selectable hooks".into()]
            } else {
                hooks
                    .iter()
                    .map(|h| {
                        format!(
                            "{}   {}   {}   {}",
                            if h.enabled { "[✓]" } else { "[×]" },
                            h.id,
                            h.event,
                            h.kind
                        )
                    })
                    .collect::<Vec<_>>()
            };
            tui::list_focus(
                frame,
                right,
                "HOOK / EVENT / TYPE",
                &lines,
                hook.min(lines.len() - 1),
                tui::PURPLE,
                focus_hooks,
            );
        })?;
        match tui.key()?.code {
            KeyCode::Tab => focus_hooks = !focus_hooks,
            KeyCode::Left => focus_hooks = false,
            KeyCode::Right => focus_hooks = true,
            KeyCode::Up if focus_hooks => hook = hook.saturating_sub(1),
            KeyCode::Down if focus_hooks => {
                hook = (hook + 1).min(groups[group].hooks.len().saturating_sub(1))
            }
            KeyCode::Up => {
                group = group.saturating_sub(1);
                hook = 0;
            }
            KeyCode::Down => {
                group = (group + 1).min(groups.len() - 1);
                hook = 0;
            }
            KeyCode::Char(' ')
                if focus_hooks && !groups[group].forced && !groups[group].hooks.is_empty() =>
            {
                groups[group].hooks[hook].enabled = !groups[group].hooks[hook].enabled;
            }
            KeyCode::Enter => {
                if tui.confirm(
                    "SETUP",
                    "Apply these profile and hook selections?",
                    &["Apply selections", "Continue editing"],
                )? == Some(0)
                {
                    return Ok(());
                }
            }
            KeyCode::Esc => return Err(err(2, "Hook selection cancelled.")),
            _ => {}
        }
    }
}
