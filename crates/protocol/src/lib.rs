//! The wire types and routes of the ApexSSL JSON API.
//!
//! Each type derives `Serialize` or `Deserialize`, `TS` and `JsonSchema`, and reaches the
//! generated files through a route in [`routes`]. Run
//! `cargo run -p apexssl-protocol --bin export-types` after changing either, and `-- --check`
//! to verify that the committed output has not drifted.

mod domains;
pub mod export;
mod health;
mod page;
pub mod routes;
mod rules;
mod settings;

pub use domains::*;
pub use health::{Health, HealthStatus};
pub use page::Page;
pub use rules::*;
pub use settings::{Settings, SettingsUpdate};
