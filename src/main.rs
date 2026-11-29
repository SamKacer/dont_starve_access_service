#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::as_conversions)]

use std::error::Error;
use std::io;

use prismer::Prism;
use speechservice::config::Config;
use speechservice::speech::SpeechService;
use speechservice::speech::prism::PrismSpeechService;

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_args(std::env::args().skip(1))?;

    println!("SpeechService Phase 3");
    println!("Configured HTTP port: {}", config.port);
    println!("Prism version: {}", prismer::version_string());

    // Keep the Prism context in this outer scope. The adapter and its selected
    // Backend borrow it and are dropped before `prism`.
    let prism = Prism::new()?;
    println!("Registered backends: {}", prism.backend_count());

    let mut speech = PrismSpeechService::new(&prism);

    if let Some(backend_name) = speech.selected_backend() {
        println!("Selected backend: {backend_name}");
        println!("Requesting speech output...");
        speech.speak("SpeechService Prism adapter proof of concept.", false)?;
        println!("Speech request completed.");
    } else {
        println!(
            "No speech backend is currently available; the service can retry selection later."
        );
        if let Some(error) = speech.selection_error() {
            eprintln!("Backend selection detail: {error}");
        }
    }

    println!("Press Enter to exit and release the Prism backend.");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(())
}
