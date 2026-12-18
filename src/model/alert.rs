//! Which kinds of activity BiFrost tells you about through the operating system's
//! notifications while its window is in the background.

use serde::{Deserialize, Serialize};

/// A kind of activity that can pop up as an OS notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    /// Mentions and quotes of your posts.
    Mentions,
    Replies,
    Likes,
    Reposts,
    Follows,
    /// Posts by accounts whose bell you turned on.
    Posts,
    /// Direct messages.
    Messages,
}

impl AlertKind {
    pub const ALL: [AlertKind; 7] = [
        AlertKind::Mentions,
        AlertKind::Replies,
        AlertKind::Likes,
        AlertKind::Reposts,
        AlertKind::Follows,
        AlertKind::Posts,
        AlertKind::Messages,
    ];

    /// The kind a notification's `reason` belongs to, if it is one BiFrost alerts on.
    pub fn of_reason(reason: &str) -> Option<AlertKind> {
        Some(match reason {
            "mention" | "quote" => AlertKind::Mentions,
            "reply" => AlertKind::Replies,
            "like" | "like-via-repost" => AlertKind::Likes,
            "repost" | "repost-via-repost" => AlertKind::Reposts,
            "follow" => AlertKind::Follows,
            "subscribed-post" => AlertKind::Posts,
            _ => return None,
        })
    }
}

/// Which kinds are switched on. Mentions, direct messages and posts by accounts you
/// asked to hear from are on to begin with; the rest would be noise for most people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub mentions: bool,
    pub replies: bool,
    pub likes: bool,
    pub reposts: bool,
    pub follows: bool,
    pub posts: bool,
    pub messages: bool,
    /// Whether a direct message's notice shows what it says, not just who sent it.
    /// Off to begin with, so a message can't be read off a locked or shared screen.
    pub message_text: bool,
}

impl Default for Alerts {
    fn default() -> Self {
        Self {
            mentions: true,
            replies: false,
            likes: false,
            reposts: false,
            follows: false,
            posts: true,
            messages: true,
            message_text: false,
        }
    }
}

impl Alerts {
    pub fn is_on(&self, kind: AlertKind) -> bool {
        *self.slot(kind)
    }

    pub fn set(&mut self, kind: AlertKind, on: bool) {
        *self.slot_mut(kind) = on;
    }

    /// Whether any notification kind (anything but direct messages) is on.
    pub fn any_notifications(&self) -> bool {
        self.mentions || self.replies || self.likes || self.reposts || self.follows || self.posts
    }

    fn slot(&self, kind: AlertKind) -> &bool {
        match kind {
            AlertKind::Mentions => &self.mentions,
            AlertKind::Replies => &self.replies,
            AlertKind::Likes => &self.likes,
            AlertKind::Reposts => &self.reposts,
            AlertKind::Follows => &self.follows,
            AlertKind::Posts => &self.posts,
            AlertKind::Messages => &self.messages,
        }
    }

    fn slot_mut(&mut self, kind: AlertKind) -> &mut bool {
        match kind {
            AlertKind::Mentions => &mut self.mentions,
            AlertKind::Replies => &mut self.replies,
            AlertKind::Likes => &mut self.likes,
            AlertKind::Reposts => &mut self.reposts,
            AlertKind::Follows => &mut self.follows,
            AlertKind::Posts => &mut self.posts,
            AlertKind::Messages => &mut self.messages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_you_asked_for_is_on_by_default() {
        let a = Alerts::default();
        let on: Vec<AlertKind> = AlertKind::ALL.into_iter().filter(|k| a.is_on(*k)).collect();
        assert_eq!(
            on,
            [AlertKind::Mentions, AlertKind::Posts, AlertKind::Messages]
        );
    }

    #[test]
    fn missing_fields_keep_their_defaults() {
        let a: Alerts = serde_json::from_str(r#"{"likes":true}"#).unwrap();
        assert!(a.likes && a.mentions && a.messages && !a.follows);
    }

    #[test]
    fn quotes_count_as_mentions_and_unknown_reasons_as_nothing() {
        assert_eq!(AlertKind::of_reason("quote"), Some(AlertKind::Mentions));
        assert_eq!(AlertKind::of_reason("starterpack-joined"), None);
    }

    #[test]
    fn set_switches_one_kind() {
        let mut a = Alerts::default();
        a.set(AlertKind::Follows, true);
        a.set(AlertKind::Mentions, false);
        assert!(a.follows && !a.mentions && a.any_notifications());
    }
}
