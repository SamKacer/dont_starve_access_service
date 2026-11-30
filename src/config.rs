use std::num::ParseIntError;

/// Runtime configuration for Dont Starve Access Service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self { port: 8080 }
    }
}

impl Config {
    /// Parse the supported command-line form: `dont_starve_access_service [--port PORT]`.
    pub fn from_args<I, S>(args: I) -> Result<Self, ConfigError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut config = Self::default();
        let mut args = args.into_iter().map(Into::into);

        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--port" => {
                    let value = args.next().ok_or(ConfigError::MissingPortValue)?;
                    config.port = parse_port(&value)?;
                }
                _ => return Err(ConfigError::UnknownArgument(argument)),
            }
        }

        Ok(config)
    }
}

fn parse_port(value: &str) -> Result<u16, ConfigError> {
    let parsed = value
        .parse::<u16>()
        .map_err(|error: ParseIntError| match error.kind() {
            std::num::IntErrorKind::PosOverflow => ConfigError::PortOutOfRange,
            std::num::IntErrorKind::NegOverflow => ConfigError::PortOutOfRange,
            _ => ConfigError::InvalidPort,
        })?;

    if parsed == 0 {
        return Err(ConfigError::PortZero);
    }

    Ok(parsed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    MissingPortValue,
    InvalidPort,
    PortZero,
    PortOutOfRange,
    UnknownArgument(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingPortValue => formatter.write_str("missing value after --port"),
            Self::InvalidPort => formatter.write_str("port must be a decimal integer"),
            Self::PortZero => formatter.write_str("port 0 is not permitted"),
            Self::PortOutOfRange => formatter.write_str("port must be between 1 and 65535"),
            Self::UnknownArgument(argument) => write!(formatter, "unknown argument: {argument}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::{Config, ConfigError};

    #[test]
    fn default_port_is_8080() {
        assert_eq!(Config::default().port, 8080);
        assert_eq!(
            Config::from_args(std::iter::empty::<String>()),
            Ok(Config::default())
        );
    }

    #[test]
    fn accepts_port_boundaries() {
        assert_eq!(Config::from_args(["--port", "1"]), Ok(Config { port: 1 }));
        assert_eq!(
            Config::from_args(["--port", "65535"]),
            Ok(Config { port: 65535 })
        );
    }

    #[test]
    fn rejects_zero() {
        assert_eq!(
            Config::from_args(["--port", "0"]),
            Err(ConfigError::PortZero)
        );
    }

    #[test]
    fn rejects_out_of_range_port() {
        assert_eq!(
            Config::from_args(["--port", "65536"]),
            Err(ConfigError::PortOutOfRange)
        );
    }

    #[test]
    fn rejects_non_numeric_port() {
        assert_eq!(
            Config::from_args(["--port", "eighty"]),
            Err(ConfigError::InvalidPort)
        );
    }

    #[test]
    fn rejects_missing_value_and_unknown_arguments() {
        assert_eq!(
            Config::from_args(["--port"]),
            Err(ConfigError::MissingPortValue)
        );
        assert_eq!(
            Config::from_args(["--verbose"]),
            Err(ConfigError::UnknownArgument("--verbose".to_owned()))
        );
    }
}
