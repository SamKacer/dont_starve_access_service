#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::as_conversions)]

use std::error::Error;

use prismer::Prism;
use speechservice::config::Config;
use speechservice::errors::AppError;
use speechservice::http_transport::HttpTransport;
use speechservice::http_transport::tiny_http_dh::TinyHttpTransport;
use speechservice::server;
use speechservice::speech::SpeechService;
use speechservice::speech::prism::PrismSpeechService;

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_args(std::env::args().skip(1))?;

    println!("SpeechService Phase 5");
    println!("Configured HTTP port: {}", config.port);
    println!("Prism version: {}", prismer::version_string());

    // Keep Prism and its adapter on this main thread for the full server life.
    let prism = Prism::new()?;
    println!("Registered backends: {}", prism.backend_count());

    let speech = PrismSpeechService::new(&prism);
    if let Some(backend_name) = speech.selected_backend() {
        println!("Selected backend: {backend_name}");
    } else {
        println!("No speech backend selected; the service will still start.");
        if let Some(error) = speech.selection_error() {
            eprintln!("Backend selection detail: {error}");
        }
    }
    let mut speech_service = speech;

    let transport = TinyHttpTransport::bind(config.port)
        .map_err(|error| AppError::Transport(error.to_string()))?;

    println!("Listening on http://{}/", transport.local_addr());
    println!("Available endpoints: POST /speak and POST /refresh");

    server::run(&transport, |request| {
        speechservice::protocol::dispatch(request, &mut speech_service)
    })?;

    Ok(())
}
