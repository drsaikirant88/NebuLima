//! Windows system CA certificate store reader (FR-035).
use crate::colima::ca_cert::der_certs_to_pem;
use crate::IpcError;

pub fn gather_windows_ca_bundle() -> Result<Vec<u8>, IpcError> {
    let result = rustls_native_certs::load_native_certs();
    let ders: Vec<Vec<u8>> = result.certs.into_iter().map(|c| c.as_ref().to_vec()).collect();
    if ders.is_empty() {
        let detail = result
            .errors
            .first()
            .map(|e| e.to_string())
            .unwrap_or_default();
        return Err(IpcError::with_detail(
            "CA_BUNDLE_EMPTY",
            "Could not gather any system CA certificates from Windows store",
            detail,
        ));
    }
    der_certs_to_pem(&ders)
}
