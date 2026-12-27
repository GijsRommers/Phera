//! `Pdo\Mysql::ATTR_SSL_CA` selects trusted roots for a MySQL TLS connection.

use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConfig, RootCertStore};

use crate::connect_options::MysqlTls;
use crate::drivers::tls::{certificates, verify::VerifyChain};
use crate::errors::DbError;

pub(super) async fn config(settings: &MysqlTls) -> Result<Arc<ClientConfig>, DbError> {
    let builder = phera_io_pool::tls::client_builder().map_err(|_| failure())?;
    let roots = roots(settings).await?;
    let builder = if settings.verify {
        builder.with_root_certificates(roots)
    } else {
        let algorithms = phera_io_pool::tls::provider().signature_verification_algorithms;
        builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(VerifyChain {
                roots: None,
                algorithms,
            }))
    };
    let config = match (&settings.cert, &settings.key) {
        (Some(cert), Some(key)) => {
            let chain = read(Path::new(cert)).await?;
            let key = tokio::fs::read(key).await.map_err(|_| failure())?;
            let key = PrivateKeyDer::from_pem_slice(&key)
                .or_else(|_| PrivateKeyDer::try_from(key))
                .map_err(|_| failure())?;
            builder
                .with_client_auth_cert(chain, key)
                .map_err(|_| failure())?
        }
        (None, None) => builder.with_no_client_auth(),
        _ => return Err(failure()),
    };
    Ok(Arc::new(config))
}

async fn roots(settings: &MysqlTls) -> Result<RootCertStore, DbError> {
    if settings.ca.is_none() && settings.capath.is_none() {
        return Ok(phera_io_pool::tls::system_store().await);
    }
    let mut roots = RootCertStore::empty();
    if let Some(file) = &settings.ca {
        add(&mut roots, Path::new(file)).await?;
    }
    if let Some(path) = &settings.capath {
        let mut entries = tokio::fs::read_dir(path).await.map_err(|_| failure())?;
        while let Some(entry) = entries.next_entry().await.map_err(|_| failure())? {
            let path = entry.path();
            let extension = path.extension().and_then(|suffix| suffix.to_str());
            if extension.is_some_and(|suffix| {
                matches!(suffix, "pem" | "crt" | "cer" | "der")
                    || suffix.bytes().all(|byte| byte.is_ascii_digit())
            }) && tokio::fs::metadata(&path)
                .await
                .is_ok_and(|metadata| metadata.is_file())
            {
                add(&mut roots, &path).await?;
            }
        }
    }
    if roots.is_empty() {
        return Err(failure());
    }
    Ok(roots)
}

async fn add(roots: &mut RootCertStore, file: &Path) -> Result<(), DbError> {
    for certificate in read(file).await? {
        roots.add(certificate).map_err(|_| failure())?;
    }
    Ok(())
}

/// The certificates of a file, which holds text or one in binary.
async fn read(file: &Path) -> Result<Vec<CertificateDer<'static>>, DbError> {
    let bytes = tokio::fs::read(file).await.map_err(|_| failure())?;
    let found = certificates(&bytes).map_err(|_| failure())?;
    if found.is_empty() {
        return Ok(vec![CertificateDer::from(bytes)]);
    }
    Ok(found)
}

pub(super) fn failure() -> DbError {
    DbError {
        state: "HY000".into(),
        code: Some(2002),
        detail: "Cannot connect to MySQL using SSL".into(),
    }
}
