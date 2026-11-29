//! The wire types and routes of the ApexSSL JSON API.
//!
//! Each type derives `Serialize` or `Deserialize`, `TS` and `JsonSchema`, and reaches the
//! generated files through a route in [`routes`]. Run
//! `cargo run -p apexssl-protocol --bin export-types` after changing either, and `-- --check`
//! to verify that the committed output has not drifted.

mod domains;
mod error;
pub mod export;
mod health;
mod identity;
mod projects;
pub mod routes;
mod rules;
mod settings;
mod stats;

pub use domains::*;
pub use error::{ErrorBody, ErrorCode, ErrorDetail};
pub use health::{Health, HealthStatus};
pub use identity::*;
pub use projects::*;
pub use rules::*;
pub use settings::{Settings, SettingsUpdate};
pub use stats::*;
