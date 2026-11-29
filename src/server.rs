use std::time::Instant;

use crate::errors::AppError;
use crate::http_transport::{HttpTransport, IncomingRequest, TransportError};
use crate::logging::Logger;

/// Run the single application-level receive/dispatch loop.
///
/// Requests are received and dispatched synchronously on the calling thread.
/// The HTTP crate's bounded pool handles accepted connections; Prism is never
/// passed to those workers. Each request is logged after dispatch. Response
/// write errors are logged and the loop continues. A listener receive error is
/// returned instead of panicking.
pub fn run<T, F>(transport: &T, logger: &mut Logger, mut dispatch: F) -> Result<(), AppError>
where
    T: HttpTransport,
    F: FnMut(Box<dyn IncomingRequest>) -> Result<u16, TransportError>,
{
    loop {
        let request = match transport.receive() {
            Ok(request) => request,
            Err(error) => {
                logger
                    .error(&format!("HTTP listener failed: {error}"))
                    .map_err(AppError::Logging)?;
                return Err(AppError::Transport(error.to_string()));
            }
        };

        let method = request.method().to_owned();
        let target = request.target().to_owned();
        let started = Instant::now();

        match dispatch(request) {
            Ok(status) => logger
                .request(&method, &target, status, started.elapsed().as_millis())
                .map_err(AppError::Logging)?,
            Err(error) => {
                logger
                    .request(&method, &target, 0, started.elapsed().as_millis())
                    .map_err(AppError::Logging)?;
                logger
                    .error(&format!("request transport operation failed: {error}"))
                    .map_err(AppError::Logging)?;
            }
        }
    }
}
