//! The app's side of muting (`features::actions`): what is kept on this computer about
//! your mutes, and the mute menu on posts and profiles.

use super::{App, Message};
use crate::features::actions::mute_menu;
use crate::model::{ActorViewer, Did, Embed, KeptMutes};
use crate::moderation::Local;
use iced::Element;

impl App {
    /// What this computer knows about the mutes of the account signed in.
    pub(super) fn kept_mutes(&self) -> Option<&KeptMutes> {
        self.settings.mutes.get(&self.my_did)
    }

    pub(super) fn change_mutes(&mut self, change: impl FnOnce(&mut KeptMutes)) {
        let kept = self.settings.mutes.entry(self.my_did.clone()).or_default();
        let before = kept.clone();
        change(kept);
        if *kept != before {
            self.save_settings();
        }
    }

    /// What can be muted of an account, as a menu.
    pub(super) fn mute_choices<'a>(&self, did: &Did, v: &'a ActorViewer) -> Element<'a, Message> {
        mute_menu(did, v, self.kept_mutes()).map(Message::Action)
    }

    /// This computer's own rules for a post by `author` with these embeds.
    pub(super) fn local_rules(&self, author: &str, embeds: &[Embed]) -> Local {
        Local {
            show_muted: self.kept_mutes().is_some_and(|k| k.shows(author)),
            undescribed: self.settings.hide_undescribed && embeds.iter().any(Embed::lacks_alt_text),
        }
    }
}
