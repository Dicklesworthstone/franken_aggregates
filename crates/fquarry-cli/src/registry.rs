//! The commands of the `fquarry` program (BD-002).
//!
//! `registry/generated.rs` holds `registries/verbs.toml` joined to `registries/scope.toml`, as `xtask gen-verbs`
//! wrote it. The parser, the robot documentation, the completions and the remedies all read this one table, so a
//! command that the active milestone does not admit is in none of them.

use std::ops::Deref;

use fquarry_core::verbs::VerbRegistry;

pub use fquarry_core::registry::ScopeMilestone as Milestone;
pub use fquarry_core::verbs::{OptionSpec, OptionValue, PositionalSpec, REGISTRY_SCHEMA, VerbSpec};

#[rustfmt::skip]
mod generated;

/// The effective view, with the parser of `crate::parser` on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry(VerbRegistry);

impl Registry {
    /// The table that this program was built with.
    pub fn embedded() -> Result<Self, String> {
        VerbRegistry::from_table(generated::table()).map(Self)
    }

    /// The view of other registries, for the tests of the join and of later milestones.
    pub fn from_toml(verbs: &str, scope: &str) -> Result<Self, String> {
        VerbRegistry::from_toml(verbs, scope).map(Self)
    }
}

impl Deref for Registry {
    type Target = VerbRegistry;

    fn deref(&self) -> &VerbRegistry {
        &self.0
    }
}
