//! TLS settings of the live event stream: `rust_socketio` only accepts a `native-tls` connector,
//! whichever backend HTTP requests use.

use native_tls::{Certificate, Identity, TlsConnector};

use super::tls::{ClientIdentity, RootCertInput, split_pem_bundle_for_pkcs8};

/// Builds the connector matching the client's TLS settings, or `None` when it has none.
pub(super) fn build_connector(
    identity: Option<&ClientIdentity>,
    root_certificates: &[RootCertInput],
    accept_invalid_certs: bool,
) -> Result<Option<TlsConnector>, String> {
    if identity.is_none() && root_certificates.is_empty() && !accept_invalid_certs {
        return Ok(None);
    }
    // native-tls panics on PEM input there, and `build()` must not.
    if cfg!(all(target_vendor = "apple", not(target_os = "macos"))) {
        return Err("live events do not support custom TLS settings on this platform".into());
    }

    let mut builder = TlsConnector::builder();
    builder.danger_accept_invalid_certs(accept_invalid_certs);

    for root in root_certificates {
        let certificates = match root {
            RootCertInput::Pem(pem) => Certificate::stack_from_pem(pem),
            RootCertInput::Der(der) => Certificate::from_der(der).map(|certificate| vec![certificate]),
            RootCertInput::Raw(_) => {
                return Err(
                    "live events cannot use a certificate given to `add_root_certificate`; pass it as PEM to `add_root_certificate_pem`"
                        .into(),
                );
            }
        }
        .map_err(|e| format!("live events cannot use the CA certificate: {e}"))?;
        for certificate in certificates {
            builder.add_root_certificate(certificate);
        }
    }

    if let Some(identity) = identity {
        let bundle = match identity {
            ClientIdentity::Pem { cert_pem, key_pem } => &[cert_pem.as_slice(), key_pem].join(&b'\n'),
            ClientIdentity::CombinedPem(bundle) => bundle,
            ClientIdentity::Raw(_) => {
                return Err(
                    "live events cannot use an identity given to `client_identity`; pass the certificate and an unencrypted PKCS#8 key as PEM to `client_identity_pem`"
                        .into(),
                );
            }
        };
        // The HTTP client accepted or will refuse the rest of the bundle: only the key format is specific to events.
        let parts = split_pem_bundle_for_pkcs8(bundle).map_err(|_| {
            "live events need the client private key in unencrypted PKCS#8 PEM (-----BEGIN PRIVATE KEY-----); convert the key given to `client_identity_pem`, `client_identity_pem_bundle` or `client_identity_from_files`"
        })?;
        let identity = Identity::from_pkcs8(&parts.cert_chain_pem, &parts.private_key_pem)
            .map_err(|e| format!("live events cannot use the client identity: {e}"))?;
        builder.identity(identity);
    }

    builder
        .build()
        .map(Some)
        .map_err(|e| format!("live events cannot use the client's TLS settings: {e}"))
}
