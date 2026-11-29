use std::net::SocketAddr;

pub mod tiny_http_dh;

/// A request header represented without a dependency on a concrete HTTP crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

/// An application-owned HTTP response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<HttpHeader>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push(HttpHeader {
            name: name.into(),
            value: value.into(),
        });
        self
    }
}

/// Errors at the transport boundary. No tiny_http_dh types escape the adapter.
#[derive(Debug)]
pub enum TransportError {
    Bind(String),
    Receive(String),
    ReadBody(String),
    Respond(String),
    InvalidStatus(u16),
    InvalidHeader(String),
    RequestAlreadyConsumed,
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bind(message) => write!(formatter, "could not bind HTTP listener: {message}"),
            Self::Receive(message) => {
                write!(formatter, "could not receive HTTP request: {message}")
            }
            Self::ReadBody(message) => {
                write!(formatter, "could not read HTTP request body: {message}")
            }
            Self::Respond(message) => write!(formatter, "could not send HTTP response: {message}"),
            Self::InvalidStatus(status) => write!(formatter, "invalid HTTP status code: {status}"),
            Self::InvalidHeader(name) => write!(formatter, "invalid HTTP response header: {name}"),
            Self::RequestAlreadyConsumed => {
                formatter.write_str("HTTP request has already been consumed")
            }
        }
    }
}

impl std::error::Error for TransportError {}

/// Application-facing request interface. It deliberately contains no
/// tiny_http_dh types so the adapter can be replaced independently.
pub trait IncomingRequest {
    fn method(&self) -> &str;
    fn target(&self) -> &str;
    fn headers(&self) -> &[HttpHeader];
    fn body_length(&self) -> Option<usize>;
    fn read_body(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError>;
    fn respond(self: Box<Self>, response: HttpResponse) -> Result<(), TransportError>;
}

/// Application-facing transport interface.
pub trait HttpTransport {
    fn local_addr(&self) -> SocketAddr;
    fn receive(&self) -> Result<Box<dyn IncomingRequest>, TransportError>;
}

/// Construct the only permitted bind address for this service.
pub(crate) fn loopback_addr(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

#[cfg(test)]
mod tests {
    use super::{HttpResponse, loopback_addr};

    #[test]
    fn listener_address_is_always_ipv4_loopback() {
        let address = loopback_addr(8080);
        assert!(address.ip().is_loopback());
        assert_eq!(address.port(), 8080);
        assert_eq!(address.to_string(), "127.0.0.1:8080");
    }

    #[test]
    fn response_builder_preserves_status_headers_and_binary_body() {
        let response = HttpResponse::new(200, vec![0, 1, 255])
            .with_header("Content-Type", "application/octet-stream");
        assert_eq!(response.status, 200);
        assert_eq!(response.headers.len(), 1);
        assert_eq!(response.headers[0].name, "Content-Type");
        assert_eq!(response.body, vec![0, 1, 255]);
    }
}
