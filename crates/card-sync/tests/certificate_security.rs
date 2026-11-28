use rustls::{
    RootCertStore,
    client::{WebPkiServerVerifier, danger::ServerCertVerifier},
    pki_types::{CertificateDer, ServerName, UnixTime, pem::PemObject},
};
use std::{sync::Arc, time::Duration};

#[test]
fn distrusted_keys_are_rejected_even_under_an_explicit_test_root() {
    let mut roots = RootCertStore::empty();
    roots
        .add(
            CertificateDer::from_pem_slice(include_bytes!("fixtures/transport_tls_cert.pem"))
                .unwrap(),
        )
        .unwrap();
    let verifier = WebPkiServerVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::ring::default_provider()),
    )
    .build()
    .unwrap();
    let leaves: Vec<_> =
        CertificateDer::pem_slice_iter(include_bytes!("fixtures/certificate_distrust/leaves.pem"))
            .collect::<Result<_, _>>()
            .unwrap();
    assert_eq!(leaves.len(), 9);
    let name = ServerName::try_from("localhost").unwrap();
    // A fixed date separates key distrust from expiry and the host clock.
    let time = UnixTime::since_unix_epoch(Duration::from_secs(1_893_456_000));
    verifier
        .verify_server_cert(&leaves[0], &[], &name, &[], time)
        .unwrap();
    for (index, leaf) in leaves[1..].iter().enumerate() {
        let error = verifier
            .verify_server_cert(leaf, &[], &name, &[], time)
            .expect_err("a distrusted key must invalidate an otherwise valid certificate");
        assert!(
            format!("{error:?}").contains("CertDistrusted"),
            "key {index} was rejected for a different reason: {error:?}"
        );
    }
}

#[test]
fn mozilla_roots_exclude_the_distrusted_emsign_key() {
    let distrusted = include_bytes!("fixtures/certificate_distrust/emsign-ecc-root-g3.spki.der");
    assert!(!webpki_roots::TLS_SERVER_ROOTS.is_empty());
    assert!(
        webpki_roots::TLS_SERVER_ROOTS
            .iter()
            .all(|root| root.subject_public_key_info.as_ref() != distrusted)
    );
}
