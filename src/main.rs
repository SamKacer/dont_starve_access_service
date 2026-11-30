#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::as_conversions)]

use std::error::Error;

use dont_starve_access_service::config::Config;
use dont_starve_access_service::errors::AppError;
use dont_starve_access_service::http_transport::HttpTransport;
use dont_starve_access_service::http_transport::tiny_http_dh::TinyHttpTransport;
use dont_starve_access_service::logging::Logger;
use dont_starve_access_service::server;
use dont_starve_access_service::speech::SpeechService;
use dont_starve_access_service::speech::prism::PrismSpeechService;
use prismer::Prism;

fn main() -> Result<(), Box<dyn Error>> {
    let mut logger = Logger::start()?;
    logger.info("Dont Starve Access Service starting")?;

    let config = match Config::from_args(std::env::args().skip(1)) {
        Ok(config) => config,
        Err(error) => {
            logger.error(&format!("configuration failed: {error}"))?;
            return Err(Box::new(error));
        }
    };
    logger.info(&format!("configured_port={}", config.port))?;
    logger.info(&format!("prism_version={}", prismer::version_string()))?;

    // Keep Prism and its adapter on this main thread for the full server life.
    let prism = match Prism::new() {
        Ok(prism) => prism,
        Err(error) => {
            logger.error(&format!("Prism initialisation failed: {error}"))?;
            return Err(Box::new(error));
        }
    };
    logger.info(&format!("registered_backends={}", prism.backend_count()))?;

    let mut speech_service = PrismSpeechService::new(&prism);
    if let Some(backend_name) = speech_service.selected_backend() {
        logger.info(&format!("selected_backend={backend_name}"))?;
    } else {
        logger.warn("no speech backend selected; service will start without one")?;
        if let Some(error) = speech_service.selection_error() {
            logger.warn(&format!("backend_selection_detail={error}"))?;
        }
    }

    let transport = match TinyHttpTransport::bind(config.port) {
        Ok(transport) => transport,
        Err(error) => {
            logger.error(&format!("HTTP listener startup failed: {error}"))?;
            return Err(Box::new(AppError::Transport(error.to_string())));
        }
    };

    logger.info(&format!("listening_address={}", transport.local_addr()))?;
    logger.info("endpoints=POST /speak, POST /refresh")?;
    logger.info(&format!("log_file={}", logger.path().display()))?;

    server::run(&transport, &mut logger, |request| {
        dont_starve_access_service::protocol::dispatch(request, &mut speech_service)
    })?;

    Ok(())
}
