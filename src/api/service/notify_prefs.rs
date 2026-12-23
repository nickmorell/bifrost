//! The calls behind Bluesky's notification settings.

use crate::api::{ApiError, Client};
use crate::model::{NotifyKind, NotifyPref, NotifyPrefs};

/// Reading and changing your notification settings on Bluesky.
pub trait NotifyPrefsApi: Clone + Send + Sync + 'static {
    fn notify_prefs(&self) -> impl Future<Output = Result<NotifyPrefs, ApiError>> + Send;
    /// Changes several kinds in one call.
    fn set_notify_prefs(
        &self,
        changes: Vec<(NotifyKind, NotifyPref)>,
    ) -> impl Future<Output = Result<(), ApiError>> + Send;
}

impl NotifyPrefsApi for Client {
    fn notify_prefs(&self) -> impl Future<Output = Result<NotifyPrefs, ApiError>> + Send {
        Client::notify_prefs(self)
    }
    fn set_notify_prefs(
        &self,
        changes: Vec<(NotifyKind, NotifyPref)>,
    ) -> impl Future<Output = Result<(), ApiError>> + Send {
        Client::set_notify_prefs(self, changes)
    }
}
