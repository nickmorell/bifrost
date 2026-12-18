//! Bluesky's notification settings in Settings: what reaches your Notifications list
//! and your phone, shared with every Bluesky app on the account. Each change is saved
//! at once, and the settings are read again if Bluesky refuses it.

mod view;

#[cfg(test)]
mod tests;

use crate::api::ApiError;
use crate::api::service::NotifyPrefsApi;
use crate::features::Update;
use crate::model::{NotifyKind, NotifyPref, NotifyPrefs as Saved};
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
}

#[derive(Debug)]
pub enum Event {
    /// A change could not be saved.
    Failed(ApiError),
}

impl NotifyPrefs {
    pub fn update(&mut self, msg: Msg, api: &impl NotifyPrefsApi) -> Update<Msg, Event> {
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
                let api = api.clone();
                Update::task(Task::perform(
                    async move { api.set_notify_pref(kind, pref).await },
                    Msg::Done,
                ))
            }
            Msg::Done(Ok(())) => Update::none(),
            // Read again, so the card shows what Bluesky has.
            Msg::Done(Err(e)) => self.update(Msg::Load, api).and(Event::Failed(e)),
        }
    }
}
