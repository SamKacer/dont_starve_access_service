#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::as_conversions)]

use std::error::Error;
use std::io;

use prismer::Prism;

fn main() -> Result<(), Box<dyn Error>> {
    println!("SpeechService Prism proof of concept");
    println!("Prism version: {}", prismer::version_string());

    let prism = Prism::new()?;
    println!("Registered backends: {}", prism.backend_count());

    let backend = prism.create_best()?;
    let backend_name = backend.name();

    println!("Selected backend: {backend_name}");
    println!("Requesting speech output...");

    backend.speak("SpeechService Prism proof of concept.", false)?;

    println!("Speech request completed.");
    println!("Press Enter to exit and release the Prism backend.");

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(())
}
