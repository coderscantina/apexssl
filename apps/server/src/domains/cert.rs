//! The certificate check: a TLS handshake against Caddy with the domain as SNI, reading the
//! leaf certificate without verifying its chain (`docs/contracts/domain-lifecycle.md`).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use apexssl_protocol::CertError;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::crypto::{CryptoProvider, ring};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use tokio_rustls::rustls::{self, ClientConfig, DigitallySignedStruct, SignatureScheme};
use x509_parser::extensions::GeneralName;

use crate::dns::BoxFuture;

/// Caddy holds the handshake while it obtains a certificate, for up to this long.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(180);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// What one handshake found for one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    /// The leaf covers the name and is valid now.
    Valid {
        not_after: i64,
        issuer: String,
    },
    Failed(CertError),
    /// Caddy is not running: the TCP connection was refused or timed out.
    Unreachable,
}

/// Checks the certificate Caddy presents for a name. Injectable for tests.
pub trait CertProbe: Send + Sync {
    /// `now` is Unix milliseconds, the time the validity period is checked against.
    fn probe<'a>(&'a self, name: &'a str, now: i64) -> BoxFuture<'a, Probe>;
}

pub struct TlsProbe {
    addr: SocketAddr,
    connector: TlsConnector,
    handshake_timeout: Duration,
}

impl TlsProbe {
    pub fn new(addr: SocketAddr) -> Self {
        Self::with_timeout(addr, HANDSHAKE_TIMEOUT)
    }

    pub fn with_timeout(addr: SocketAddr, handshake_timeout: Duration) -> Self {
        let provider = Arc::new(ring::default_provider());
        let config = ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("ring supports the default protocol versions")
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyChain(provider)))
            .with_no_client_auth();
        Self {
            addr,
            connector: TlsConnector::from(Arc::new(config)),
            handshake_timeout,
        }
    }

    async fn handshake(&self, name: &str, now: i64) -> Probe {
        let Ok(server_name) = ServerName::try_from(name.to_owned()) else {
            return Probe::Failed(CertError::NameMismatch);
        };
        let stream =
            match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(self.addr)).await {
                Ok(Ok(stream)) => stream,
                Ok(Err(_)) | Err(_) => return Probe::Unreachable,
            };
        let tls = match tokio::time::timeout(
            self.handshake_timeout,
            self.connector.connect(server_name, stream),
        )
        .await
        {
            Ok(Ok(tls)) => tls,
            Ok(Err(_)) => return Probe::Failed(CertError::HandshakeFailed),
            Err(_) => return Probe::Failed(CertError::HandshakeTimeout),
        };
        match tls.get_ref().1.peer_certificates().and_then(|c| c.first()) {
            Some(leaf) => judge(leaf, name, now),
            None => Probe::Failed(CertError::HandshakeFailed),
        }
    }
}

impl CertProbe for TlsProbe {
    fn probe<'a>(&'a self, name: &'a str, now: i64) -> BoxFuture<'a, Probe> {
        Box::pin(self.handshake(name, now))
    }
}

/// Whether the leaf covers `name` and is valid at `now`.
fn judge(leaf: &CertificateDer<'_>, name: &str, now: i64) -> Probe {
    let Ok((_, cert)) = x509_parser::parse_x509_certificate(leaf) else {
        return Probe::Failed(CertError::HandshakeFailed);
    };
    let covers = cert
        .subject_alternative_name()
        .ok()
        .flatten()
        .is_some_and(|san| {
            san.value.general_names.iter().any(
                |general| matches!(general, GeneralName::DNSName(dns) if dns.eq_ignore_ascii_case(name)),
            )
        });
    if !covers {
        return Probe::Failed(CertError::NameMismatch);
    }
    let validity = cert.validity();
    let not_before = validity.not_before.timestamp() * 1000;
    let not_after = validity.not_after.timestamp() * 1000;
    if now < not_before || now > not_after {
        return Probe::Failed(CertError::Expired);
    }
    Probe::Valid {
        not_after,
        issuer: cert.issuer().to_string(),
    }
}

/// Accepts any chain, so the check works the same with Let's Encrypt and with Caddy's
/// internal CA. Signatures are still verified, so the server holds the leaf's key.
#[derive(Debug)]
struct AnyChain(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyChain {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;
    use tokio_rustls::rustls::ServerConfig;
    use tokio_rustls::rustls::pki_types::PrivatePkcs8KeyDer;

    use super::*;

    /// A TLS server presenting a self-signed certificate for `example.com`, for every SNI.
    async fn server() -> SocketAddr {
        let key = rcgen::generate_simple_self_signed(vec!["example.com".to_owned()]).unwrap();
        let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![key.cert.der().clone()],
                PrivatePkcs8KeyDer::from(key.signing_key.serialize_der()).into(),
            )
            .unwrap();
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                tokio::spawn(async move {
                    let _ = acceptor.accept(stream).await;
                });
            }
        });
        addr
    }

    #[tokio::test]
    async fn reads_the_leaf_and_judges_name_and_validity() {
        let probe = TlsProbe::new(server().await);
        let now = 1_795_910_400_000;
        let Probe::Valid { not_after, issuer } = probe.probe("example.com", now).await else {
            panic!("the leaf covers example.com");
        };
        assert!(not_after > now);
        assert!(issuer.contains("rcgen"), "{issuer}");
        assert_eq!(
            probe.probe("www.example.com", now).await,
            Probe::Failed(CertError::NameMismatch)
        );
        assert_eq!(
            probe.probe("example.com", not_after + 1).await,
            Probe::Failed(CertError::Expired)
        );
    }

    #[tokio::test]
    async fn tells_a_failed_handshake_from_a_stopped_caddy() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                drop(stream);
            }
        });
        let probe = TlsProbe::new(addr);
        assert_eq!(
            probe.probe("example.com", 0).await,
            Probe::Failed(CertError::HandshakeFailed)
        );

        let closed = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap();
        assert_eq!(
            TlsProbe::new(closed).probe("example.com", 0).await,
            Probe::Unreachable
        );

        let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let probe = TlsProbe::with_timeout(silent.local_addr().unwrap(), Duration::from_millis(50));
        assert_eq!(
            probe.probe("example.com", 0).await,
            Probe::Failed(CertError::HandshakeTimeout)
        );
    }
}
