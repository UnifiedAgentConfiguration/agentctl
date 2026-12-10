mod diagnostics;
mod parser;
mod source;
mod types;
mod version;

pub(crate) use diagnostics::ConfigSource;
pub use parser::{load, valid_identifier};
pub use source::{
    canonical, git_source, inside, marketplace_source, repository_source, safe_relative,
};
pub use types::{
    Config, EnvVar, GitSource, Manifest, Marketplace, MarketplaceType, Plugin, Project,
    ProjectPath, Repository, SkillDeclaration, SpecSystem, Specification,
};

pub(crate) use version::version_matches;
