//! The app's side of Bluesky's notification settings (`features::notify_prefs`),
//! including Quiet mode, which is kept per account in the settings file.

use super::{App, Message};
use crate::features::notify_prefs::Event;
pub use crate::features::notify_prefs::{Msg, NotifyPrefs};
use iced::Task;

impl App {
    pub(super) fn notify_prefs_update(&mut self, msg: Msg) -> Task<Message> {
        let quiet = self.settings.quiet.get(&self.my_did);
        let out = self.notify_prefs.update(msg, quiet, &self.client);
        let mut tasks = vec![out.task.map(Message::NotifyPrefs)];
        for event in out.events {
            match event {
                Event::Failed(e) => {
                    tasks.push(self.action_failed("change your notification settings", e));
                }
                Event::Quiet(Some(kept)) => {
                    self.settings.quiet.insert(self.my_did.clone(), kept);
                    self.save_settings();
                }
                Event::Quiet(None) => {
                    if self.settings.quiet.remove(&self.my_did).is_some() {
                        self.save_settings();
                    }
                }
            }
        }
        Task::batch(tasks)
    }

    /// Whether the account signed in is in Quiet mode.
    pub(super) fn quiet_on(&self) -> bool {
        self.settings.quiet.contains_key(&self.my_did)
    }

    /// Posts show no like or repost counts: the switch in Settings, or Quiet mode.
    pub(super) fn counts_hidden(&self) -> bool {
        self.settings.hide_counts || self.quiet_on()
    }
}
