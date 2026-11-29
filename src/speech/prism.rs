use std::fmt;

use prismer::{Backend, Prism};

use super::{SpeechError, SpeechService};

/// Speech adapter backed by the pinned `prismer` API.
///
/// The Prism context is owned by the caller and must outlive this adapter.
/// The selected backend borrows from that context. Keeping both in this
/// arrangement avoids a self-referential owner and keeps Prism access on the
/// thread that constructs and uses this value.
pub struct PrismSpeechService<'prism> {
    prism: &'prism Prism,
    backend: Option<Backend<'prism>>,
    backend_name: Option<String>,
    selection_error: Option<String>,
}

impl<'prism> PrismSpeechService<'prism> {
    /// Create the adapter and attempt automatic backend selection.
    ///
    /// Failure to select a backend is recoverable: the adapter is returned
    /// without an active backend so a later `refresh` can retry. Failure to
    /// initialize the Prism context itself remains the caller's responsibility
    /// and is fatal before this constructor is reached.
    pub fn new(prism: &'prism Prism) -> Self {
        match prism.create_best() {
            Ok(backend) => {
                let backend_name = backend.name().to_string();
                Self {
                    prism,
                    backend: Some(backend),
                    backend_name: Some(backend_name),
                    selection_error: None,
                }
            }
            Err(error) => {
                let message = error.to_string();
                Self {
                    prism,
                    backend: None,
                    backend_name: None,
                    selection_error: Some(message),
                }
            }
        }
    }

    /// Return the last automatic-selection error, if no backend is selected.
    pub fn selection_error(&self) -> Option<&str> {
        self.selection_error.as_deref()
    }
}

impl SpeechService for PrismSpeechService<'_> {
    fn speak(&mut self, text: &str, interrupt: bool) -> Result<(), SpeechError> {
        let backend = self
            .backend
            .as_ref()
            .ok_or(SpeechError::BackendUnavailable)?;

        backend
            .speak(text, interrupt)
            .map_err(|error| SpeechError::OperationFailed(error.to_string()))
    }

    fn refresh(&mut self) -> Result<String, SpeechError> {
        // Explicit lifecycle policy: drop the current backend before trying
        // create_best(). If selection fails, the service remains without one.
        self.backend_name = None;
        self.selection_error = None;

        // Copy the context reference before mutably borrowing the backend slot.
        let prism = self.prism;
        match replace_drop_first(&mut self.backend, || prism.create_best()) {
            Ok(()) => {
                let Some(backend) = self.backend.as_ref() else {
                    return Err(SpeechError::RefreshFailed(
                        "backend replacement completed without a backend".to_owned(),
                    ));
                };
                let backend_name = backend.name().to_string();
                self.backend_name = Some(backend_name.clone());
                Ok(backend_name)
            }
            Err(error) => {
                let message = error.to_string();
                self.selection_error = Some(message.clone());
                Err(SpeechError::RefreshFailed(message))
            }
        }
    }

    fn selected_backend(&self) -> Option<&str> {
        self.backend_name.as_deref()
    }
}

/// Drop the current value before asking the provider for a replacement.
/// Kept generic so the lifecycle ordering can be tested without loading Prism.
fn replace_drop_first<T, E>(
    current: &mut Option<T>,
    create: impl FnOnce() -> Result<T, E>,
) -> Result<(), E> {
    *current = None;
    let replacement = create()?;
    *current = Some(replacement);
    Ok(())
}

impl fmt::Debug for PrismSpeechService<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PrismSpeechService")
            .field("backend_name", &self.backend_name)
            .field("selection_error", &self.selection_error)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::replace_drop_first;
    use std::cell::Cell;
    use std::rc::Rc;

    struct DropFlag(Rc<Cell<bool>>);

    impl Drop for DropFlag {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }

    #[test]
    fn replacement_provider_runs_after_old_backend_is_dropped() {
        let dropped = Rc::new(Cell::new(false));
        let mut current = Some(DropFlag(Rc::clone(&dropped)));

        let result = replace_drop_first(&mut current, || {
            assert!(dropped.get(), "old backend must be dropped before creation");
            Ok::<DropFlag, &'static str>(DropFlag(Rc::clone(&dropped)))
        });

        assert!(result.is_ok());
        assert!(current.is_some());
    }

    #[test]
    fn failed_replacement_leaves_slot_empty() {
        let dropped = Rc::new(Cell::new(false));
        let mut current = Some(DropFlag(Rc::clone(&dropped)));

        let result = replace_drop_first(&mut current, || {
            Err::<DropFlag, &'static str>("no backend available")
        });

        assert_eq!(result, Err("no backend available"));
        assert!(dropped.get());
        assert!(current.is_none());
    }
}
