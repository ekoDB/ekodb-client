//! TLS configuration shared by SDK-owned HTTP and WebSocket connections.
//!
//! The default `rustls` build uses the AWS-LC provider and offers the hybrid
//! `X25519MLKEM768` key exchange first, keeping classical groups for peers that
//! lack it. The provider is selected for each connection; the process-wide
//! rustls provider is never installed or replaced.
//!
//! A build that enables `native-tls` as well leaves connections to the platform
//! TLS library, unless it also enables the `pqc` alias.

use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite};

pub(crate) fn http_client_builder() -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder();
    #[cfg(all(feature = "rustls", any(feature = "pqc", not(feature = "native-tls"))))]
    {
        let mut config = client_config();
        // The SDK's reqwest feature set uses HTTP/1.1. A preconfigured TLS
        // backend must not advertise a protocol the HTTP client cannot speak.
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        builder.tls_backend_preconfigured(config)
    }
    #[cfg(not(all(feature = "rustls", any(feature = "pqc", not(feature = "native-tls")))))]
    builder
}

pub(crate) async fn connect_websocket(
    request: tungstenite::http::Request<()>,
) -> std::result::Result<
    (
        WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
        tungstenite::handshake::client::Response,
    ),
    tungstenite::Error,
> {
    #[cfg(all(feature = "rustls", any(feature = "pqc", not(feature = "native-tls"))))]
    {
        tokio_tungstenite::connect_async_tls_with_config(
            request,
            None,
            false,
            Some(tokio_tungstenite::Connector::Rustls(std::sync::Arc::new(
                client_config(),
            ))),
        )
        .await
    }
    #[cfg(not(all(feature = "rustls", any(feature = "pqc", not(feature = "native-tls")))))]
    tokio_tungstenite::connect_async(request).await
}

#[cfg(all(feature = "rustls", any(feature = "pqc", not(feature = "native-tls"))))]
fn client_config() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // Unit-test builds trust a generated loopback certificate. This code is
    // absent from normal libraries and Python wheels; verification stays active.
    #[cfg(test)]
    let roots = {
        let mut roots = roots;
        roots
            .add(test_certificate().cert.clone())
            .expect("generated test certificate is a valid trust anchor");
        roots
    };
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(provider))
        .with_safe_default_protocol_versions()
        .expect("AWS-LC supports the default TLS protocol versions")
        .with_root_certificates(roots)
        .with_no_client_auth()
}

#[cfg(all(
    test,
    feature = "rustls",
    any(feature = "pqc", not(feature = "native-tls"))
))]
struct TestCertificate {
    cert: rustls::pki_types::CertificateDer<'static>,
    key: Vec<u8>,
}

#[cfg(all(
    test,
    feature = "rustls",
    any(feature = "pqc", not(feature = "native-tls"))
))]
fn test_certificate() -> &'static TestCertificate {
    static CERTIFICATE: std::sync::OnceLock<TestCertificate> = std::sync::OnceLock::new();
    CERTIFICATE.get_or_init(|| {
        let generated = rcgen::generate_simple_self_signed(vec!["localhost".into()])
            .expect("generate loopback test certificate");
        TestCertificate {
            cert: generated.cert.der().clone(),
            key: generated.signing_key.serialize_der(),
        }
    })
}

#[cfg(all(
    test,
    feature = "rustls",
    any(feature = "pqc", not(feature = "native-tls"))
))]
mod tests {
    use super::*;
    use crate::{Client, Record};
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;

    fn acceptor(hybrid: bool, trusted: bool) -> TlsAcceptor {
        let certificate = test_certificate();
        let (cert, key) = if trusted {
            (certificate.cert.clone(), certificate.key.clone())
        } else {
            let generated = rcgen::generate_simple_self_signed(vec!["localhost".into()])
                .expect("generate untrusted test certificate");
            (
                generated.cert.der().clone(),
                generated.signing_key.serialize_der(),
            )
        };
        let mut provider = rustls::crypto::aws_lc_rs::default_provider();
        provider.kx_groups = if hybrid {
            vec![
                rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768,
                rustls::crypto::aws_lc_rs::kx_group::X25519,
            ]
        } else {
            vec![rustls::crypto::aws_lc_rs::kx_group::X25519]
        };
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![cert],
                rustls::pki_types::PrivatePkcs8KeyDer::from(key).into(),
            )
            .unwrap();
        TlsAcceptor::from(Arc::new(config))
    }

    #[test]
    fn the_client_offers_hybrid_first_and_keeps_classical_groups() {
        let offered: Vec<_> = client_config()
            .crypto_provider()
            .kx_groups
            .iter()
            .map(|group| group.name())
            .collect();
        assert_eq!(offered[0], rustls::NamedGroup::X25519MLKEM768);
        for classical in [rustls::NamedGroup::X25519, rustls::NamedGroup::secp256r1] {
            assert!(offered.contains(&classical), "{classical:?} is not offered");
        }
    }

    #[tokio::test]
    async fn http_data_sse_and_admin_prefer_hybrid_and_fall_back_to_classical() {
        for hybrid in [true, false] {
            for operation in ["data", "sse", "admin"] {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = listener.local_addr().unwrap().port();
                let acceptor = acceptor(hybrid, true);
                let server = tokio::spawn(async move {
                    let mut groups = Vec::new();
                    // Each public path has separate token and operation clients.
                    for _ in 0..2 {
                        let (tcp, _) = listener.accept().await.unwrap();
                        let mut tls = acceptor.accept(tcp).await.unwrap();
                        groups.push(
                            tls.get_ref()
                                .1
                                .negotiated_key_exchange_group()
                                .unwrap()
                                .name(),
                        );
                        let mut request = Vec::new();
                        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                            let mut byte = [0_u8; 1];
                            tls.read_exact(&mut byte).await.unwrap();
                            request.push(byte[0]);
                            assert!(request.len() < 16384);
                        }
                        let headers = String::from_utf8(request).unwrap();
                        let is_auth = headers.starts_with("POST /api/auth/token ");
                        assert_eq!(is_auth, groups.len() == 1);
                        let content_length = headers
                            .lines()
                            .find_map(|line| {
                                let (key, value) = line.split_once(':')?;
                                key.eq_ignore_ascii_case("content-length")
                                    .then(|| value.trim().parse::<usize>().unwrap())
                            })
                            .unwrap_or(0);
                        assert!(content_length < 16384);
                        let mut body = vec![0; content_length];
                        tls.read_exact(&mut body).await.unwrap();
                        let (content_type, body) = if is_auth {
                            ("application/json", r#"{"token":"synthetic-token"}"#)
                        } else {
                            match operation {
                                "data" => {
                                    assert!(headers.starts_with("GET /api/find/fixture/record "));
                                    ("application/json", r#"{"id":"record"}"#)
                                }
                                "sse" => {
                                    let target = headers
                                        .lines()
                                        .next()
                                        .unwrap()
                                        .split_whitespace()
                                        .nth(1)
                                        .unwrap();
                                    assert_eq!(
                                        target.split('?').next(),
                                        Some("/api/subscribe/fixture")
                                    );
                                    ("text/event-stream", "event: subscribed\ndata: {}\n\n")
                                }
                                "admin" => {
                                    assert!(headers.starts_with("GET /api/auth/keys "));
                                    ("application/json", "[]")
                                }
                                _ => unreachable!(),
                            }
                        };
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        );
                        tls.write_all(response.as_bytes()).await.unwrap();
                        tls.shutdown().await.unwrap();
                    }
                    groups
                });
                let client = Client::builder()
                    .base_url(format!("https://localhost:{port}"))
                    .api_key("synthetic-api-key")
                    .serialization_format(crate::SerializationFormat::Json)
                    .should_retry(false)
                    .timeout(Duration::from_secs(5))
                    .build()
                    .unwrap();
                tokio::time::timeout(Duration::from_secs(5), async {
                    match operation {
                        "data" => {
                            let _: Record =
                                client.find_by_id("fixture", "record", None).await.unwrap();
                        }
                        "sse" => {
                            drop(client.subscribe_sse("fixture", None, None).await.unwrap());
                        }
                        "admin" => {
                            let admin = crate::admin::AdminClient::with_timeout(
                                &format!("https://localhost:{port}"),
                                "synthetic-api-key",
                                Duration::from_secs(5),
                            )
                            .unwrap();
                            assert!(admin.list_api_keys().await.unwrap().is_empty());
                        }
                        _ => unreachable!(),
                    }
                })
                .await
                .unwrap();
                let groups = tokio::time::timeout(Duration::from_secs(5), server)
                    .await
                    .unwrap()
                    .unwrap();
                let expected = if hybrid {
                    rustls::NamedGroup::X25519MLKEM768
                } else {
                    rustls::NamedGroup::X25519
                };
                assert_eq!(groups, vec![expected, expected]);
            }
        }
    }

    #[tokio::test]
    async fn websocket_prefers_hybrid_and_falls_back_to_classical() {
        use futures_util::{SinkExt, StreamExt};
        for hybrid in [true, false] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let acceptor = acceptor(hybrid, true);
            let server = tokio::spawn(async move {
                let (tcp, _) = listener.accept().await.unwrap();
                let tls = acceptor.accept(tcp).await.unwrap();
                let group = tls
                    .get_ref()
                    .1
                    .negotiated_key_exchange_group()
                    .unwrap()
                    .name();
                let mut ws = tokio_tungstenite::accept_async(tls).await.unwrap();
                assert!(ws.next().await.unwrap().unwrap().is_text());
                ws.send(tungstenite::Message::Text(
                    r#"{"type":"Welcome","format":"json"}"#.into(),
                ))
                .await
                .unwrap();
                let request = ws.next().await.unwrap().unwrap().into_text().unwrap();
                let request: serde_json::Value = serde_json::from_str(&request).unwrap();
                assert_eq!(request["type"], "FindById");
                ws.send(tungstenite::Message::Text(
                    serde_json::json!({
                        "type": "Success", "messageId": request["messageId"],
                        "payload": { "data": { "id": "record" } }
                    })
                    .to_string()
                    .into(),
                ))
                .await
                .unwrap();
                let _ = ws.next().await;
                group
            });
            let ws = crate::websocket::WebSocketClient::new(
                format!("wss://localhost:{port}"),
                "synthetic-token",
            )
            .unwrap();
            let record =
                tokio::time::timeout(Duration::from_secs(5), ws.find_by_id("fixture", "record"))
                    .await
                    .unwrap()
                    .unwrap();
            assert_eq!(record["id"], "record");
            ws.close().await.unwrap();
            let group = tokio::time::timeout(Duration::from_secs(5), server)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(
                group,
                if hybrid {
                    rustls::NamedGroup::X25519MLKEM768
                } else {
                    rustls::NamedGroup::X25519
                }
            );
        }
    }

    #[tokio::test]
    async fn certificate_and_hostname_errors_still_fail() {
        for (trusted, hostname) in [(false, "localhost"), (true, "127.0.0.1")] {
            for websocket in [false, true] {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = listener.local_addr().unwrap().port();
                let acceptor = acceptor(true, trusted);
                let server = tokio::spawn(async move {
                    let (tcp, _) = listener.accept().await.unwrap();
                    assert!(acceptor.accept(tcp).await.is_err());
                });
                if websocket {
                    let client = crate::websocket::WebSocketClient::new(
                        format!("wss://{hostname}:{port}/"),
                        "synthetic-token",
                    )
                    .unwrap();
                    assert!(
                        tokio::time::timeout(
                            Duration::from_secs(5),
                            client.find_by_id("fixture", "record"),
                        )
                        .await
                        .unwrap()
                        .is_err()
                    );
                } else {
                    let client = Client::builder()
                        .base_url(format!("https://{hostname}:{port}/"))
                        .api_key("synthetic-api-key")
                        .should_retry(false)
                        .timeout(Duration::from_secs(5))
                        .build()
                        .unwrap();
                    assert!(
                        tokio::time::timeout(
                            Duration::from_secs(5),
                            client.find_by_id("fixture", "record", None),
                        )
                        .await
                        .unwrap()
                        .is_err()
                    );
                }
                tokio::time::timeout(Duration::from_secs(5), server)
                    .await
                    .unwrap()
                    .unwrap();
            }
        }
    }
}
