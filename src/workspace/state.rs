use crate::config::{canonical, inside, load, repository_source};
use crate::{err, home, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub source: PathBuf,
    pub target: PathBuf,
    pub directory: bool,
    pub relative: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub schema_version: u32,
    pub id: String,
    pub config_root: PathBuf,
    pub project_id: String,
    pub manifest_digest: String,
    pub repository_source: String,
    pub target_root: Option<PathBuf>,
    pub project_roots: Vec<PathBuf>,
    pub links: Vec<Link>,
}

pub fn id(root: &Path) -> Result<String> {
    let text = root
        .to_str()
        .ok_or_else(|| err(10, "Config path is not UTF-8"))?;
    Ok(format!("{:x}", Sha256::digest(text.as_bytes())))
}

pub fn state_dir(workspace: &Workspace) -> Result<PathBuf> {
    Ok(home()?.join(".agentctl/workspaces").join(&workspace.id))
}

fn state_path(workspace: &Workspace) -> Result<PathBuf> {
    Ok(state_dir(workspace)?.join("workspace.json"))
}

pub(super) fn save(workspace: &Workspace) -> Result<()> {
    let path = state_path(workspace)?;
    fs::create_dir_all(path.parent().expect("state parent"))
        .map_err(|e| err(1, format!("Cannot create state directory: {e}")))?;
    let mut temporary = tempfile::NamedTempFile::new_in(path.parent().expect("state parent"))
        .map_err(|e| err(1, format!("Cannot stage workspace state: {e}")))?;
    serde_json::to_writer_pretty(&mut temporary, workspace)
        .map_err(|e| err(1, format!("Cannot serialize workspace: {e}")))?;
    temporary
        .write_all(b"\n")
        .map_err(|e| err(1, format!("Cannot write workspace: {e}")))?;
    temporary
        .persist(path)
        .map_err(|e| err(1, format!("Cannot activate workspace: {}", e.error)))?;
    Ok(())
}

pub(super) struct Lock(File);
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.0);
    }
}
pub(super) fn lock(workspace: &Workspace) -> Result<Lock> {
    let dir = state_dir(workspace)?;
    fs::create_dir_all(&dir).map_err(|e| err(19, format!("Cannot create state directory: {e}")))?;
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(dir.join("mutation.lock"))
        .map_err(|e| err(19, format!("Cannot open lock: {e}")))?;
    file.try_lock_exclusive()
        .map_err(|e| err(19, format!("Workspace is locked: {e}")))?;
    Ok(Lock(file))
}

pub fn preview(root: &Path) -> Result<Workspace> {
    let config = load(root)?;
    if let Some(existing) = get(&config.root)? {
        return Ok(existing);
    }
    let workspace = Workspace {
        schema_version: 2,
        id: id(&config.root)?,
        config_root: config.root.clone(),
        project_id: config.manifest.id.clone(),
        manifest_digest: config.digest.clone(),
        repository_source: repository_source(&config)?,
        target_root: None,
        project_roots: Vec::new(),
        links: Vec::new(),
    };
    Ok(workspace)
}

pub fn init(root: &Path) -> Result<Workspace> {
    let workspace = preview(root)?;
    if get(&workspace.config_root)?.is_some() {
        return Ok(workspace);
    }
    let _guard = lock(&workspace)?;
    save(&workspace)?;
    Ok(workspace)
}

pub fn get(root: &Path) -> Result<Option<Workspace>> {
    let root = canonical(root)?;
    let path = home()?
        .join(".agentctl/workspaces")
        .join(id(&root)?)
        .join("workspace.json");
    if !path.exists() {
        return Ok(None);
    }
    let workspace: Workspace = serde_json::from_slice(
        &fs::read(path).map_err(|e| err(10, format!("Cannot read workspace: {e}")))?,
    )
    .map_err(|e| err(10, format!("Invalid workspace state: {e}")))?;
    if workspace.schema_version != 2 || workspace.config_root != root {
        return Err(err(10, "Workspace state identity does not match"));
    }
    Ok(Some(workspace))
}

pub fn list() -> Result<Vec<Workspace>> {
    let root = home()?.join(".agentctl/workspaces");
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut values = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| err(10, format!("Cannot list workspaces: {e}")))? {
        let path = entry
            .map_err(|e| err(10, e.to_string()))?
            .path()
            .join("workspace.json");
        if let Ok(bytes) = fs::read(path) {
            if let Ok(workspace) = serde_json::from_slice::<Workspace>(&bytes) {
                if workspace.schema_version == 2 && workspace.id == id(&workspace.config_root)? {
                    values.push(workspace);
                }
            }
        }
    }
    values.sort_by(|a, b| a.config_root.cmp(&b.config_root));
    Ok(values)
}

pub fn discover(selector: Option<&Path>, cwd: &Path) -> Result<Workspace> {
    if let Some(root) = selector {
        return get(root)?.ok_or_else(|| err(10, format!("No workspace registration for {}. Run 'agentctl setup {} --target CODE_DIR' first.", root.display(), root.display())));
    }
    let cwd = canonical(cwd)?;
    let matches: Vec<_> = list()?
        .into_iter()
        .filter(|w| {
            inside(&cwd, &w.config_root)
                || w.target_root
                    .as_ref()
                    .is_some_and(|root| inside(&cwd, root))
        })
        .collect();
    match matches.len() {
        0 => Err(err(10, "No workspace associated with this directory")),
        1 => Ok(matches.into_iter().next().expect("one workspace")),
        _ => Err(err(
            10,
            "Multiple workspaces match this directory. Pass --workspace PRIVATE_DIR to select one.",
        )),
    }
}
