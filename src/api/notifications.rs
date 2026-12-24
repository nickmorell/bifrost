//! Notifications: reading them, your notification settings, and being notified about
//! an account's posts.

use super::{AnyAgent, ApiError, Client, PAGE_SIZE, conv, lenient_items, now_iso, xrpc_err};
use crate::model::{Notification, NotifyKind, NotifyPref, NotifyPrefs, Page, Subscription};
use serde_json::{Value, json};

impl Client {
    pub async fn notifications(
        &self,
        cursor: Option<String>,
    ) -> Result<Page<Notification>, ApiError> {
        let out = xrpc!(self, |a| a.api.app.bsky.notification.list_notifications(
            conv(json!({"limit": PAGE_SIZE, "cursor": cursor}))?
        ));
        Ok(Page {
            items: lenient_items(conv(&out.notifications)?),
            cursor: out.data.cursor.clone(),
        })
    }

    pub async fn unread_count(&self) -> Result<u64, ApiError> {
        let out = xrpc!(self, |a| a
            .api
            .app
            .bsky
            .notification
            .get_unread_count(conv(json!({}))?));
        Ok(out.count.max(0) as u64)
    }

    pub async fn mark_notifications_seen(&self) -> Result<(), ApiError> {
        let now = now_iso();
        xrpc!(self, |a| a
            .api
            .app
            .bsky
            .notification
            .update_seen(conv(json!({ "seenAt": now }))?));
        Ok(())
    }

    /// Your notification settings on Bluesky.
    pub async fn notify_prefs(&self) -> Result<NotifyPrefs, ApiError> {
        let out = xrpc!(self, |a| a
            .api
            .app
            .bsky
            .notification
            .get_preferences(conv(json!({}))?));
        let prefs: Value = conv(&out.preferences)?;
        Ok(NotifyPrefs::from_json(&prefs))
    }

    /// Changes the notification settings of these kinds, in one call.
    pub async fn set_notify_prefs(
        &self,
        changes: Vec<(NotifyKind, NotifyPref)>,
    ) -> Result<(), ApiError> {
        xrpc!(self, |a| a
            .api
            .app
            .bsky
            .notification
            .put_preferences_v2(conv(NotifyPrefs::changes(&changes))?));
        Ok(())
    }

    /// Chooses which of an account's posts you are notified about.
    pub async fn notify_about(&self, did: &str, what: Subscription) -> Result<(), ApiError> {
        xrpc!(self, |a| a
            .api
            .app
            .bsky
            .notification
            .put_activity_subscription(conv(json!({
                "subject": did,
                "activitySubscription": {"post": what.post, "reply": what.reply},
            }))?));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_api::app::bsky::notification::{defs, put_preferences_v2};

    /// Each change fits the call it goes through, with nothing lost on the way.
    #[test]
    fn settings_fit_what_bluesky_takes() {
        let mut all = json!({"chat": {"include": "all", "push": true}});
        for k in [
            "follow",
            "like",
            "likeViaRepost",
            "mention",
            "quote",
            "reply",
            "repost",
            "repostViaRepost",
        ] {
            all[k] = json!({"include": "all", "list": true, "push": false});
        }
        for k in [
            "starterpackJoined",
            "subscribedPost",
            "unverified",
            "verified",
        ] {
            all[k] = json!({"list": true, "push": false});
        }
        let typed: defs::Preferences = serde_json::from_value(all).unwrap();
        let sent: Value = conv(&typed).unwrap();
        let prefs = NotifyPrefs::from_json(&sent);
        for kind in NotifyKind::ALL {
            let change = NotifyPrefs::changes(&[(kind, prefs.get(kind).unwrap())]);
            let input: put_preferences_v2::Input = conv(&change).unwrap();
            let sent: Value = conv(&input).unwrap();
            assert_eq!(sent, change, "{kind:?}");
        }
    }
}
