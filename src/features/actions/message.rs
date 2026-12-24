//! What the actions are told, what they need to know, and what they report back.

use super::change::{ActorChange, PostChange};
use super::mute::Muting;
use crate::api::ApiError;
use crate::model::{
    ActorViewer, AtUri, Did, Mute, PostView, Redraft, StrongRef, Subscription, TimedMute,
};
use chrono::{DateTime, Utc};

/// Turning something on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    On,
    Off,
}

impl Toggle {
    pub fn on(self) -> bool {
        self == Toggle::On
    }
}

#[derive(Debug, Clone)]
pub enum Msg {
    Like(AtUri, Toggle),
    Repost(AtUri, Toggle),
    Bookmark(AtUri, Toggle),
    /// Mute or unmute the thread whose first post is at this URI.
    MuteThread(AtUri, Toggle),
    /// Mute the thread whose first post is at this URI for a day.
    QuietThread(AtUri),
    /// A thread was muted for a day, until then, or it was refused.
    ThreadQuieted(AtUri, DateTime<Utc>, Result<(), ApiError>),
    /// A thread's day is up and it was unmuted, or that failed and is tried again.
    ThreadUnquieted(AtUri, Result<(), ApiError>),
    /// Pin a post to the top of your profile, or unpin it.
    Pin(AtUri, Toggle),
    /// Delete was pressed once: ask again.
    AskDelete(AtUri),
    /// Delete was confirmed.
    Delete(AtUri),
    /// "Delete and redraft" was picked for a post: say what is lost, and ask.
    AskRedraft(AtUri),
    /// It was confirmed: delete the post, then write it again.
    Redraft,
    CancelRedraft,
    Follow(Did, Toggle),
    Mute(Did, Mute),
    /// A mute was saved or refused.
    Muted(Muting, Result<(), ApiError>),
    /// End the timed mutes of accounts and threads that are over by now.
    EndMutes(DateTime<Utc>),
    /// Show someone even though you mute a list they are on.
    ShowDespiteList(Did, Toggle),
    OpenList(AtUri),
    Block(Did, Toggle),
    /// Get notifications about an account's posts, or [`Subscription::OFF`] for none.
    Subscribe(Did, Subscription),
    /// A like, repost, follow or block was saved at a URI, or refused.
    Created(Made, Result<AtUri, ApiError>),
    /// A write finished; on failure its change is put back.
    Done(Undo, Result<(), ApiError>),
}

/// A record being created.
#[derive(Debug, Clone)]
pub enum Made {
    Like(AtUri),
    Repost(AtUri),
    Follow(Did),
    Block(Did),
}

/// How to put back a change the server refused.
#[derive(Debug, Clone)]
pub enum Undo {
    Post(AtUri, PostChange, &'static str),
    Thread(AtUri, PostChange, &'static str),
    Actor(Did, ActorChange, &'static str),
    /// Put a deleted post back.
    Delete(AtUri),
    /// Put a post back that was deleted to be written again.
    Redraft(Box<Redraft>),
    /// Show this as the pinned post again.
    Pin(Option<StrongRef>),
}

/// What the actions need to know about what the app has cached.
pub trait Known {
    fn post(&self, uri: &AtUri) -> Option<PostView>;
    fn actor(&self, did: &Did) -> Option<ActorViewer>;
    /// The timed mutes that are over.
    fn ended_mutes(&self, now: DateTime<Utc>) -> Vec<(Did, TimedMute)>;
    /// The threads muted for a while whose time is up, by their first post.
    fn ended_threads(&self, now: DateTime<Utc>) -> Vec<AtUri>;
    /// The post pinned to your profile.
    fn pinned(&self) -> Option<StrongRef>;
}

/// What the app has to do.
#[derive(Debug)]
pub enum Event {
    /// Change every copy of a post.
    Post(AtUri, PostChange),
    /// Change every post in the thread whose first post is at this URI.
    Thread(AtUri, PostChange),
    /// Change every copy of an account.
    Actor(Did, ActorChange),
    /// Remember when the mute of an account ends, or that it has no end.
    MuteEnds(Did, Option<TimedMute>),
    /// Remember when the thread starting at this URI is unmuted, or that it isn't.
    ThreadMuteEnds(AtUri, Option<DateTime<Utc>>),
    /// Remember whether to show someone who is on a list you mute.
    ShowDespiteList(Did, bool),
    /// Take what an account reposted out of the feeds already loaded.
    DropReposts(Did),
    OpenList(AtUri),
    /// Take a post out of everywhere it is shown: it is being deleted.
    Remove(AtUri),
    /// The delete went through: what was kept to put the post back can go.
    Removed(AtUri),
    /// The delete was refused: put the post back.
    PutBack(AtUri),
    /// The post is gone: open what is kept of it in the composer.
    Redraft(Box<Redraft>),
    /// Show this post as the one pinned to your profile.
    ShowPinned(Option<StrongRef>),
    /// The pinned post was saved: your posts list is fetched again.
    PinSaved,
    Toast(String),
    /// `action` failed; say so, unless the session ended.
    Failed(&'static str, ApiError),
}
