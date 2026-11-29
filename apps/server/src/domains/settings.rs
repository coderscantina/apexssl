//! Instance settings: the public addresses DNS checks expect, confirmed by an admin.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};

use apexssl_protocol::{Settings, SettingsUpdate};
use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use sqlx::SqlitePool;

use crate::redirects::authz::{self, Audit};
use crate::redirects::{ApiError, RequestBody, store};
use crate::state::AppState;

/// The confirmed public addresses, from `instance_settings`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Addresses {
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
}

pub async fn addresses(db: &SqlitePool) -> sqlx::Result<Addresses> {
    let (ipv4, ipv6) =
        sqlx::query_as("SELECT public_ipv4, public_ipv6 FROM instance_settings WHERE id = 1")
            .fetch_one(db)
            .await?;
    Ok(Addresses { ipv4, ipv6 })
}

/// The addresses of the interfaces that route to the internet, when they are public. Sends no
/// packet: connecting a UDP socket only picks the route.
pub fn detect() -> Addresses {
    let local = |target: IpAddr, bind: IpAddr| {
        let socket = UdpSocket::bind((bind, 0)).ok()?;
        socket.connect((target, 53)).ok()?;
        Some(socket.local_addr().ok()?.ip())
    };
    let ipv4 = local(
        Ipv4Addr::new(1, 1, 1, 1).into(),
        Ipv4Addr::UNSPECIFIED.into(),
    )
    .filter(|ip| matches!(ip, IpAddr::V4(v4) if !v4.is_private() && !v4.is_loopback() && !v4.is_link_local()));
    let ipv6 = local(
        "2606:4700:4700::1111".parse::<Ipv6Addr>().expect("literal").into(),
        Ipv6Addr::UNSPECIFIED.into(),
    )
    .filter(|ip| matches!(ip, IpAddr::V6(v6) if !v6.is_loopback() && !v6.is_unique_local() && !v6.is_unicast_link_local()));
    Addresses {
        ipv4: ipv4.map(|ip| ip.to_string()),
        ipv6: ipv6.map(|ip| ip.to_string()),
    }
}

pub async fn get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Settings>, ApiError> {
    authz::require_admin(&state, &headers).await?;
    Ok(Json(settings(&state).await?))
}

pub async fn update(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: RequestBody,
) -> Result<Json<Settings>, ApiError> {
    let caller = authz::require_admin(&state, &headers).await?;
    let update: SettingsUpdate = body.json()?;
    let before = addresses(&state.db).await?;
    let mut after = before.clone();
    if let Some(ipv4) = update.public_ipv4 {
        after.ipv4 = ipv4
            .map(|ip| parse_ip(&ip, IpAddr::is_ipv4, "public_ipv4"))
            .transpose()?;
    }
    if let Some(ipv6) = update.public_ipv6 {
        after.ipv6 = ipv6
            .map(|ip| parse_ip(&ip, IpAddr::is_ipv6, "public_ipv6"))
            .transpose()?;
    }

    if after != before {
        let now = state.now();
        let mut tx = store::begin_write(&state.db).await?;
        sqlx::query(
            "UPDATE instance_settings SET public_ipv4 = ?, public_ipv6 = ?, updated_at = ? WHERE id = 1",
        )
        .bind(&after.ipv4)
        .bind(&after.ipv6)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        // The expected records changed, so every domain is checked again with a fresh backoff.
        sqlx::query("UPDATE domain_checks SET dns_next_check_at = ?, dns_backoff_from = ?")
            .bind(now)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        let audit = Audit {
            project_id: None,
            action: "settings.update",
            target_kind: "settings",
            target_id: None,
            target_label: "instance settings",
            domain_id: None,
            before: Some(
                serde_json::json!({ "public_ipv4": before.ipv4, "public_ipv6": before.ipv6 }),
            ),
            after: Some(
                serde_json::json!({ "public_ipv4": after.ipv4, "public_ipv6": after.ipv6 }),
            ),
        };
        authz::audit(&mut tx, Some(&caller), audit).await?;
        tx.commit().await?;
        state.lifecycle.wake();
    }
    Ok(Json(settings(&state).await?))
}

fn parse_ip(value: &str, family: fn(&IpAddr) -> bool, field: &str) -> Result<String, ApiError> {
    match value.trim().parse::<IpAddr>() {
        Ok(ip) if family(&ip) => Ok(ip.to_string()),
        _ => Err(ApiError::validation(field, "not an address of this family")),
    }
}

async fn settings(state: &AppState) -> Result<Settings, ApiError> {
    let addresses = addresses(&state.db).await?;
    let config = &state.config;
    Ok(Settings {
        public_url: config.public_url.clone().unwrap_or_default(),
        public_ipv4: addresses.ipv4,
        public_ipv6: addresses.ipv6,
        detected_ipv4: state.detected.ipv4.clone(),
        detected_ipv6: state.detected.ipv6.clone(),
        dns_resolvers: config.dns_resolvers.iter().map(IpAddr::to_string).collect(),
        invite_ttl_days: config.invite_ttl_days,
        recovery_ttl_hours: config.recovery_ttl_hours,
        version: env!("APEXSSL_VERSION").to_owned(),
    })
}
