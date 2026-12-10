//! Feeds, threads, feed generators and trending topics.

use super::{AtUri, Author, PostView};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "$type")]
pub enum FeedReason {
    #[serde(rename = "app.bsky.feed.defs#reasonRepost")]
    Repost { by: Box<Author> },
    #[serde(rename = "app.bsky.feed.defs#reasonPin")]
    Pin,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "$type")]
pub enum MaybePost {
    #[serde(rename = "app.bsky.feed.defs#postView")]
    Post(Box<PostView>),
    #[serde(other)]
    Unavailable,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FeedReplyContext {
    pub parent: MaybePost,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FeedItem {
    pub post: PostView,
    pub reason: Option<FeedReason>,
    pub reply: Option<FeedReplyContext>,
    #[serde(rename = "opThreadPostIndex")]
    op_thread_index: Option<u32>,
    #[serde(rename = "opThreadPostCount")]
    op_thread_count: Option<u32>,
}

impl FeedItem {
    /// Where the post sits in its author's own thread: post 1 of 5 is `(1, 5)`.
    pub fn thread_place(&self) -> Option<(u32, u32)> {
        thread_place(self.op_thread_index, self.op_thread_count)
    }
}

/// A post's place in its author's own thread, from Bluesky's 1-based index and the
/// thread's length. A thread of one post, or numbers that don't fit, have none.
pub(super) fn thread_place(index: Option<u32>, count: Option<u32>) -> Option<(u32, u32)> {
    let (i, n) = (index?, count?);
    (n > 1 && (1..=n).contains(&i)).then_some((i, n))
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "$type")]
pub enum ThreadNode {
    #[serde(rename = "app.bsky.feed.defs#threadViewPost")]
    Post(Box<ThreadPost>),
    #[serde(rename = "app.bsky.feed.defs#notFoundPost")]
    NotFound,
    #[serde(rename = "app.bsky.feed.defs#blockedPost")]
    Blocked,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadPost {
    pub post: PostView,
    pub parent: Option<ThreadNode>,
    #[serde(default)]
    pub replies: Vec<ThreadNode>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedGenerator {
    pub uri: AtUri,
    pub display_name: String,
    pub avatar: Option<String>,
    pub description: Option<String>,
}

/// A trending topic. `link` is a path on bsky.app: a search or a feed.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trend {
    pub topic: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub link: String,
}

/// Where tapping a trend goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrendTarget {
    Search(String),
    /// A feed by its owner's handle (or DID) and record key.
    Feed(String, String),
}

impl Trend {
    pub fn name(&self) -> &str {
        self.display_name
            .as_deref()
            .filter(|n| !n.is_empty())
            .unwrap_or(&self.topic)
    }

    pub fn target(&self) -> TrendTarget {
        let path = self.link.split('?').next().unwrap_or("");
        let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
        if let ["profile", owner, "feed", rkey] = parts.as_slice() {
            return TrendTarget::Feed((*owner).into(), (*rkey).into());
        }
        let query = self.link.split_once('?').and_then(|(_, q)| {
            url::form_urlencoded::parse(q.as_bytes())
                .find(|(k, _)| k == "q")
                .map(|(_, v)| v.into_owned())
        });
        TrendTarget::Search(
            query
                .filter(|q| !q.is_empty())
                .unwrap_or_else(|| self.topic.clone()),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::model::*;

    #[test]
    fn feed_items_know_their_place_in_the_authors_thread() {
        let item = |extra: serde_json::Value| {
            let mut v = serde_json::json!({"post": {
                "uri": "at://did:plc:a/app.bsky.feed.post/1",
                "cid": "c",
                "author": {"did": "did:plc:a", "handle": "a.test"},
                "record": {"text": "hi", "createdAt": "2026-01-01T00:00:00Z"},
            }});
            if let (Some(v), Some(extra)) = (v.as_object_mut(), extra.as_object()) {
                v.extend(extra.clone());
            }
            serde_json::from_value::<FeedItem>(v).unwrap()
        };
        let numbered = serde_json::json!({"opThreadPostIndex": 2, "opThreadPostCount": 5});
        assert_eq!(item(numbered).thread_place(), Some((2, 5)));
        assert_eq!(item(serde_json::json!({})).thread_place(), None);
        assert_eq!(super::thread_place(Some(1), Some(1)), None);
        assert_eq!(super::thread_place(Some(6), Some(5)), None);
        assert_eq!(super::thread_place(Some(0), Some(5)), None);
    }

    #[test]
    fn trend_targets() {
        let t = |link: &str| {
            Trend {
                topic: "Topic".into(),
                display_name: None,
                link: link.into(),
            }
            .target()
        };
        assert_eq!(
            t("/profile/trending.bsky.app/feed/abc"),
            TrendTarget::Feed("trending.bsky.app".into(), "abc".into())
        );
        assert_eq!(
            t("/search?q=%23rust+lang"),
            TrendTarget::Search("#rust lang".into())
        );
        assert_eq!(t(""), TrendTarget::Search("Topic".into()));
    }
}
