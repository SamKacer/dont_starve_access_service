use std::fmt;

pub mod prism;

/// Application-owned speech interface. Implementations are deliberately
/// mutable so backend operations and replacement are serialized on the
/// application thread.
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
            Self::RefreshFailed(message) => {
                write!(formatter, "backend refresh failed: {message}")
            }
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
            // Mirror the selected drop-then-recreate policy: the old backend
            // is discarded before a new selection is attempted.
            self.backend = None;

            if self.fail_refresh {
                return Err(SpeechError::RefreshFailed(
                    "configured test failure".to_owned(),
                ));
            }

            let Some(backend) = self.next_backend.clone() else {
                return Err(SpeechError::BackendUnavailable);
            };

            self.backend = Some(backend.clone());
            Ok(backend)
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

        #[test]
        fn failed_refresh_leaves_no_selected_backend() {
            let mut service = FakeSpeechService {
                backend: Some("old".to_owned()),
                fail_refresh: true,
                ..FakeSpeechService::default()
            };

            assert_eq!(
                service.refresh(),
                Err(SpeechError::RefreshFailed(
                    "configured test failure".to_owned()
                ))
            );
            assert_eq!(service.selected_backend(), None);
            assert_eq!(
                service.speak("hello", false),
                Err(SpeechError::BackendUnavailable)
            );
        }

        #[test]
        fn refresh_without_replacement_reports_unavailable() {
            let mut service = FakeSpeechService {
                backend: Some("old".to_owned()),
                next_backend: None,
                ..FakeSpeechService::default()
            };

            assert_eq!(service.refresh(), Err(SpeechError::BackendUnavailable));
            assert_eq!(service.selected_backend(), None);
        }

        #[test]
        fn successful_refresh_restores_speech_after_a_failed_refresh() {
            let mut service = FakeSpeechService {
                backend: Some("old".to_owned()),
                fail_refresh: true,
                ..FakeSpeechService::default()
            };

            assert!(service.refresh().is_err());
            assert_eq!(service.selected_backend(), None);

            service.fail_refresh = false;
            service.next_backend = Some("new".to_owned());
            assert_eq!(service.refresh(), Ok("new".to_owned()));
            assert_eq!(service.speak("available again", false), Ok(()));
            assert_eq!(
                service.last_speech,
                Some(("available again".to_owned(), false))
            );
        }
    }
}
