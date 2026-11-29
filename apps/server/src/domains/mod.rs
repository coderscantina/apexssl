//! Domains: their API routes, the ask endpoint and the lifecycle from `pending_dns` to
//! `active` (`docs/contracts/domain-lifecycle.md`).

mod api;
pub mod ask;
pub mod cert;
pub mod lifecycle;
mod name;
pub mod settings;
mod view;

pub use api::routes;
pub use lifecycle::Lifecycle;
