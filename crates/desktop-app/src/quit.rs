//! The rule of "Quit" while work runs (ADR 0124 items 16 to 20).
//!
//! This module has no Tauri code and no I/O. The app reads the work count,
//! gives the state and an event to [`step`], and does the action.

use studio_core::text::{self, Language, Value};

/// The work that runs: the writes and the uploads in parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorkCount {
    /// The requests that write to a file host.
    pub writes: usize,
    /// The uploads in parts.
    pub uploads: usize,
}

impl WorkCount {
    /// True when no work runs.
    #[must_use]
    pub fn is_idle(self) -> bool {
        self.writes == 0 && self.uploads == 0
    }
}

/// The state of the quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuitState {
    /// The app runs. No quit is in progress.
    #[default]
    Running,
    /// The dialog shows.
    Asking,
    /// The app waits until no work runs.
    Waiting,
}

/// An event of the quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitEvent {
    /// The user selects "Quit" in the tray.
    Quit,
    /// The user selects "Cancel" in the dialog, or closes it.
    Cancel,
    /// The user selects "Quit Now".
    QuitNow,
    /// The user selects "Quit After Write".
    QuitAfterWrite,
    /// The user selects "Open Studio" in the tray.
    OpenStudio,
    /// The wait finds that no work runs.
    NoWork,
}

/// What the app does after an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitAction {
    /// Send the shutdown signal and end with no wait.
    EndNow,
    /// Show the dialog of the system.
    ShowDialog,
    /// Hide the window, show the menu of the wait and watch the work.
    Wait,
    /// Do nothing more. The app continues.
    Continue,
    /// Send the shutdown signal, wait for the end of the API and end.
    StopApiAndEnd,
}

/// The next state and the action for `event` in `state` (ADR 0124 items
/// 16 to 20). A "Quit" while the dialog shows does nothing.
#[must_use]
pub fn step(work: WorkCount, state: QuitState, event: QuitEvent) -> (QuitState, QuitAction) {
    use QuitAction as A;
    use QuitEvent as E;
    use QuitState as S;
    match (state, event) {
        (S::Running, E::Quit) if work.is_idle() => (S::Running, A::EndNow),
        (S::Running, E::Quit) => (S::Asking, A::ShowDialog),
        (S::Asking, E::QuitAfterWrite) if work.is_idle() => (S::Waiting, A::StopApiAndEnd),
        (S::Asking, E::QuitAfterWrite) => (S::Waiting, A::Wait),
        (S::Asking, E::Cancel) | (S::Waiting, E::OpenStudio) => (S::Running, A::Continue),
        (_, E::QuitNow) => (state, A::EndNow),
        (S::Waiting, E::NoWork) => (S::Waiting, A::StopApiAndEnd),
        // The remaining pairs change nothing.
        (state, _) => (state, A::Continue),
    }
}

/// The title of the dialog. It counts the work (ADR 0124 item 18).
#[must_use]
pub fn dialog_title(work: WorkCount, language: Language) -> String {
    let writes = Value::count(work.writes);
    let uploads = Value::count(work.uploads);
    match (work.writes, work.uploads) {
        (0, 0) => text::text(language, "desktop-quit-title-working", &[]),
        (_, 0) => text::text(language, "desktop-quit-title-writes", &[("writes", writes)]),
        (0, _) => text::text(
            language,
            "desktop-quit-title-uploads",
            &[("uploads", uploads)],
        ),
        _ => text::text(
            language,
            "desktop-quit-title-both",
            &[("writes", writes), ("uploads", uploads)],
        ),
    }
}

/// The words of the dialog and of the tray menu during the wait. Some words
/// change when the quit opens a different collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuitWords {
    /// The message of the dialog (ADR 0124 item 18).
    pub message: String,
    /// The default button of the dialog.
    pub after_write: String,
    /// The destructive button of the dialog, and the item of the tray menu.
    pub now: String,
    /// The button that closes the dialog.
    pub cancel: String,
    /// The first item of the tray menu during the wait.
    pub waiting: String,
}

/// The words of the quit. `opening` is true while a different collection
/// waits to open (ADR 0149 item 14).
#[must_use]
pub fn words(opening: bool, language: Language) -> QuitWords {
    let cancel = text::text(language, "desktop-cancel", &[]);
    if opening {
        QuitWords {
            message: text::text(language, "desktop-open-message", &[]),
            after_write: text::text(language, "desktop-open-after-write", &[]),
            now: text::text(language, "desktop-open-now", &[]),
            cancel,
            waiting: text::text(language, "desktop-open-waiting", &[]),
        }
    } else {
        QuitWords {
            message: text::text(language, "desktop-quit-message", &[]),
            after_write: text::text(language, "desktop-quit-after-write", &[]),
            now: text::text(language, "desktop-quit-now", &[]),
            cancel,
            waiting: text::text(language, "desktop-quit-waiting", &[]),
        }
    }
}

/// The event for the label of the button that the user selected in the dialog
/// with `words`. A label that is not known, and a closed dialog, give
/// "Cancel".
#[must_use]
pub fn event_for_label(label: &str, words: &QuitWords) -> QuitEvent {
    if label == words.after_write {
        QuitEvent::QuitAfterWrite
    } else if label == words.now {
        QuitEvent::QuitNow
    } else {
        QuitEvent::Cancel
    }
}

/// The collection that waits to open after `event` gave `action`. A quit
/// that the user stops also stops the change of collection, so the open
/// collection stays selected (ADR 0149 item 14).
#[must_use]
pub fn pending_after(
    event: QuitEvent,
    action: QuitAction,
    pending: Option<String>,
) -> Option<String> {
    let stopped = action == QuitAction::Continue
        && matches!(event, QuitEvent::Cancel | QuitEvent::OpenStudio);
    if stopped { None } else { pending }
}

#[cfg(test)]
mod tests {
    use super::*;
    use QuitAction as A;
    use QuitEvent as E;
    use QuitState as S;

    const BUSY: WorkCount = WorkCount {
        writes: 1,
        uploads: 0,
    };
    const IDLE: WorkCount = WorkCount {
        writes: 0,
        uploads: 0,
    };

    #[test]
    fn quit_with_no_work_ends_now_and_with_work_asks() {
        assert_eq!(
            step(IDLE, S::Running, E::Quit),
            (S::Running, A::EndNow),
            "ADR 0124 item 16: Quit with no work must end the app with no dialog."
        );
        assert_eq!(
            step(BUSY, S::Running, E::Quit),
            (S::Asking, A::ShowDialog),
            "ADR 0124 item 18: Quit with work must show the dialog."
        );
        let uploads = WorkCount {
            writes: 0,
            uploads: 1,
        };
        assert_eq!(step(uploads, S::Running, E::Quit).1, A::ShowDialog);
    }

    #[test]
    fn each_event_in_the_state_running() {
        for work in [IDLE, BUSY] {
            assert_eq!(step(work, S::Running, E::Cancel), (S::Running, A::Continue));
            assert_eq!(step(work, S::Running, E::QuitNow), (S::Running, A::EndNow));
            assert_eq!(
                step(work, S::Running, E::QuitAfterWrite),
                (S::Running, A::Continue)
            );
            assert_eq!(
                step(work, S::Running, E::OpenStudio),
                (S::Running, A::Continue)
            );
            assert_eq!(step(work, S::Running, E::NoWork), (S::Running, A::Continue));
        }
    }

    #[test]
    fn each_event_in_the_state_asking() {
        for work in [IDLE, BUSY] {
            assert_eq!(
                step(work, S::Asking, E::Quit),
                (S::Asking, A::Continue),
                "ADR 0124 item 18: Quit while the dialog shows must do nothing."
            );
            assert_eq!(
                step(work, S::Asking, E::Cancel),
                (S::Running, A::Continue),
                "ADR 0124 item 19: Cancel must let the app continue."
            );
            assert_eq!(
                step(work, S::Asking, E::QuitNow),
                (S::Asking, A::EndNow),
                "ADR 0124 item 19: Quit Now must end the app."
            );
            assert_eq!(
                step(work, S::Asking, E::OpenStudio),
                (S::Asking, A::Continue)
            );
            assert_eq!(step(work, S::Asking, E::NoWork), (S::Asking, A::Continue));
        }
        assert_eq!(
            step(BUSY, S::Asking, E::QuitAfterWrite),
            (S::Waiting, A::Wait),
            "ADR 0124 item 20: Quit After Write must wait."
        );
        assert_eq!(
            step(IDLE, S::Asking, E::QuitAfterWrite),
            (S::Waiting, A::StopApiAndEnd),
            "ADR 0124 item 20: Quit After Write with no work left must end the app."
        );
    }

    #[test]
    fn each_event_in_the_state_waiting() {
        for work in [IDLE, BUSY] {
            assert_eq!(step(work, S::Waiting, E::Quit), (S::Waiting, A::Continue));
            assert_eq!(step(work, S::Waiting, E::Cancel), (S::Waiting, A::Continue));
            assert_eq!(
                step(work, S::Waiting, E::QuitNow),
                (S::Waiting, A::EndNow),
                "ADR 0124 item 20: Quit Now in the wait must end the app."
            );
            assert_eq!(
                step(work, S::Waiting, E::QuitAfterWrite),
                (S::Waiting, A::Continue)
            );
            assert_eq!(
                step(work, S::Waiting, E::OpenStudio),
                (S::Running, A::Continue),
                "ADR 0124 item 20: Open Studio in the wait must cancel the quit."
            );
            assert_eq!(
                step(work, S::Waiting, E::NoWork),
                (S::Waiting, A::StopApiAndEnd),
                "ADR 0124 item 20: the end of the work must stop the API and end the app."
            );
        }
    }

    #[test]
    fn the_title_counts_the_work() {
        let title = |writes, uploads| dialog_title(WorkCount { writes, uploads }, Language::En);
        assert_eq!(title(0, 0), "Studio Is Working");
        assert_eq!(title(1, 0), "Studio Is Writing 1 Feed");
        assert_eq!(title(2, 0), "Studio Is Writing 2 Feeds");
        assert_eq!(title(0, 1), "Studio Is Receiving 1 Music File");
        assert_eq!(title(0, 3), "Studio Is Receiving 3 Music Files");
        assert_eq!(
            title(1, 1),
            "Studio Is Writing 1 Feed And Receiving 1 Music File"
        );
        assert_eq!(
            title(2, 3),
            "Studio Is Writing 2 Feeds And Receiving 3 Music Files"
        );
        assert_eq!(
            title(1, 3),
            "Studio Is Writing 1 Feed And Receiving 3 Music Files"
        );
        assert_eq!(
            title(2, 1),
            "Studio Is Writing 2 Feeds And Receiving 1 Music File"
        );
    }

    #[test]
    fn cancel_clears_the_collection_that_waits_to_open() {
        let pending = || Some("test".to_string());
        // The user selects "Open" during a write, then "Cancel".
        let (state, action) = step(BUSY, S::Running, E::Quit);
        assert_eq!(action, A::ShowDialog);
        assert_eq!(pending_after(E::Quit, action, pending()), pending());
        let (state, action) = step(BUSY, state, E::Cancel);
        assert_eq!(state, S::Running);
        assert_eq!(pending_after(E::Cancel, action, pending()), None);
    }

    #[test]
    fn open_studio_during_the_wait_clears_the_collection_that_waits_to_open() {
        let pending = || Some("test".to_string());
        let (_, action) = step(BUSY, S::Waiting, E::OpenStudio);
        assert_eq!(pending_after(E::OpenStudio, action, pending()), None);
    }

    #[test]
    fn the_collection_stays_selected_when_the_quit_goes_on() {
        let pending = || Some("test".to_string());
        for (state, event) in [
            (S::Asking, E::QuitAfterWrite),
            (S::Asking, E::QuitNow),
            (S::Waiting, E::NoWork),
            (S::Waiting, E::QuitNow),
            // A second "Quit" while the dialog shows changes nothing.
            (S::Asking, E::Quit),
        ] {
            let (_, action) = step(BUSY, state, event);
            assert_eq!(pending_after(event, action, pending()), pending());
        }
    }

    #[test]
    fn each_word_of_the_quit_has_its_english_text() {
        assert_eq!(
            words(false, Language::En),
            QuitWords {
                message: "If you quit now, the write stops. You then must do the write again."
                    .to_string(),
                after_write: "Quit After Write".to_string(),
                now: "Quit Now".to_string(),
                cancel: "Cancel".to_string(),
                waiting: "Quits after the write…".to_string(),
            }
        );
        assert_eq!(
            words(true, Language::En),
            QuitWords {
                message: "If you open the collection now, the write stops. You then must do the \
                          write again."
                    .to_string(),
                after_write: "Open After Write".to_string(),
                now: "Open Now".to_string(),
                cancel: "Cancel".to_string(),
                waiting: "Opens the collection after the write…".to_string(),
            }
        );
    }

    #[test]
    fn a_change_of_collection_does_not_say_quit() {
        let open = words(true, Language::En);
        for text in [&open.message, &open.after_write, &open.now, &open.waiting] {
            assert!(!text.to_lowercase().contains("quit"), "{text}");
        }
    }

    #[test]
    fn a_button_label_gives_its_event() {
        for opening in [false, true] {
            let words = words(opening, Language::En);
            let event = |label| event_for_label(label, &words);
            assert_eq!(event(&words.after_write), E::QuitAfterWrite);
            assert_eq!(event(&words.now), E::QuitNow);
            assert_eq!(event(&words.cancel), E::Cancel);
            assert_eq!(event("something else"), E::Cancel);
        }
    }
}
