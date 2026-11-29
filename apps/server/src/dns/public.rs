//! [`Dns`] through public resolvers, each asked directly and without a cache.

use std::net::IpAddr;
use std::time::Duration;

use apexssl_protocol::DnsRecordType;
use hickory_resolver::TokioResolver;
use hickory_resolver::config::{NameServerConfig, ResolveHosts, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::proto::rr::{RData, RecordType};

use super::{Answers, BoxFuture, Dns};

const TIMEOUT: Duration = Duration::from_secs(3);

pub struct PublicDns {
    resolvers: Vec<TokioResolver>,
}

impl PublicDns {
    pub fn new(servers: &[IpAddr]) -> anyhow::Result<Self> {
        let resolvers = servers
            .iter()
            .map(|&ip| {
                let config =
                    ResolverConfig::from_name_servers(vec![NameServerConfig::udp_and_tcp(ip)]);
                let mut builder =
                    TokioResolver::builder_with_config(config, TokioRuntimeProvider::default());
                let options = builder.options_mut();
                // Every check sees what the resolver sees now, never an earlier answer.
                options.cache_size = 0;
                options.use_hosts_file = ResolveHosts::Never;
                options.timeout = TIMEOUT;
                options.attempts = 2;
                Ok(builder.build()?)
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Self { resolvers })
    }
}

impl Dns for PublicDns {
    fn lookup<'a>(&'a self, name: &'a str, kind: DnsRecordType) -> BoxFuture<'a, Answers> {
        Box::pin(async move {
            let record_type = match kind {
                DnsRecordType::A => RecordType::A,
                DnsRecordType::Aaaa => RecordType::AAAA,
                DnsRecordType::Cname => RecordType::CNAME,
                DnsRecordType::Txt => RecordType::TXT,
            };
            // The trailing dot skips search domains.
            let fqdn = format!("{name}.");
            let lookups = self.resolvers.iter().map(|resolver| async {
                match resolver.lookup(fqdn.as_str(), record_type).await {
                    Ok(lookup) => Some(
                        lookup
                            .answers()
                            .iter()
                            .filter(|record| record.record_type() == record_type)
                            .map(|record| value(&record.data))
                            .collect(),
                    ),
                    Err(error) if error.is_no_records_found() => Some(Vec::new()),
                    Err(error) => {
                        tracing::debug!(%error, name, ?kind, "DNS lookup failed");
                        None
                    }
                }
            });
            futures_util::future::join_all(lookups).await
        })
    }
}

fn value(data: &RData) -> String {
    match data {
        RData::TXT(txt) => txt
            .txt_data
            .iter()
            .map(|part| String::from_utf8_lossy(part))
            .collect(),
        other => other.to_string().trim_end_matches('.').to_ascii_lowercase(),
    }
}
