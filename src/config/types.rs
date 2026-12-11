use crate::{err, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub kind: String,
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    pub id: String,
    pub name: String,
    pub agents: Vec<String>,
    #[serde(default)]
    pub marketplaces: Vec<Marketplace>,
    pub project: Project,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marketplace {
    #[serde(rename = "type")]
    pub source_type: MarketplaceType,
    pub source: String,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    pub sparse: Option<String>,
    #[serde(default)]
    pub agentctl: bool,
    #[serde(default = "default_plugins")]
    pub plugins: bool,
    #[serde(default)]
    pub agents: Vec<String>,
}

fn default_plugins() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum MarketplaceType {
    Local,
    Github,
    Remote,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub repository: Repository,
    #[serde(rename = "environmentVariables", default)]
    pub environment_variables: Vec<EnvVar>,
    pub specification: Specification,
    #[serde(default)]
    pub plugins: Vec<Plugin>,
    #[serde(default)]
    pub skills: Vec<SkillDeclaration>,
    #[serde(default)]
    pub paths: Vec<ProjectPath>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    #[serde(rename = "type")]
    pub source_type: MarketplaceType,
    pub source: String,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvVar {
    pub key: String,
    pub value: serde_yaml::Value,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Specification {
    pub path: String,
    #[serde(rename = "type")]
    pub system: SpecSystem,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SpecSystem {
    Openspec,
    Speckit,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectPath {
    pub path: String,
    #[serde(rename = "environmentVariables", default)]
    pub environment_variables: Vec<EnvVar>,
    #[serde(default, deserialize_with = "present_value")]
    pub(crate) plugins: Option<serde_yaml::Value>,
    #[serde(default)]
    pub skills: Vec<SkillDeclaration>,
}

fn present_value<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<serde_yaml::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde_yaml::Value::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillDeclaration {
    #[serde(rename = "type")]
    pub source_type: MarketplaceType,
    pub source: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub id: String,
    pub version: Option<String>,
    #[serde(default)]
    pub agents: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub digest: String,
    pub spec_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitSource {
    pub source: String,
    pub repository: String,
    pub reference: Option<String>,
}

impl EnvVar {
    pub fn string_value(&self) -> Result<String> {
        match &self.value {
            serde_yaml::Value::String(value) => Ok(value.clone()),
            serde_yaml::Value::Number(value) => Ok(value.to_string()),
            serde_yaml::Value::Bool(value) => Ok(value.to_string()),
            _ => Err(err(
                11,
                format!(
                    "Environment variable {} needs a string, number, or boolean value",
                    self.key
                ),
            )),
        }
    }
}
