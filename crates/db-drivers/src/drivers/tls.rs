//! The certificates that a connection string names, such as `sslrootcert=ca.pem`.

use rustls::pki_types::{CertificateDer, pem::PemObject};

#[cfg(test)]
pub mod certificates;
pub(super) mod verify;

pub fn certificates(
    bytes: &[u8],
) -> Result<Vec<CertificateDer<'static>>, rustls::pki_types::pem::Error> {
    CertificateDer::pem_slice_iter(bytes).collect()
}
