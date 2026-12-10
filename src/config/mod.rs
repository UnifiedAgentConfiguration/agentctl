mod diagnostics;
mod parser;
mod source;
mod types;

pub use parser::load;
pub use source::{
    canonical, git_source, inside, marketplace_source, repository_source, safe_relative,
};
pub use types::{
    Config, EnvVar, GitSource, Manifest, Marketplace, MarketplaceType, Plugin, Project,
    ProjectPath, Repository, SpecSystem, Specification,
};
