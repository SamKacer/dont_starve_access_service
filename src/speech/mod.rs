use std::fmt;

/// Application-owned speech interface. Implementations are deliberately
/// mutable so a future Prism adapter can retain and replace its backend
/// without introducing shared ownership or cross-thread access.
pub trait SpeechService {
    fn speak(&mut self, text: &str, interrupt: bool) -> Result<(), SpeechError>;

    fn refresh(&mut self) -> Result<String, SpeechError>;

    fn selected_backend(&self) -> Option<&str>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechError {
    BackendUnavailable,
    OperationFailed(String),
    RefreshFailed(String),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackendUnavailable => formatter.write_str("no speech backend is available"),
            Self::OperationFailed(message) => {
                write!(formatter, "speech operation failed: {message}")
            }
            Self::RefreshFailed(message) => write!(formatter, "backend refresh failed: {message}"),
        }
    }
}

impl std::error::Error for SpeechError {}

/// A deterministic test double. It is compiled only into unit-test builds.
#[cfg(test)]
pub(crate) mod fake {
    use super::{SpeechError, SpeechService};

    #[derive(Debug, Default)]
    pub(crate) struct FakeSpeechService {
        pub backend: Option<String>,
        pub last_speech: Option<(String, bool)>,
        pub fail_speech: bool,
        pub fail_refresh: bool,
        pub next_backend: Option<String>,
    }

    impl SpeechService for FakeSpeechService {
        fn speak(&mut self, text: &str, interrupt: bool) -> Result<(), SpeechError> {
            if self.backend.is_none() {
                return Err(SpeechError::BackendUnavailable);
            }
            if self.fail_speech {
                return Err(SpeechError::OperationFailed(
                    "configured test failure".to_owned(),
                ));
            }
            self.last_speech = Some((text.to_owned(), interrupt));
            Ok(())
        }

        fn refresh(&mut self) -> Result<String, SpeechError> {
            if self.fail_refresh {
                return Err(SpeechError::RefreshFailed(
                    "configured test failure".to_owned(),
                ));
            }
            self.backend = self.next_backend.clone();
            self.backend.clone().ok_or(SpeechError::BackendUnavailable)
        }

        fn selected_backend(&self) -> Option<&str> {
            self.backend.as_deref()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::FakeSpeechService;
        use crate::speech::{SpeechError, SpeechService};

        #[test]
        fn fake_forwards_text_and_interrupt() {
            let mut service = FakeSpeechService {
                backend: Some("fake".to_owned()),
                ..FakeSpeechService::default()
            };

            assert_eq!(service.speak("hello", true), Ok(()));
            assert_eq!(service.last_speech, Some(("hello".to_owned(), true)));
        }

        #[test]
        fn fake_reports_unavailable_backend() {
            let mut service = FakeSpeechService::default();
            assert_eq!(
                service.speak("hello", false),
                Err(SpeechError::BackendUnavailable)
            );
        }

        #[test]
        fn fake_refresh_changes_backend_name() {
            let mut service = FakeSpeechService {
                backend: Some("old".to_owned()),
                next_backend: Some("new".to_owned()),
                ..FakeSpeechService::default()
            };

            assert_eq!(service.refresh(), Ok("new".to_owned()));
            assert_eq!(service.selected_backend(), Some("new"));
        }
    }
}
