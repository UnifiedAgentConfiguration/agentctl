use super::init_screen;
use super::input::is_interactive;
use crate::Result;
use std::path::{Path, PathBuf};

pub struct InitAnswers {
    pub root: PathBuf,
    pub id: String,
    pub name: String,
    pub repository_type: String,
    pub repository: String,
    pub agents: Vec<String>,
    pub specification_type: String,
    pub specification_path: String,
}

pub fn collect_init_answers(
    root: &Path,
    default_id: &str,
    default_name: &str,
    interactive: bool,
) -> Result<InitAnswers> {
    let answers = InitAnswers {
        root: root.to_path_buf(),
        id: default_id.to_string(),
        name: default_name.to_string(),
        repository_type: "github".into(),
        repository: String::new(),
        agents: vec!["codex".into(), "claude-code".into()],
        specification_type: "openspec".into(),
        specification_path: "openspec".into(),
    };
    if interactive && is_interactive() {
        init_screen::run(root, answers)
    } else {
        Ok(answers)
    }
}
