#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::as_conversions)]

pub mod config;
pub mod errors;
pub mod http_transport;
pub mod logging;
pub mod protocol;
pub mod server;
pub mod speech;
