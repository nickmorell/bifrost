//! The card: one row for each kind, with what is on.

use super::{Msg, NotifyPrefs};
use crate::components::{self as ui, pill, status};
use crate::model::{NotifyKind, NotifyPref};
use crate::theme::{self, gap, size};
use iced::widget::{Column, Row, row, text};
use iced::{Alignment, Element, Length};

fn name(kind: NotifyKind) -> &'static str {
    match kind {
        NotifyKind::Replies => "Replies",
        NotifyKind::Mentions => "Mentions",
        NotifyKind::Quotes => "Quotes",
        NotifyKind::Likes => "Likes",
        NotifyKind::Reposts => "Reposts",
        NotifyKind::Follows => "New followers",
        NotifyKind::LikesOfReposts => "Likes of your reposts",
        NotifyKind::RepostsOfReposts => "Reposts of your reposts",
        NotifyKind::Posts => "Posts by people you picked",
        NotifyKind::Other => "Everything else",
    }
}

impl NotifyPrefs {
    pub fn view(&self) -> Element<'_, Msg> {
        let now = match &self.now {
            None => return status("Loading…"),
            Some(Err(e)) => {
                return row![
                    ui::muted(format!("Couldn't read your notification settings: {e}"))
                        .width(Length::Fill),
                    ui::secondary("Try again").on_press(Msg::Load),
                ]
                .spacing(gap::M)
                .align_y(Alignment::Center)
                .into();
            }
            Some(Ok(now)) => now,
        };
        let mut col = Column::new().spacing(gap::M).push(ui::muted(
            "Saved to your Bluesky account, so the official app follows them too. List is the Notifications screen, which the notices from your system come from. Phone is push notifications from the official app.",
        ));
        for kind in NotifyKind::ALL {
            if let Some(pref) = now.get(kind) {
                col = col.push(setting(kind, pref));
            }
        }
        col.into()
    }
}

/// One kind's name and a pill for each thing that can be on.
fn setting<'a>(kind: NotifyKind, now: NotifyPref) -> Element<'a, Msg> {
    let toggle = |label, on, after| pill(label, on, Msg::Set(kind, after));
    let list = NotifyPref {
        list: !now.list,
        ..now
    };
    let push = NotifyPref {
        push: !now.push,
        ..now
    };
    let mut pills = Row::new().spacing(gap::XS);
    if let Some(only) = now.follows_only {
        let narrowed = NotifyPref {
            follows_only: Some(!only),
            ..now
        };
        pills = pills.push(toggle("Only people I follow", only, narrowed));
    }
    pills = pills
        .push(toggle("List", now.list, list))
        .push(toggle("Phone", now.push, push));
    row![
        text(name(kind))
            .size(size::BODY)
            .font(theme::MEDIUM)
            .width(Length::Fill),
        pills,
    ]
    .spacing(gap::L)
    .align_y(Alignment::Center)
    .into()
}
