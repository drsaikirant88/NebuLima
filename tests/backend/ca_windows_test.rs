//! Unit tests for Windows CA certificate helpers (LF normalisation and DER->PEM).
use nebulima_lib::colima::ca_cert::{der_certs_to_pem, normalize_pem_lf};

#[test]
fn normalizes_crlf_to_lf_before_piping_to_vm() {
    let crlf = b"-----BEGIN CERTIFICATE-----\r\nQUJD\r\n-----END CERTIFICATE-----\r\n";
    let normalized = normalize_pem_lf(crlf);
    assert_eq!(
        normalized,
        b"-----BEGIN CERTIFICATE-----\nQUJD\n-----END CERTIFICATE-----\n"
    );
}

#[test]
fn der_certs_to_pem_wraps_at_64_columns_and_rejects_empty() {
    assert!(der_certs_to_pem(&[]).is_err());

    let der = vec![0x30u8; 60]; // 60 bytes -> 80 base64 chars -> 2 lines (64 + 16)
    let pem = String::from_utf8(der_certs_to_pem(&[der]).unwrap()).unwrap();
    assert!(pem.starts_with("-----BEGIN CERTIFICATE-----\n"));
    assert!(pem.ends_with("-----END CERTIFICATE-----\n"));
    for line in pem.lines() {
        if !line.starts_with("-----") {
            assert!(line.len() <= 64, "base64 line exceeded 64 chars: {}", line.len());
        }
    }
}
