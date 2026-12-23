//! Find your people (`features::onboarding`): offered once to a new account when it
//! first signs in here, and opened from Settings at any time.

use super::{App, Message, Route, nav, prefs};
use crate::features::onboarding::{Event, FindPeople, due};
use crate::model::PrefEdit;
use iced::{Element, Task};

pub use crate::features::onboarding::Msg;

/// The screen, and whether this session's preferences have arrived.
#[derive(Default)]
pub(super) struct Finder {
    screen: FindPeople,
    prefs_loaded: bool,
}

impl App {
    pub(super) fn find_people_update(&mut self, msg: Msg) -> Task<Message> {
        let out = self.find_people.screen.update(msg, &self.client);
        let mut tasks = vec![out.task.map(Message::FindPeople)];
        for event in out.events {
            tasks.push(match event {
                Event::SaveInterests(tags) => self.handle(prefs::edit(PrefEdit::Interests(tags))),
                Event::OpenPack(uri) => self.push_route(Route::StarterPack(uri)),
                Event::Search => self.push_route(Route::Search),
                Event::Close if self.routes.len() > 1 => self.handle(Message::Nav(nav::Msg::Back)),
                Event::Close => self.handle(Message::Nav(nav::Msg::Navigate(Route::Home))),
                Event::ErrorShown(e) => self.handle_session_error(e),
            });
        }
        Task::batch(tasks)
    }

    /// Opens the screen with the topics the account already has picked.
    pub(super) fn open_find_people(&mut self) -> Task<Message> {
        let open = self.find_people_update(Msg::Open(self.prefs.interests.clone()));
        Task::batch([open, self.push_route(Route::FindPeople)])
    }

    /// The preferences arrived; the screen may be due.
    pub(super) fn find_people_prefs_loaded(&mut self) -> Task<Message> {
        self.find_people.prefs_loaded = true;
        self.offer_find_people()
    }

    /// Opens the screen the first time an account signs in here, once its profile
    /// and preferences are known, if it follows few people and has picked no topics.
    pub(super) fn offer_find_people(&mut self) -> Task<Message> {
        let Some(me) = &self.me else {
            return Task::none();
        };
        if !self.find_people.prefs_loaded
            || me.did != self.my_did
            || self.settings.offered_people.contains(&self.my_did)
        {
            return Task::none();
        }
        let due = due(me.follows_count, &self.prefs.interests);
        self.settings.offered_people.insert(self.my_did.clone());
        self.save_settings();
        if due {
            self.open_find_people()
        } else {
            Task::none()
        }
    }

    pub(super) fn find_people_view(&self) -> Element<'_, Message> {
        self.scroll(self.find_people.screen.view().map(Message::FindPeople))
    }
}
