use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, ListItem, Padding};

pub const CANVAS: Color = Color::Rgb(7, 25, 31);
pub const PANEL: Color = Color::Rgb(12, 37, 45);
pub const BORDER: Color = Color::Rgb(29, 77, 88);
pub const FOCUSED_BORDER: Color = Color::Rgb(45, 168, 179);
pub const LIME: Color = Color::Rgb(163, 230, 53);
pub const TEXT: Color = Color::Rgb(226, 241, 244);
pub const MUTED: Color = Color::Rgb(124, 158, 168);
pub const SELECTED: Color = Color::Rgb(20, 58, 69);
pub const ERROR: Color = Color::Rgb(238, 116, 121);

pub fn panel(title: &str, focused: bool) -> Block<'static> {
    panel_with_background(title, focused, PANEL)
}

pub fn panel_with_background(title: &str, focused: bool, background: Color) -> Block<'static> {
    Block::default()
        .title(title.to_owned())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if focused { FOCUSED_BORDER } else { BORDER }))
        .padding(Padding::new(2, 2, 1, 1))
        .style(Style::default().bg(background).fg(TEXT))
}

pub fn badge(label: impl Into<String>) -> Span<'static> {
    Span::styled(
        format!(" {} ", label.into()),
        Style::default()
            .fg(LIME)
            .bg(SELECTED)
            .add_modifier(Modifier::BOLD),
    )
}

pub fn key_badge(label: impl Into<String>) -> Span<'static> {
    Span::styled(
        format!(" {} ", label.into()),
        Style::default()
            .fg(TEXT)
            .bg(SELECTED)
            .add_modifier(Modifier::BOLD),
    )
}

pub fn item(label: impl Into<String>, active: bool) -> ListItem<'static> {
    ListItem::new(Line::from(vec![
        Span::styled(
            if active { "▸ " } else { "  " },
            Style::default().fg(if active { LIME } else { PANEL }),
        ),
        Span::styled(
            label.into(),
            Style::default()
                .fg(if active { TEXT } else { MUTED })
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
    ]))
    .style(if active {
        Style::default().bg(SELECTED)
    } else {
        Style::default()
    })
}

pub fn selected_style() -> Style {
    Style::default()
        .bg(SELECTED)
        .fg(TEXT)
        .add_modifier(Modifier::BOLD)
}
