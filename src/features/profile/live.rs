//! "Go live" on your own profile: the link to your stream and how long to show you
//! as live, as Bluesky's Live Now.

use crate::api::{ApiError, GoLive};
use crate::model::live_service;

/// How long you can show as live, in minutes, with their labels.
pub const LENGTHS: [(u32, &str); 4] = [
    (30, "30 minutes"),
    (60, "1 hour"),
    (120, "2 hours"),
    (240, "4 hours"),
];

#[derive(Debug, Clone)]
pub enum LiveMsg {
    /// "Go live" was pressed.
    Open,
    Url(String),
    Minutes(u32),
    /// The form's "Go live" was pressed.
    Start,
    /// "End live" was pressed.
    End,
    Cancel,
    /// Bluesky answered: `true` when you are now live, `false` when it ended.
    Done(Result<bool, ApiError>),
}

/// The "Go live" form, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub url: String,
    pub minutes: u32,
    pub error: Option<String>,
    /// Waiting for Bluesky.
    pub saving: bool,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            url: String::new(),
            minutes: 60,
            error: None,
            saving: false,
        }
    }
}

impl Form {
    /// What to save, or why the link can't be used.
    pub(super) fn go_live(&self) -> Result<GoLive, String> {
        let url = self.url.trim();
        if live_service(url).is_none() {
            return Err(
                "Use a link to your stream on Streamplace, Twitch, YouTube, Bluecast, Substack or Beehiiv."
                    .into(),
            );
        }
        Ok(GoLive {
            url: url.to_string(),
            minutes: self.minutes,
        })
    }
}
