//! Domains: their API routes, the ask endpoint and the lifecycle from `pending_dns` to
//! `active` (`docs/contracts/domain-lifecycle.md`).

pub(crate) mod api;
pub mod ask;
pub mod caddy_log;
pub mod cert;
pub mod lifecycle;
pub(crate) mod name;
pub mod settings;
mod view;

pub use api::routes;
pub use lifecycle::Lifecycle;
