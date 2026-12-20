//! What you do to posts and accounts: likes, reposts, bookmarks, deleting, pinning,
//! muting threads, following, muting and blocking, and who can reply to your posts
//! ([`who`]).
//!
//! Each change shows at once and is put back if the server refuses it. The posts and
//! accounts themselves are cached all over the app, so this feature doesn't change
//! them: it reports each change as an [`Event`] carrying a [`PostChange`] or
//! [`ActorChange`] the app applies to every copy.

mod change;
mod message;
mod mute;
mod redraft;
mod update;
pub mod who;

#[cfg(test)]
mod tests;

pub use change::{ActorChange, PostChange};
pub use message::{Event, Known, Msg, Toggle};
pub use mute::mute_menu;
pub use redraft::redraft_dialog;

use crate::model::{AtUri, Redraft};

/// What the actions keep between messages.
#[derive(Debug, Default)]
pub struct Actions {
    /// The post whose Delete was pressed once and waits to be confirmed.
    confirm_delete: Option<AtUri>,
    /// The post "Delete and redraft" was picked for, waiting to be confirmed.
    redrafting: Option<Redraft>,
}

impl Actions {
    /// The post waiting for its delete to be confirmed.
    pub fn confirm_delete(&self) -> Option<&AtUri> {
        self.confirm_delete.as_ref()
    }

    /// The post waiting to be confirmed for deleting and writing again.
    pub fn redrafting(&self) -> Option<&Redraft> {
        self.redrafting.as_ref()
    }

    /// Forgets a delete or redraft waiting to be confirmed.
    pub fn cancel_delete(&mut self) {
        self.confirm_delete = None;
        self.redrafting = None;
    }
}
