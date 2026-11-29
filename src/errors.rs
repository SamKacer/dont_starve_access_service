use std::io;

/// Errors produced by the application. HTTP status conversion is kept here
/// so the protocol layer has one authoritative mapping.
#[derive(Debug)]
pub enum AppError {
    Configuration(crate::config::ConfigError),
    Listener(io::Error),
    Transport(String),
    InvalidRequest(String),
    PayloadTooLarge,
    BackendUnavailable,
    Speech(String),
    Refresh(String),
    Logging(std::io::Error),
}

impl AppError {
    /// Return the numeric HTTP status code without depending on an HTTP crate.
    pub const fn http_status(&self) -> u16 {
        match self {
            Self::InvalidRequest(_) => 400,
            Self::PayloadTooLarge => 413,
            Self::Refresh(_) | Self::BackendUnavailable => 503,
            Self::Configuration(_)
            | Self::Listener(_)
            | Self::Transport(_)
            | Self::Speech(_)
            | Self::Logging(_) => 500,
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Configuration(error) => write!(formatter, "configuration error: {error}"),
            Self::Listener(error) => write!(formatter, "listener error: {error}"),
            Self::Transport(message) => write!(formatter, "HTTP transport error: {message}"),
            Self::InvalidRequest(message) => write!(formatter, "invalid request: {message}"),
            Self::PayloadTooLarge => formatter.write_str("request body exceeds the size limit"),
            Self::BackendUnavailable => formatter.write_str("no speech backend is available"),
            Self::Speech(message) => write!(formatter, "speech operation failed: {message}"),
            Self::Refresh(message) => write!(formatter, "backend refresh failed: {message}"),
            Self::Logging(error) => write!(formatter, "logging failed: {error}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Configuration(error) => Some(error),
            Self::Listener(error) => Some(error),
            Self::Logging(error) => Some(error),
            _ => None,
        }
    }
}

impl From<crate::config::ConfigError> for AppError {
    fn from(error: crate::config::ConfigError) -> Self {
        Self::Configuration(error)
    }
}

impl From<crate::speech::SpeechError> for AppError {
    fn from(error: crate::speech::SpeechError) -> Self {
        match error {
            crate::speech::SpeechError::BackendUnavailable => Self::BackendUnavailable,
            crate::speech::SpeechError::OperationFailed(message) => Self::Speech(message),
            crate::speech::SpeechError::RefreshFailed(message) => Self::Refresh(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;

    #[test]
    fn errors_map_to_the_documented_status_codes() {
        let cases = [
            (AppError::InvalidRequest("bad input".to_owned()), 400),
            (AppError::PayloadTooLarge, 413),
            (AppError::BackendUnavailable, 503),
            (AppError::Refresh("no backend".to_owned()), 503),
            (AppError::Speech("failure".to_owned()), 500),
            (AppError::Transport("failure".to_owned()), 500),
        ];

        for (error, expected_status) in cases {
            assert_eq!(error.http_status(), expected_status);
        }
    }

    #[test]
    fn every_application_error_variant_has_an_explicit_status_mapping() {
        use crate::config::ConfigError;
        use std::io;

        let cases = [
            (AppError::Configuration(ConfigError::PortZero), 500),
            (AppError::Listener(io::Error::other("bind failure")), 500),
            (AppError::Transport("receive failure".to_owned()), 500),
            (AppError::InvalidRequest("bad request".to_owned()), 400),
            (AppError::PayloadTooLarge, 413),
            (AppError::BackendUnavailable, 503),
            (AppError::Speech("speech failure".to_owned()), 500),
            (AppError::Logging(io::Error::other("log failure")), 500),
            (AppError::Refresh("refresh failure".to_owned()), 503),
        ];

        for (error, expected_status) in cases {
            assert_eq!(error.http_status(), expected_status);
        }
    }
}
