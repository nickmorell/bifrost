//! The preferences the Settings screen draws, as the shell hands them over.

use crate::model::Alerts;

/// One integration, as a row in Settings.
#[derive(Debug, Clone)]
pub struct Service {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub on: bool,
}

/// A snapshot of the preferences shown in Settings. The shell builds it from
/// `crate::storage::settings` and applies the screen's events back onto it.
#[derive(Debug, Clone)]
pub struct Prefs {
    /// The chosen colour scheme, as an index into `appearances`.
    pub appearance: usize,
    /// The colour schemes to choose from, in order.
    pub appearances: Vec<&'static str>,
    pub zoom: f32,
    /// The zoom steps to choose from, in order.
    pub zooms: &'static [f32],
    pub sans_reading: bool,
    pub hide_counts: bool,
    pub reduce_motion: bool,
    pub alt_reminder: bool,
    pub hide_undescribed: bool,
    pub data_saver: bool,
    /// Columns on Home.
    pub deck: bool,
    /// The language new posts are tagged with.
    pub post_lang: String,
    /// How many muted words there are, for the Moderation row.
    pub muted_words: usize,
    /// Services whose links show as players or GIFs.
    pub media: Vec<Service>,
    /// Services with screens of their own.
    pub services: Vec<Service>,
    /// Which kinds of activity pop up as OS notifications.
    pub alerts: Alerts,
    /// Whether closing the window keeps BiFrost in the tray, or `None` where this
    /// system has no tray.
    pub close_to_tray: Option<bool>,
    /// This build's version.
    pub version: &'static str,
    /// What the update check found.
    pub update: UpdateCheck,
    /// Whether BiFrost looks for a newer version each time it starts.
    pub check_updates: bool,
    /// Whether a newer version is installed without asking.
    pub install_updates: bool,
    /// The id of the device sound plays through, or `None` for the system's default.
    pub speaker: Option<String>,
}

/// A device sound can play through, as Settings lists it. `id` is `None` for the
/// system's default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaker {
    pub id: Option<String>,
    pub name: String,
}

impl std::fmt::Display for Speaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// The check for a newer BiFrost, as Settings shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateCheck {
    /// Nothing was looked for yet.
    #[default]
    Off,
    Checking,
    UpToDate,
    /// A newer version is out; `url` is its release page.
    Available {
        version: String,
        url: String,
    },
    /// The check didn't get an answer, in words for people.
    Failed(String),
    /// A newer version is being downloaded and put in place.
    Installing {
        version: String,
    },
    /// A newer version is in place and starts with the next start.
    Installed {
        version: String,
    },
    /// A newer version couldn't be installed, in words for people; `url` is its
    /// release page, to download it by hand.
    InstallFailed {
        version: String,
        url: String,
        why: String,
    },
}
