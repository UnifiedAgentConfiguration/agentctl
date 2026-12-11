use super::tui::Tui;
use crate::{err, Result};

pub fn select_with_defaults(
    title: &str,
    rows: &[String],
    multi: bool,
    defaults: &[usize],
) -> Result<Vec<usize>> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut tui = Tui::new()?;
    tui.choose(title, rows, multi, defaults)?
        .ok_or_else(|| err(2, "Selection cancelled."))
}

pub fn select(title: &str, rows: &[String], multi: bool) -> Result<Vec<usize>> {
    select_with_defaults(title, rows, multi, &[])
}
