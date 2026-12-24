//! Bluesky's notification settings in Settings: what reaches your Notifications list
//! and your phone, shared with every Bluesky app on the account. Each change is saved
//! at once, and the settings are read again if Bluesky refuses it. Quiet mode narrows
//! several of them to people you follow at once, and puts them back when turned off.

mod view;

#[cfg(test)]
mod tests;

use crate::api::ApiError;
use crate::api::service::NotifyPrefsApi;
use crate::features::Update;
use crate::model::{NotifyKind, NotifyPref, NotifyPrefs as Saved, Quiet};
use iced::Task;

/// Your settings, once read.
#[derive(Debug, Default)]
pub struct NotifyPrefs {
    now: Option<Result<Saved, String>>,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Load,
    Loaded(Result<Saved, ApiError>),
    Set(NotifyKind, NotifyPref),
    /// A change was saved or refused.
    Done(Result<(), ApiError>),
    /// Quiet mode was switched on or off.
    Quiet(bool),
    /// Switching Quiet mode was saved, or refused: `back` is Quiet mode as it was.
    QuietDone {
        back: Option<Quiet>,
        result: Result<(), ApiError>,
    },
}

#[derive(Debug)]
pub enum Event {
    /// A change could not be saved.
    Failed(ApiError),
    /// Remember Quiet mode as on, with what to put back, or as off.
    Quiet(Option<Quiet>),
}

impl NotifyPrefs {
    /// `quiet` is Quiet mode as the app keeps it for this account.
    pub fn update(
        &mut self,
        msg: Msg,
        quiet: Option<&Quiet>,
        api: &impl NotifyPrefsApi,
    ) -> Update<Msg, Event> {
        match msg {
            Msg::Load => {
                let api = api.clone();
                Update::task(Task::perform(
                    async move { api.notify_prefs().await },
                    Msg::Loaded,
                ))
            }
            Msg::Loaded(r) => {
                self.now = Some(r.map_err(|e| e.friendly()));
                Update::none()
            }
            Msg::Set(kind, pref) => {
                let Some(Ok(now)) = &mut self.now else {
                    return Update::none();
                };
                now.set(kind, pref);
                save(api, vec![(kind, pref)], Msg::Done)
            }
            Msg::Done(Ok(())) => Update::none(),
            // Read again, so the card shows what Bluesky has.
            Msg::Done(Err(e)) => self.update(Msg::Load, quiet, api).and(Event::Failed(e)),
            Msg::Quiet(true) => {
                let Some(Ok(now)) = &mut self.now else {
                    return Update::none();
                };
                if quiet.is_some() {
                    return Update::none();
                }
                let (kept, changes) = now.quieten();
                let done = |result| Msg::QuietDone { back: None, result };
                save(api, changes, done).and(Event::Quiet(Some(kept)))
            }
            Msg::Quiet(false) => {
                let Some(kept) = quiet.cloned() else {
                    return Update::none();
                };
                let changes = kept.before().to_vec();
                if let Some(Ok(now)) = &mut self.now {
                    for (kind, pref) in &changes {
                        now.set(*kind, *pref);
                    }
                }
                let done = move |result| Msg::QuietDone {
                    back: Some(kept.clone()),
                    result,
                };
                save(api, changes, done).and(Event::Quiet(None))
            }
            Msg::QuietDone { result: Ok(()), .. } => Update::none(),
            Msg::QuietDone {
                back,
                result: Err(e),
            } => self
                .update(Msg::Load, back.as_ref(), api)
                .and(Event::Quiet(back))
                .and(Event::Failed(e)),
        }
    }
}

/// Sends `changes` in one call; nothing is sent when there are none.
fn save(
    api: &impl NotifyPrefsApi,
    changes: Vec<(NotifyKind, NotifyPref)>,
    done: impl Fn(Result<(), ApiError>) -> Msg + Send + 'static,
) -> Update<Msg, Event> {
    if changes.is_empty() {
        return Update::none();
    }
    let api = api.clone();
    Update::task(Task::perform(
        async move { api.set_notify_prefs(changes).await },
        done,
    ))
}
