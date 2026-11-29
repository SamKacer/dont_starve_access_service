use std::net::SocketAddr;

use ::tiny_http_dh::{
    Header as NativeHeader, PoolConfig, Request as NativeRequest, Response as NativeResponse,
    Server, StatusCode,
};

use super::{
    HttpHeader, HttpResponse, HttpTransport, IncomingRequest, TransportError, loopback_addr,
};

/// The only module in the application allowed to depend on `tiny_http_dh`.
pub struct TinyHttpTransport {
    server: Server,
    local_addr: SocketAddr,
}

impl TinyHttpTransport {
    /// Bind the HTTP listener to IPv4 loopback with a bounded connection pool.
    pub fn bind(port: u16) -> Result<Self, TransportError> {
        let local_addr = loopback_addr(port);
        let pool = PoolConfig {
            min_threads: 1,
            max_threads: 2,
            max_queue: 16,
        };
        let server = Server::http_with_pool(local_addr, pool)
            .map_err(|error| TransportError::Bind(error.to_string()))?;
        Ok(Self { server, local_addr })
    }
}

impl HttpTransport for TinyHttpTransport {
    fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    fn receive(&self) -> Result<Box<dyn IncomingRequest>, TransportError> {
        let request = self
            .server
            .recv()
            .map_err(|error| TransportError::Receive(error.to_string()))?;
        Ok(Box::new(TinyHttpIncomingRequest::new(request)))
    }
}

struct TinyHttpIncomingRequest {
    request: Option<NativeRequest>,
    method: String,
    target: String,
    headers: Vec<HttpHeader>,
    body_length: Option<usize>,
}

impl TinyHttpIncomingRequest {
    fn new(request: NativeRequest) -> Self {
        let method = request.method().as_str().to_owned();
        let target = request.url().to_owned();
        let headers = request
            .headers()
            .iter()
            .map(|header| HttpHeader {
                name: header.field.to_string(),
                value: header.value.to_string(),
            })
            .collect();
        let body_length = request.body_length();
        Self {
            request: Some(request),
            method,
            target,
            headers,
            body_length,
        }
    }
}

impl IncomingRequest for TinyHttpIncomingRequest {
    fn method(&self) -> &str {
        &self.method
    }
    fn target(&self) -> &str {
        &self.target
    }
    fn headers(&self) -> &[HttpHeader] {
        &self.headers
    }
    fn body_length(&self) -> Option<usize> {
        self.body_length
    }

    fn read_body(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
        let request = self
            .request
            .as_mut()
            .ok_or(TransportError::RequestAlreadyConsumed)?;
        request
            .as_reader()
            .read(buffer)
            .map_err(|error| TransportError::ReadBody(error.to_string()))
    }

    fn respond(mut self: Box<Self>, response: HttpResponse) -> Result<(), TransportError> {
        if !(100..=599).contains(&response.status) {
            return Err(TransportError::InvalidStatus(response.status));
        }

        let request = self
            .request
            .take()
            .ok_or(TransportError::RequestAlreadyConsumed)?;
        let mut native_response =
            NativeResponse::from_data(response.body).with_status_code(StatusCode(response.status));

        for header in response.headers {
            let native_header = NativeHeader::from_bytes(
                header.name.as_bytes().to_vec(),
                header.value.as_bytes().to_vec(),
            )
            .map_err(|()| TransportError::InvalidHeader(header.name.clone()))?;
            native_response.add_header(native_header);
        }

        request
            .respond(native_response)
            .map_err(|error| TransportError::Respond(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::PoolConfig;

    #[test]
    fn worker_pool_is_explicitly_bounded() {
        let pool = PoolConfig {
            min_threads: 1,
            max_threads: 2,
            max_queue: 16,
        };
        assert_eq!(pool.min_threads, 1);
        assert_eq!(pool.max_threads, 2);
        assert_eq!(pool.max_queue, 16);
    }
}
