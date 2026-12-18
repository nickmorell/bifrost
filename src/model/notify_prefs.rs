//! Your notification settings on Bluesky: what its Notifications list and the phone
//! app's push notifications include. Every Bluesky app on the account shares them.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// A kind of notification with its own setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotifyKind {
    Replies,
    Mentions,
    Quotes,
    Likes,
    Reposts,
    Follows,
    LikesOfReposts,
    RepostsOfReposts,
    /// Posts by accounts whose bell you turned on.
    Posts,
    /// Starter pack joins and verification, which are set together.
    Other,
}

impl NotifyKind {
    pub const ALL: [NotifyKind; 10] = [
        NotifyKind::Replies,
        NotifyKind::Mentions,
        NotifyKind::Quotes,
        NotifyKind::Likes,
        NotifyKind::Reposts,
        NotifyKind::Follows,
        NotifyKind::LikesOfReposts,
        NotifyKind::RepostsOfReposts,
        NotifyKind::Posts,
        NotifyKind::Other,
    ];

    /// What Bluesky calls it.
    fn keys(self) -> &'static [&'static str] {
        match self {
            NotifyKind::Replies => &["reply"],
            NotifyKind::Mentions => &["mention"],
            NotifyKind::Quotes => &["quote"],
            NotifyKind::Likes => &["like"],
            NotifyKind::Reposts => &["repost"],
            NotifyKind::Follows => &["follow"],
            NotifyKind::LikesOfReposts => &["likeViaRepost"],
            NotifyKind::RepostsOfReposts => &["repostViaRepost"],
            NotifyKind::Posts => &["subscribedPost"],
            NotifyKind::Other => &["starterpackJoined", "verified", "unverified"],
        }
    }
}

/// The setting of one kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotifyPref {
    /// It shows in the Notifications list.
    pub list: bool,
    /// The phone app sends a push notification.
    pub push: bool,
    /// Only from people you follow. `None` for kinds that can't be narrowed.
    pub follows_only: Option<bool>,
}

impl NotifyPref {
    fn read(v: &Value) -> Option<Self> {
        Some(Self {
            list: v.get("list")?.as_bool()?,
            push: v.get("push")?.as_bool()?,
            follows_only: v
                .get("include")
                .and_then(Value::as_str)
                .map(|who| who == "follows"),
        })
    }

    fn write(self) -> Value {
        let mut v = json!({"list": self.list, "push": self.push});
        if let Some(only) = self.follows_only {
            v["include"] = json!(if only { "follows" } else { "all" });
        }
        v
    }
}

/// Your settings, by kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotifyPrefs(BTreeMap<NotifyKind, NotifyPref>);

impl NotifyPrefs {
    /// Read from Bluesky's answer; a kind it doesn't send is left out.
    pub fn from_json(v: &Value) -> Self {
        let read = |k: NotifyKind| {
            let first = k.keys().first()?;
            Some((k, NotifyPref::read(v.get(first)?)?))
        };
        Self(NotifyKind::ALL.into_iter().filter_map(read).collect())
    }

    pub fn get(&self, kind: NotifyKind) -> Option<NotifyPref> {
        self.0.get(&kind).copied()
    }

    pub fn set(&mut self, kind: NotifyKind, pref: NotifyPref) {
        self.0.insert(kind, pref);
    }

    /// What to send to change one kind and leave the rest as they are.
    pub fn change(kind: NotifyKind, pref: NotifyPref) -> Value {
        let all: Map<String, Value> = kind
            .keys()
            .iter()
            .map(|k| ((*k).to_string(), pref.write()))
            .collect();
        Value::Object(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_bluesky_sends_and_writes_back_only_the_change() {
        let p = NotifyPrefs::from_json(&json!({
            "like": {"include": "follows", "list": true, "push": false},
            "subscribedPost": {"list": true, "push": true},
        }));
        let like = p.get(NotifyKind::Likes).unwrap();
        assert!(like.list && !like.push);
        assert_eq!(like.follows_only, Some(true));
        assert_eq!(p.get(NotifyKind::Posts).unwrap().follows_only, None);
        assert_eq!(p.get(NotifyKind::Replies), None, "not sent");

        let everyone = NotifyPref {
            follows_only: Some(false),
            ..like
        };
        assert_eq!(
            NotifyPrefs::change(NotifyKind::Likes, everyone),
            json!({"like": {"include": "all", "list": true, "push": false}})
        );
    }

    #[test]
    fn everything_else_is_set_together() {
        let pref = NotifyPref {
            list: false,
            push: false,
            follows_only: None,
        };
        let off = json!({"list": false, "push": false});
        assert_eq!(
            NotifyPrefs::change(NotifyKind::Other, pref),
            json!({"starterpackJoined": off, "verified": off, "unverified": off})
        );
    }
}
