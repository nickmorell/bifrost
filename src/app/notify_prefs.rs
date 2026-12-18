//! The app's side of Bluesky's notification settings (`features::notify_prefs`).

use super::{App, Message};
use crate::features::notify_prefs::Event;
pub use crate::features::notify_prefs::{Msg, NotifyPrefs};
use iced::Task;

impl App {
    pub(super) fn notify_prefs_update(&mut self, msg: Msg) -> Task<Message> {
        let out = self.notify_prefs.update(msg, &self.client);
        let mut tasks = vec![out.task.map(Message::NotifyPrefs)];
        for Event::Failed(e) in out.events {
            tasks.push(self.action_failed("change your notification settings", e));
        }
        Task::batch(tasks)
    }
}
