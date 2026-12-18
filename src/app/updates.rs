//! Keeping BiFrost up to date. Nothing contacts GitHub until the person says so, either
//! in the one-time question on first start or in Settings > About. With "Check
//! automatically" on, BiFrost asks GitHub once per start whether a newer release is out;
//! with "Install updates automatically" on as well, it downloads that release, checks
//! its signature and checksum (`api::web::update`) and puts it in place
//! (`platform::update`). The new version starts with the next start, or at once with
//! "Restart now". The "Check for updates" button asks once, whatever the switches say,
//! and only offers what it finds unless both are on.

use super::{App, Message, Phase};
use crate::api::ApiError;
use crate::api::github::{self, Release};
use crate::api::update;
use crate::components as ui;
use crate::features::settings::UpdateCheck;
use crate::platform::update::{self as install, InstallError};
use crate::theme::{self, gap, layout, size};
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Task};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Msg {
    /// Look for a newer version, unless this run already knows the answer.
    Check,
    /// "Check for updates" was pressed: look now, even with the automatic check off.
    CheckNow,
    Checked(Result<Option<Release>, ApiError>),
    /// Download and install the newer version that was found.
    Install,
    /// The download was put in place (what to start for it), or why not.
    Installed(Result<PathBuf, String>),
    /// Start the newer version and quit.
    Restart,
    /// The one-time question was answered: `true` turns updates on.
    Answer(bool),
}

/// What this run knows about updates.
#[derive(Default)]
pub(super) struct Updates {
    /// What the check found, as Settings shows it.
    check: UpdateCheck,
    /// The newer release, once found.
    found: Option<Release>,
    /// The new version, once it is in place.
    relaunch: Option<PathBuf>,
}

impl Updates {
    /// Starts a check, unless one is running or a version is being put in place.
    fn start(&mut self) -> Task<Message> {
        if matches!(
            self.check,
            UpdateCheck::Checking | UpdateCheck::Installing { .. } | UpdateCheck::Installed { .. }
        ) {
            return Task::none();
        }
        self.check = UpdateCheck::Checking;
        Task::perform(github::newer_release(), |r| {
            Message::Updates(Msg::Checked(r))
        })
    }

    /// Keeps what a check found. An answer nobody waits for any more, because the
    /// automatic check was switched off meanwhile, is dropped.
    fn checked(&mut self, result: Result<Option<Release>, ApiError>) {
        if self.check != UpdateCheck::Checking {
            return;
        }
        self.check = match result {
            Ok(Some(r)) => {
                let found = UpdateCheck::Available {
                    version: r.version.clone(),
                    url: r.url.clone(),
                };
                self.found = Some(r);
                found
            }
            Ok(None) => UpdateCheck::UpToDate,
            Err(e) => UpdateCheck::Failed(e.friendly()),
        };
    }
}

impl App {
    pub(super) fn updates_update(&mut self, msg: Msg) -> Task<Message> {
        match msg {
            Msg::Check => {
                if !self.settings.check_updates || self.updates.check != UpdateCheck::Off {
                    return Task::none();
                }
                self.updates.start()
            }
            Msg::CheckNow => self.updates.start(),
            Msg::Checked(result) => {
                self.updates.checked(result);
                if self.settings.check_updates && self.settings.install_updates {
                    self.updates_update(Msg::Install)
                } else {
                    Task::none()
                }
            }
            Msg::Install => {
                let Some(release) = self.updates.found.clone() else {
                    return Task::none();
                };
                if !matches!(
                    self.updates.check,
                    UpdateCheck::Available { .. } | UpdateCheck::InstallFailed { .. }
                ) {
                    return Task::none();
                }
                self.updates.check = UpdateCheck::Installing {
                    version: release.version.clone(),
                };
                Task::perform(download_and_install(release), |r| {
                    Message::Updates(Msg::Installed(r))
                })
            }
            Msg::Installed(result) => {
                let Some(release) = &self.updates.found else {
                    return Task::none();
                };
                let version = release.version.clone();
                self.updates.check = match result {
                    Ok(path) => {
                        self.updates.relaunch = Some(path);
                        UpdateCheck::Installed { version }
                    }
                    Err(why) => UpdateCheck::InstallFailed {
                        version,
                        url: release.url.clone(),
                        why,
                    },
                };
                Task::none()
            }
            Msg::Restart => {
                let Some(path) = &self.updates.relaunch else {
                    return Task::none();
                };
                if let Err(e) = install::relaunch(path) {
                    self.toast = Some(format!("Couldn't start the new version: {e}"));
                    return Task::none();
                }
                self.save_places(true);
                self.keep_loaded(true);
                iced::exit()
            }
            Msg::Answer(yes) => {
                self.settings.update_question_seen = true;
                if yes {
                    self.settings.install_updates = true;
                    self.set_check_updates(true)
                } else {
                    self.save_settings();
                    Task::none()
                }
            }
        }
    }

    /// Switches the check on (and checks, or installs what the button already found) or
    /// off (and forgets what it found). A version already put in place stays and starts
    /// with the next start.
    pub(super) fn set_check_updates(&mut self, on: bool) -> Task<Message> {
        self.settings.check_updates = on;
        self.save_settings();
        if on && self.settings.install_updates && self.updates.found.is_some() {
            self.updates_update(Msg::Install)
        } else if on {
            self.updates_update(Msg::Check)
        } else {
            if self.updates.relaunch.is_none() {
                self.updates = Updates::default();
            }
            Task::none()
        }
    }

    /// Switches automatic installing, and installs what was already found when on.
    pub(super) fn set_install_updates(&mut self, on: bool) -> Task<Message> {
        self.settings.install_updates = on;
        self.save_settings();
        if on {
            self.updates_update(Msg::Install)
        } else {
            Task::none()
        }
    }

    /// What Settings shows for updates.
    pub(super) fn update_check(&self) -> UpdateCheck {
        self.updates.check.clone()
    }

    /// Opens a new GitHub issue in the browser with this build's details filled in.
    pub(super) fn report_problem(&mut self) -> Task<Message> {
        let url = github::new_issue_url(std::env::consts::OS, std::env::consts::ARCH);
        self.handle(Message::Nav(super::nav::Msg::Browse(url)))
    }

    /// Whether the one-time question about updates is showing: once signed in, until
    /// it is answered.
    pub(super) fn asks_about_updates(&self) -> bool {
        matches!(self.phase, Phase::Ready) && !self.settings.update_question_seen
    }
}

/// Downloads and checks `release`, then puts it in place, off the window's thread.
async fn download_and_install(release: Release) -> Result<PathBuf, String> {
    let archive = update::download(&release).await.map_err(|e| e.friendly())?;
    tokio::task::spawn_blocking(move || install::install(&archive))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| match e {
            InstallError::NotWritable(_) | InstallError::NotInstalled => {
                format!("{e}. Download it instead.")
            }
            other => other.to_string(),
        })
}

/// The one-time question about staying up to date.
pub(super) fn question<'a>() -> Element<'a, Message> {
    let answer = |yes| Message::Updates(Msg::Answer(yes));
    container(
        column![
            text("Keep BiFrost up to date?")
                .size(size::TITLE)
                .font(theme::SEMIBOLD),
            ui::muted(
                "BiFrost can ask GitHub for a newer version each time it starts, then download it, check it is the one the release signed, and install it for next time. GitHub sees your IP address and nothing else."
            ),
            ui::muted("You can change this any time in Settings > About."),
            row![
                space::horizontal(),
                ui::ghost("Not now", answer(false)),
                ui::primary("Keep me up to date").on_press(answer(true)),
            ]
            .spacing(gap::S)
            .align_y(Alignment::Center),
        ]
        .spacing(gap::M),
    )
    .padding(gap::XL)
    .max_width(layout::DIALOG)
    .style(theme::dialog)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn newer() -> Release {
        Release {
            version: "9.0.0".into(),
            url: "https://x/9.0.0".into(),
            assets: Vec::new(),
        }
    }

    #[test]
    fn a_check_runs_one_at_a_time_and_can_be_repeated() {
        let mut u = Updates::default();
        assert_eq!(u.start().units(), 1);
        assert_eq!(u.check, UpdateCheck::Checking);
        assert_eq!(u.start().units(), 0, "already checking");

        u.checked(Err(ApiError::Other("no".into())));
        assert!(matches!(u.check, UpdateCheck::Failed(_)));
        assert_eq!(u.start().units(), 1, "a failed check can be tried again");
        u.checked(Ok(Some(newer())));
        assert!(matches!(u.check, UpdateCheck::Available { .. }));

        u.check = UpdateCheck::Installed {
            version: "9.0.0".into(),
        };
        assert_eq!(u.start().units(), 0, "it waits for a restart");
    }

    #[test]
    fn an_answer_nobody_waits_for_is_dropped() {
        let mut u = Updates::default();
        u.checked(Ok(Some(newer())));
        assert_eq!(u.check, UpdateCheck::Off);
        assert!(u.found.is_none());
    }
}
