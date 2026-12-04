//! The records Volsa keeps in the spirit of IEC 62304 and ISO 14971, held to the code.

mod checks;
#[cfg(test)]
mod checks_tests;
mod tables;
#[cfg(test)]
mod tables_tests;
mod tags;
#[cfg(test)]
mod tags_tests;

/// The list of requirements, from the root of the repository.
pub const REQUIREMENTS: &str = "docs/quality/requirements.md";
/// The risk register, from the root of the repository.
pub const RISKS: &str = "docs/quality/risk-register.md";
