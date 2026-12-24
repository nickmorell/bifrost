//! What the Settings screen sends and asks for.

use crate::model::AlertKind;

/// A message from the Settings screen.
#[derive(Debug, Clone)]
pub enum Msg {
    /// A zoom step was picked.
    Zoom(f32),
    /// A colour scheme was picked, as an index into [`super::Prefs::appearances`].
    Appearance(usize),
    /// "Proportional post text" was switched.
    SansReading(bool),
    /// "Hide like and repost counts" was switched.
    HideCounts(bool),
    /// "Reduce motion" was switched.
    ReduceMotion(bool),
    /// Columns on Home were switched.
    Deck(bool),
    /// A language was picked for new posts.
    PostLang(String),
    /// An integration was switched, by its id.
    Integration(&'static str, bool),
    /// An OS notification kind was switched.
    Alert(AlertKind, bool),
    /// "Show message text" was switched.
    MessageText(bool),
    /// "Keep running in the tray" was switched.
    CloseToTray(bool),
    /// "Remind me about alt text" was switched.
    AltReminder(bool),
    /// "Hide images without alt text" was switched.
    HideUndescribed(bool),
    /// "Data saver" was switched.
    DataSaver(bool),
    /// The Moderation row was pressed.
    Moderation,
    /// The Find your people row was pressed.
    FindPeople,
    /// "Check automatically" was switched.
    CheckUpdates(bool),
    /// "Check for updates" was pressed.
    CheckNow,
    /// "Install updates automatically" was switched.
    InstallUpdates(bool),
    /// "Install" was pressed for a newer version.
    InstallUpdate,
    /// "Restart" was pressed once a newer version is in place.
    Restart,
    /// "Report a problem" was pressed.
    ReportProblem,
    /// The download link of a newer version was pressed, with its release page.
    OpenRelease(String),
    /// The speakers and headphones on this computer were found.
    Speakers(Vec<super::Speaker>),
    /// A device to play sound through was picked, by id; `None` is the system's default.
    Speaker(Option<String>),
    /// "Remove…" was pressed, which asks first.
    RemoveAll,
    /// The confirmation was answered: `true` removes everything.
    ConfirmRemoveAll(bool),
}

/// What the shell has to do for the Settings screen.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Save this zoom level.
    Zoom(f32),
    /// Save this colour scheme, by its index in [`super::Prefs::appearances`].
    Appearance(usize),
    /// Save the proportional-post-text preference.
    SansReading(bool),
    /// Save whether posts hide their like and repost counts.
    HideCounts(bool),
    /// Save the reduce-motion preference.
    ReduceMotion(bool),
    /// Turn columns on Home on or off.
    Deck(bool),
    /// Save the language new posts are tagged with.
    PostLang(String),
    /// Turn an integration on or off.
    Integration(&'static str, bool),
    /// Save whether this kind pops up as an OS notification.
    Alert(AlertKind, bool),
    /// Save whether direct message notices show the message.
    MessageText(bool),
    /// Save whether closing the window keeps BiFrost in the tray.
    CloseToTray(bool),
    AltReminder(bool),
    /// Save whether pictures without alt text are covered.
    HideUndescribed(bool),
    DataSaver(bool),
    /// Open the Moderation screen.
    Moderation,
    /// Open Find your people.
    FindPeople,
    /// Save whether BiFrost looks for a newer version, and look now when it does.
    CheckUpdates(bool),
    /// Look for a newer version once, now.
    CheckNow,
    /// Save whether a newer version is installed without asking, and install the one
    /// already found when it is.
    InstallUpdates(bool),
    /// Download and install the newer version that was found.
    InstallUpdate,
    /// Start the newer version and quit this one.
    Restart,
    /// Open a new GitHub issue in the browser, with this build's details filled in.
    ReportProblem,
    /// Open this page in the browser.
    Browse(String),
    /// Sign out everywhere and delete what BiFrost keeps on this computer.
    Wipe,
    /// Play sound through this device from now on, and save it.
    Speaker(Option<String>),
}
