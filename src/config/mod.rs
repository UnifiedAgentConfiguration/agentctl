mod parser;
mod source;
mod types;

pub use parser::load;
pub use source::{canonical, git_source, inside, marketplace_source, safe_relative};
pub use types::{
    Config, EnvVar, GitSource, Manifest, Marketplace, MarketplaceType, Module, Plugin, Project,
    SpecSystem, Specification,
};
