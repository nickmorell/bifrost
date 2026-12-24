//! Muting an account: for good, for a while, or only its reposts, and the part of it
//! kept on this computer. Bluesky keeps the mute itself but has no end date for it, and
//! can't make an exception to a muted list.

use super::{AtUri, Did};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What to mute of an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mute {
    /// Nothing.
    Off,
    /// Only what they repost.
    Reposts,
    /// Everything, for good or for a while.
    All(Option<MuteFor>),
}

/// How long a mute can last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuteFor {
    Hour,
    Day,
    Week,
}

impl MuteFor {
    pub const ALL: [MuteFor; 3] = [MuteFor::Hour, MuteFor::Day, MuteFor::Week];

    /// Such as "an hour".
    pub fn label(self) -> &'static str {
        match self {
            MuteFor::Hour => "an hour",
            MuteFor::Day => "a day",
            MuteFor::Week => "a week",
        }
    }

    pub fn length(self) -> Duration {
        match self {
            MuteFor::Hour => Duration::hours(1),
            MuteFor::Day => Duration::days(1),
            MuteFor::Week => Duration::weeks(1),
        }
    }
}

/// The moderation list that mutes an account.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MutedBy {
    pub uri: AtUri,
    pub name: String,
}

/// When a mute ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedMute {
    pub until: DateTime<Utc>,
    /// Their reposts were hidden before, and are again once it ends.
    #[serde(default)]
    pub then_reposts: bool,
}

/// What BiFrost keeps about one account's mutes on this computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptMutes {
    timed: BTreeMap<Did, TimedMute>,
    /// People shown even though a list you mute has them on it.
    shown: BTreeSet<Did>,
    /// Threads muted for a while, by their first post, and when they are unmuted.
    threads: BTreeMap<AtUri, DateTime<Utc>>,
}

impl KeptMutes {
    /// Remembers when the mute of `did` ends, or that it has no end.
    pub fn set_end(&mut self, did: &Did, end: Option<TimedMute>) {
        match end {
            Some(t) => _ = self.timed.insert(did.clone(), t),
            None => _ = self.timed.remove(did),
        }
    }

    pub fn until(&self, did: &str) -> Option<DateTime<Utc>> {
        self.timed.get(did).map(|t| t.until)
    }

    /// The mutes that are over.
    pub fn ended(&self, now: DateTime<Utc>) -> Vec<(Did, TimedMute)> {
        let over = self.timed.iter().filter(|(_, t)| t.until <= now);
        over.map(|(did, t)| (did.clone(), *t)).collect()
    }

    /// Whether any mute is waiting to end.
    pub fn any_timed(&self) -> bool {
        !self.timed.is_empty() || !self.threads.is_empty()
    }

    /// Remembers when the thread starting at `root` is unmuted, or that it isn't.
    pub fn set_thread_end(&mut self, root: &AtUri, until: Option<DateTime<Utc>>) {
        match until {
            Some(t) => _ = self.threads.insert(root.clone(), t),
            None => _ = self.threads.remove(root),
        }
    }

    pub fn thread_until(&self, root: &str) -> Option<DateTime<Utc>> {
        self.threads.get(root).copied()
    }

    /// The threads whose time is up.
    pub fn ended_threads(&self, now: DateTime<Utc>) -> Vec<AtUri> {
        let over = self.threads.iter().filter(|(_, until)| **until <= now);
        over.map(|(root, _)| root.clone()).collect()
    }

    /// Whether `did` is shown despite being on a list you mute.
    pub fn shows(&self, did: &str) -> bool {
        self.shown.contains(did)
    }

    pub fn show(&mut self, did: &Did, on: bool) {
        if on {
            self.shown.insert(did.clone());
        } else {
            self.shown.remove(did);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_mutes_end_once_their_time_is_up() {
        let now = DateTime::<Utc>::UNIX_EPOCH;
        let (ann, bob) = (Did::from("did:plc:ann"), Did::from("did:plc:bob"));
        let mut kept = KeptMutes::default();
        let ends = |length: MuteFor| {
            Some(TimedMute {
                until: now + length.length(),
                then_reposts: false,
            })
        };
        kept.set_end(&ann, ends(MuteFor::Hour));
        kept.set_end(&bob, ends(MuteFor::Week));
        assert!(kept.ended(now).is_empty());
        let over = kept.ended(now + MuteFor::Day.length());
        assert_eq!(over.len(), 1);
        assert_eq!(over[0].0, ann);

        kept.set_end(&ann, None);
        assert_eq!(kept.until(&ann), None);
        assert!(kept.any_timed(), "bob's is still running");
    }

    #[test]
    fn quiet_threads_end_once_their_day_is_up() {
        let now = DateTime::<Utc>::UNIX_EPOCH;
        let root = AtUri::new("did:plc:me", "app.bsky.feed.post", "1");
        let mut kept = KeptMutes::default();
        kept.set_thread_end(&root, Some(now + Duration::days(1)));
        assert!(kept.any_timed());
        assert!(kept.ended_threads(now).is_empty());
        assert_eq!(
            kept.ended_threads(now + Duration::days(1)),
            std::slice::from_ref(&root)
        );

        let json = serde_json::to_string(&kept).unwrap();
        let read: KeptMutes = serde_json::from_str(&json).unwrap();
        assert_eq!(read.thread_until(&root), Some(now + Duration::days(1)));

        kept.set_thread_end(&root, None);
        assert!(!kept.any_timed());
    }

    #[test]
    fn what_is_kept_reads_back() {
        let ann = Did::from("did:plc:ann");
        let mut kept = KeptMutes::default();
        kept.show(&ann, true);
        kept.set_end(
            &ann,
            Some(TimedMute {
                until: DateTime::<Utc>::UNIX_EPOCH,
                then_reposts: true,
            }),
        );
        let json = serde_json::to_string(&kept).unwrap();
        assert_eq!(serde_json::from_str::<KeptMutes>(&json).unwrap(), kept);
        kept.show(&ann, false);
        assert!(!kept.shows(&ann));
        assert_eq!(
            serde_json::from_str::<KeptMutes>("{}").unwrap(),
            KeptMutes::default()
        );
    }
}
