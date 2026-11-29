use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

/// The instance settings an admin sees.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Settings {
    pub public_url: String,
    /// The addresses DNS checks expect. null until an admin sets them.
    pub public_ipv4: Option<String>,
    pub public_ipv6: Option<String>,
    /// What the instance detected at start, to offer for confirmation.
    pub detected_ipv4: Option<String>,
    pub detected_ipv6: Option<String>,
    pub dns_resolvers: Vec<String>,
    pub invite_ttl_days: u32,
    pub recovery_ttl_hours: u32,
    pub version: String,
}

/// Changes only the fields it names. null clears an address.
#[derive(Debug, Clone, Default, Serialize, TS, JsonSchema)]
pub struct SettingsUpdate {
    #[ts(optional)]
    pub public_ipv4: Option<Option<String>>,
    #[ts(optional)]
    pub public_ipv6: Option<Option<String>>,
}

impl<'de> Deserialize<'de> for SettingsUpdate {
    /// Tells a field sent as null (`Some(None)`) from one left out (`None`).
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn present<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<String>>, D::Error> {
            Option::deserialize(d).map(Some)
        }

        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            #[serde(default, deserialize_with = "present")]
            public_ipv4: Option<Option<String>>,
            #[serde(default, deserialize_with = "present")]
            public_ipv6: Option<Option<String>>,
        }

        let wire = Wire::deserialize(deserializer)?;
        Ok(Self {
            public_ipv4: wire.public_ipv4,
            public_ipv6: wire.public_ipv6,
        })
    }
}
