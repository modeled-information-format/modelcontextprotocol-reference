//! Requests to other systems, over HTTPS.

use std::time::Duration;

use axum::http::Uri;
use serde::de::DeserializeOwned;
use ureq::Agent;
use ureq::tls::{Certificate, PemItem, RootCerts, TlsConfig, parse_pem};
use webpki_root_certs::TLS_SERVER_ROOT_CERTS;

/// How long one answer may take, from the first look at the address to the last byte.
const LONGEST_ANSWER: Duration = Duration::from_secs(10);

/// The longest answer, in bytes.
const MOST_BYTES: u64 = 1024 * 1024;

/// Why a file adds no certificates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CertificateError {
    /// Something in it is not PEM.
    #[error("it is not a valid PEM file")]
    Invalid,
    /// It has no certificate.
    #[error("it holds no certificate")]
    Missing,
}

/// A client that trusts the certificate authorities that Mozilla trusts, and those that the operator adds.
/// It follows no redirect.
#[derive(Debug, Clone)]
pub struct Https(Agent);

impl Https {
    /// A client that also trusts the certificates in `more`, which are in PEM form.
    pub fn new(more: Option<&[u8]>) -> Result<Self, CertificateError> {
        let mut roots = TLS_SERVER_ROOT_CERTS
            .iter()
            .map(|one| Certificate::from_der(one))
            .collect::<Vec<_>>();
        if let Some(pem) = more {
            let own = read(pem)?;
            roots.extend(own);
        }
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::new_with_certs(&roots))
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .max_redirects(0)
            .timeout_global(Some(LONGEST_ANSWER))
            .build();
        Ok(Self(config.into()))
    }

    /// Reads a JSON document, or gives `None` if there is none to be had. It blocks.
    pub(crate) fn json<T: DeserializeOwned>(&self, url: &str) -> Option<T> {
        if !is_safe(url) {
            return None;
        }
        let mut answer = self.0.get(url).call().ok()?;
        if answer.status() != 200 {
            return None;
        }
        let body = answer.body_mut().with_config().limit(MOST_BYTES);
        serde_json::from_slice(&body.read_to_vec().ok()?).ok()
    }
}

fn read(pem: &[u8]) -> Result<Vec<Certificate<'static>>, CertificateError> {
    let mut found = Vec::new();
    for item in parse_pem(pem) {
        match item.map_err(|_| CertificateError::Invalid)? {
            PemItem::Certificate(one) => found.push(one),
            _ => return Err(CertificateError::Invalid),
        }
    }
    if found.is_empty() {
        return Err(CertificateError::Missing);
    }
    Ok(found)
}

/// Whether nobody on the way can read or change the answer: it is encrypted, or stays on this computer.
pub fn is_safe(url: &str) -> bool {
    let Ok(uri) = url.parse::<Uri>() else {
        return false;
    };
    let is_local = matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
    match uri.scheme_str() {
        Some("https") => uri.host().is_some_and(|host| !host.is_empty()),
        Some("http") => is_local,
        _ => false,
    }
}
