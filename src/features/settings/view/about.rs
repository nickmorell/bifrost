//! The About card: which version this is, updates, and reporting a problem on GitHub.

use super::super::message::Msg;
use super::super::props::{Prefs, UpdateCheck};
use super::parts::{switch_row, titled};
use crate::components::{self as ui, ghost};
use crate::theme::{self, gap, size};
use iced::widget::{column, row, text};
use iced::{Alignment, Element, Length};

pub(super) fn card<M: Clone + 'static>(p: &Prefs, lift: fn(Msg) -> M) -> Element<'static, M> {
    let mut col = column![
        column![
            text(format!("BiFrost {}", p.version))
                .size(size::BODY)
                .font(theme::MEDIUM),
            ui::muted("Free and open source, under the Apache 2.0 licence."),
        ]
        .spacing(gap::XS),
        switch_row(
            "Check automatically",
            "When BiFrost starts, it asks GitHub whether a newer version is out. GitHub sees your IP address and nothing else.",
            p.check_updates,
            move |on| lift(Msg::CheckUpdates(on)),
        ),
    ]
    .spacing(gap::L);
    if p.check_updates {
        col = col.push(switch_row(
            "Install updates automatically",
            "Downloads a newer version from GitHub, checks it is the one the release signed, and puts it in place. It starts the next time you open BiFrost.",
            p.install_updates,
            move |on| lift(Msg::InstallUpdates(on)),
        ));
    }
    col.push(status(&p.update, lift))
        .push(
        row![
            titled(
                "Report a problem",
                "Opens the bug form on GitHub in your browser, with your BiFrost version filled in. Nothing is sent until you submit it there.",
            )
            .width(Length::Fill),
            ui::secondary("Report…").on_press(lift(Msg::ReportProblem)),
        ]
        .spacing(gap::L)
        .align_y(Alignment::Center),
    )
    .into()
}

/// What the update check found, under its switches, and the button to look now.
fn status<M: Clone + 'static>(check: &UpdateCheck, lift: fn(Msg) -> M) -> Element<'static, M> {
    let found = |words: String, buttons: Vec<Element<'static, M>>| {
        row![
            text(words)
                .size(size::BODY)
                .font(theme::MEDIUM)
                .width(Length::Fill)
        ]
        .extend(buttons)
        .spacing(gap::L)
        .align_y(Alignment::Center)
        .into()
    };
    let look = |words: String| {
        row![
            ui::muted(words).width(Length::Fill),
            ui::secondary("Check for updates").on_press(lift(Msg::CheckNow)),
        ]
        .spacing(gap::L)
        .align_y(Alignment::Center)
        .into()
    };
    match check {
        UpdateCheck::Off => look(
            "Ask GitHub once, now, whether a newer version is out. It sees your IP address and nothing else.".into(),
        ),
        UpdateCheck::Checking => ui::muted("Checking…").into(),
        UpdateCheck::UpToDate => look("You have the newest version.".into()),
        UpdateCheck::Failed(why) => look(format!("Couldn't check for updates: {why}")),
        UpdateCheck::Available { version, url } => found(
            format!("BiFrost {version} is out."),
            vec![
                ghost("Download", lift(Msg::OpenRelease(url.clone()))).into(),
                ui::secondary("Install")
                    .on_press(lift(Msg::InstallUpdate))
                    .into(),
            ],
        ),
        UpdateCheck::Installing { version } => {
            ui::muted(format!("Downloading BiFrost {version}…")).into()
        }
        UpdateCheck::Installed { version } => found(
            format!("BiFrost {version} is ready. It starts the next time you open BiFrost."),
            vec![
                ui::secondary("Restart now")
                    .on_press(lift(Msg::Restart))
                    .into(),
            ],
        ),
        UpdateCheck::InstallFailed { version, url, why } => found(
            format!("Couldn't install BiFrost {version}: {why}"),
            vec![ghost("Download", lift(Msg::OpenRelease(url.clone()))).into()],
        ),
    }
}
