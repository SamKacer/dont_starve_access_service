use crate::errors::AppError;
use crate::http_transport::{HttpTransport, IncomingRequest, TransportError};

/// Run the single application-level receive/dispatch loop.
///
/// Requests are received and dispatched synchronously on the calling thread.
/// The HTTP crate's bounded pool handles accepted connections; Prism is never
/// passed to those workers. Response-write errors are logged and the loop
/// continues. A listener receive error is returned instead of panicking.
pub fn run<T, F>(transport: &T, mut dispatch: F) -> Result<(), AppError>
where
    T: HttpTransport,
    F: FnMut(Box<dyn IncomingRequest>) -> Result<(), TransportError>,
{
    loop {
        let request = match transport.receive() {
            Ok(request) => request,
            Err(error) => {
                eprintln!("SpeechService: HTTP listener failed: {error}");
                return Err(AppError::Transport(error.to_string()));
            }
        };

        if let Err(error) = dispatch(request) {
            eprintln!("SpeechService: request transport operation failed: {error}");
        }
    }
}
