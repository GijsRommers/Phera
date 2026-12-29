//! One Hyper pool per worker, shared even by clients made after a snapshot.
//! Only origin and TLS state live here. Credentials belong to each request.
use std::{
    future::Future,
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use bytes::Bytes;
use http::Uri;
use http_body_util::combinators::UnsyncBoxBody;
use hyper_util::{
    client::legacy::{
        Client,
        connect::{Connected, Connection},
    },
    rt::{TokioExecutor, TokioIo, TokioTimer},
};
use rustls::pki_types::ServerName;
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    sync::OnceCell,
};
use tokio_rustls::TlsConnector;
use tower_service::Service;

pub type Body = UnsyncBoxBody<Bytes, io::Error>;
type Pool = Client<Connector, Body>;

thread_local! {
    static POOL: Pool = pool(Connector::default());
}

fn pool(connector: Connector) -> Pool {
    Client::builder(TokioExecutor::new())
        .pool_timer(TokioTimer::new())
        .pool_idle_timeout(Duration::from_secs(60))
        .pool_max_idle_per_host(8)
        .build(connector)
}

pub async fn send(
    request: http::Request<Body>,
) -> Result<http::Response<hyper::body::Incoming>, hyper_util::client::legacy::Error> {
    POOL.with(|pool| pool.request(request)).await
}

trait Socket: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Socket for T {}
struct Stream {
    socket: Box<dyn Socket>,
    h2: bool,
}
impl Connection for Stream {
    fn connected(&self) -> Connected {
        if self.h2 {
            Connected::new().negotiated_h2()
        } else {
            Connected::new()
        }
    }
}
impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut *self.socket).poll_read(cx, buf)
    }
}
impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut *self.socket).poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut *self.socket).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut *self.socket).poll_shutdown(cx)
    }
}

fn tls_connector(roots: rustls::RootCertStore) -> io::Result<TlsConnector> {
    let mut config = phera_io_pool::tls::client_builder()
        .map_err(io::Error::other)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(TlsConnector::from(Arc::new(config)))
}

#[derive(Clone, Default)]
struct Connector(Arc<OnceCell<TlsConnector>>);

impl Service<Uri> for Connector {
    type Response = TokioIo<Stream>;
    type Error = io::Error;
    type Future = Pin<Box<dyn Future<Output = io::Result<Self::Response>> + Send>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn call(&mut self, uri: Uri) -> Self::Future {
        let config = self.0.clone();
        Box::pin(async move {
            let tls = uri.scheme_str() == Some("https");
            let host = uri.host().unwrap_or_default().trim_matches(['[', ']']);
            let port = uri.port_u16().unwrap_or(if tls { 443 } else { 80 });
            let socket = TcpStream::connect((host, port)).await?;
            socket.set_nodelay(true)?;
            if !tls {
                return Ok(TokioIo::new(Stream {
                    socket: Box::new(socket),
                    h2: false,
                }));
            }
            let connector = config
                .get_or_try_init(|| async {
                    tls_connector(phera_io_pool::tls::system_store().await)
                })
                .await?;
            let name = ServerName::try_from(host.to_owned()).map_err(io::Error::other)?;
            let socket = connector.connect(name, socket).await?;
            let h2 = socket.get_ref().1.alpn_protocol() == Some(b"h2");
            Ok(TokioIo::new(Stream {
                socket: Box::new(socket),
                h2,
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::{Request, Response, Version};
    use http_body_util::{BodyExt, Full};
    use hyper::{server::conn::http2, service::service_fn};
    use rustls::{RootCertStore, ServerConfig, pki_types::PrivatePkcs8KeyDer};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;

    #[tokio::test]
    async fn tls_negotiates_and_reuses_one_http2_connection() {
        let cert = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(cert.cert.der().clone()).unwrap();
        let key = PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());
        let mut server =
            ServerConfig::builder_with_provider(phera_io_pool::tls::provider().clone())
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![cert.cert.der().clone()], key.into())
                .unwrap();
        server.alpn_protocols = vec![b"h2".to_vec()];
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("https://{}/bucket/key", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            drop(listener);
            let tls = TlsAcceptor::from(Arc::new(server))
                .accept(socket)
                .await
                .unwrap();
            let service = service_fn(|_| async {
                Ok::<_, io::Error>(Response::new(Full::<Bytes>::from("ok")))
            });
            http2::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(tls), service)
                .await
                .unwrap();
        });
        let connector = Connector::default();
        assert!(connector.0.set(tls_connector(roots).unwrap()).is_ok());
        let client = pool(connector);
        for _ in 0..2 {
            let body = Full::new(Bytes::new())
                .map_err(|never| match never {})
                .boxed_unsync();
            let reply = client
                .request(Request::get(&url).body(body).unwrap())
                .await
                .unwrap();
            assert_eq!(reply.version(), Version::HTTP_2);
            assert_eq!(reply.into_body().collect().await.unwrap().to_bytes(), "ok");
        }
    }
}
