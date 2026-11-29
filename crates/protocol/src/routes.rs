//! Every route of the API. The server mounts these paths, and the OpenAPI document and the
//! generated TypeScript types cover what [`ALL`] lists.

use schemars::{JsonSchema, Schema, SchemaGenerator};
use ts_rs::TS;

use crate::Health;

pub const HEALTH: Route = Route {
    method: Method::Get,
    path: "/health",
    operation_id: "health",
    summary: "Reports that the service is up, and its version.",
    request: None,
    response: TypeInfo::of::<Health>(),
};

pub const ALL: &[Route] = &[HEALTH];

pub struct Route {
    pub method: Method,
    /// In axum and OpenAPI syntax, with parameters as `{name}`.
    pub path: &'static str,
    pub operation_id: &'static str,
    pub summary: &'static str,
    /// Type of the JSON request body.
    pub request: Option<TypeInfo>,
    /// Type of the JSON body of a 200 answer.
    pub response: TypeInfo,
}

#[derive(Debug, Clone, Copy)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    /// The key of this method in an OpenAPI path item.
    pub(crate) fn openapi_key(self) -> &'static str {
        match self {
            Method::Get => "get",
            Method::Post => "post",
            Method::Put => "put",
            Method::Patch => "patch",
            Method::Delete => "delete",
        }
    }
}

/// How the exporter reaches one wire type.
#[derive(Clone, Copy)]
pub struct TypeInfo {
    pub(crate) export: fn(&ts_rs::Config) -> Result<(), ts_rs::ExportError>,
    pub(crate) schema: fn(&mut SchemaGenerator) -> Schema,
}

impl TypeInfo {
    pub const fn of<T: TS + JsonSchema + 'static>() -> Self {
        Self {
            export: T::export_all,
            schema: SchemaGenerator::subschema_for::<T>,
        }
    }
}
