//! The bell on an account: being notified when it posts.

use super::{ActorViewer, Profile};
use serde::Deserialize;

/// Which of an account's posts you are notified about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Subscription {
    pub post: bool,
    pub reply: bool,
}

impl Subscription {
    pub const POSTS: Self = Self {
        post: true,
        reply: false,
    };
    pub const POSTS_AND_REPLIES: Self = Self {
        post: true,
        reply: true,
    };
    /// No notifications.
    pub const OFF: Self = Self {
        post: false,
        reply: false,
    };
}

impl ActorViewer {
    /// What you are notified about when they post, [`Subscription::OFF`] when nothing.
    pub fn subscription(&self) -> Subscription {
        self.activity_subscription.unwrap_or_default()
    }
}

/// Who an account lets be notified about its posts.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscribable {
    /// "followers", "mutuals" or "none".
    pub allow_subscriptions: String,
}

impl Profile {
    /// Whether they let you be notified when they post.
    pub fn can_subscribe(&self) -> bool {
        let Some(who) = &self.associated.activity_subscription else {
            return false;
        };
        let following = self.viewer.following.is_some();
        match who.allow_subscriptions.as_str() {
            "followers" => following,
            "mutuals" => following && self.viewer.followed_by.is_some(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn who_can_be_notified_is_up_to_the_account() {
        let with = |who: &str, viewer: serde_json::Value| -> bool {
            let p: Profile = serde_json::from_value(json!({
                "did": "did:plc:a", "handle": "a.test", "viewer": viewer,
                "associated": {"activitySubscription": {"allowSubscriptions": who}}
            }))
            .unwrap();
            p.can_subscribe()
        };
        let following = json!({"following": "at://me/app.bsky.graph.follow/1"});
        let mutual = json!({"following": "at://me/app.bsky.graph.follow/1",
                            "followedBy": "at://did:plc:a/app.bsky.graph.follow/1"});
        assert!(!with("followers", json!({})));
        assert!(with("followers", following.clone()));
        assert!(!with("mutuals", following));
        assert!(with("mutuals", mutual.clone()));
        assert!(!with("none", mutual));
    }
}
