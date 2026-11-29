//! The wire types and routes of the ApexSSL JSON API.
//!
//! Each type derives `Serialize` or `Deserialize`, `TS` and `JsonSchema`, and reaches the
//! generated files through a route in [`routes`]. Run
//! `cargo run -p apexssl-protocol --bin export-types` after changing either, and `-- --check`
//! to verify that the committed output has not drifted.

pub mod export;
mod health;
pub mod routes;

pub use health::{Health, HealthStatus};
