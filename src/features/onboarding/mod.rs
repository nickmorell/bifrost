//! Finding people to follow: pick the topics you care about, and see the starter
//! packs Bluesky suggests for them. Shown once to a new account when it first signs
//! in to BiFrost, and from Settings at any time.
//!
//! The picks are saved to the account's Bluesky preferences by the app (the
//! [`Event::SaveInterests`] it is given), so other apps see them too.

mod view;

#[cfg(test)]
mod tests;

use crate::api::ApiError;
use crate::api::service::OnboardingApi;
use crate::features::Update;
use crate::model::{AtUri, StarterPackBasic};
use iced::Task;
use std::collections::BTreeSet;

/// The topics Bluesky suggests for, as `(id, name)`. The ids are Bluesky's own, the
/// same ones its app saves.
pub const TOPICS: [(&str, &str); 24] = [
    ("animals", "Animals"),
    ("art", "Art"),
    ("books", "Books"),
    ("comedy", "Comedy"),
    ("comics", "Comics"),
    ("culture", "Culture"),
    ("dev", "Software dev"),
    ("education", "Education"),
    ("finance", "Finance"),
    ("food", "Food"),
    ("gaming", "Video games"),
    ("journalism", "Journalism"),
    ("movies", "Movies"),
    ("music", "Music"),
    ("nature", "Nature"),
    ("news", "News"),
    ("pets", "Pets"),
    ("photography", "Photography"),
    ("politics", "Politics"),
    ("science", "Science"),
    ("sports", "Sports"),
    ("tech", "Tech"),
    ("tv", "TV"),
    ("writers", "Writers"),
];

/// Accounts following this many people or more are past needing suggestions.
const SETTLED_FOLLOWS: u64 = 10;

/// Whether an account signing in here for the first time should be shown the
/// screen: it follows few people and has picked no topics anywhere.
pub fn due(follows: u64, interests: &[String]) -> bool {
    follows < SETTLED_FOLLOWS && interests.is_empty()
}

/// The screen: the topics picked, and the packs suggested for them once asked.
#[derive(Debug, Default)]
pub struct FindPeople {
    picked: BTreeSet<String>,
    /// What the account had saved when the screen opened.
    saved: Vec<String>,
    packs: Packs,
}

#[derive(Debug, Default)]
enum Packs {
    /// Still picking topics.
    #[default]
    Picking,
    Loading,
    /// The suggestions; empty when Bluesky had none or couldn't be reached.
    Ready(Vec<StarterPackBasic>),
}

#[derive(Debug, Clone)]
pub enum Msg {
    /// Start again, with the topics the account already has.
    Open(Vec<String>),
    Pick(String),
    /// Save the topics and look for packs.
    Next,
    Loaded(Vec<String>, Result<Vec<StarterPackBasic>, ApiError>),
    /// Back to the topics.
    Change,
    OpenPack(AtUri),
    Search,
    /// Skip, or finished.
    Close,
}

#[derive(Debug)]
pub enum Event {
    /// Save these topics to the account's preferences.
    SaveInterests(Vec<String>),
    OpenPack(AtUri),
    /// Open Search, to look for people another way.
    Search,
    /// Leave the screen.
    Close,
    /// The suggestions failed and the screen says so; only a lost session needs
    /// the app.
    ErrorShown(ApiError),
}

impl FindPeople {
    pub fn update(&mut self, msg: Msg, api: &impl OnboardingApi) -> Update<Msg, Event> {
        match msg {
            Msg::Open(saved) => {
                self.picked = saved.iter().cloned().collect();
                self.saved = saved;
                self.packs = Packs::Picking;
                Update::none()
            }
            Msg::Pick(id) => {
                if !self.picked.remove(&id) {
                    self.picked.insert(id);
                }
                Update::none()
            }
            Msg::Next if self.picked.is_empty() => Update::none(),
            Msg::Next => {
                let picked: Vec<String> = self.picked.iter().cloned().collect();
                self.packs = Packs::Loading;
                let mut out = Update::task(Task::perform(
                    {
                        let (api, picked) = (api.clone(), picked.clone());
                        async move { (picked.clone(), api.suggested_packs(picked).await) }
                    },
                    |(asked, r)| Msg::Loaded(asked, r),
                ));
                let mut before = self.saved.clone();
                before.sort();
                if before != picked {
                    self.saved.clone_from(&picked);
                    out = out.and(Event::SaveInterests(picked));
                }
                out
            }
            Msg::Loaded(asked, result) => {
                // An answer for topics since changed is dropped.
                let current =
                    matches!(self.packs, Packs::Loading) && asked.iter().eq(self.picked.iter());
                if !current {
                    return Update::none();
                }
                match result {
                    Ok(packs) => {
                        self.packs = Packs::Ready(packs);
                        Update::none()
                    }
                    Err(e) => {
                        self.packs = Packs::Ready(Vec::new());
                        Update::event(Event::ErrorShown(e))
                    }
                }
            }
            Msg::Change => {
                self.packs = Packs::Picking;
                Update::none()
            }
            Msg::OpenPack(uri) => Update::event(Event::OpenPack(uri)),
            Msg::Search => Update::event(Event::Search),
            Msg::Close => Update::event(Event::Close),
        }
    }
}
