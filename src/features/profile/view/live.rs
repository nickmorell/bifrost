//! The "Go live" form under your own profile's buttons.

use super::{Host, View};
use crate::components::{self as ui, ghost, pill};
use crate::features::profile::live::{Form, LENGTHS, LiveMsg};
use crate::features::profile::message::Msg;
use crate::theme::{self, gap, size};
use iced::widget::{Row, column, container, row, text};
use iced::{Alignment, Element};

impl<'a, H: Host<M>, M: Clone + 'a> View<'a, H, M> {
    /// The link to your stream, how long to show you as live, and the buttons.
    pub(super) fn live_form(&self, f: &'a Form) -> Element<'a, M> {
        let lift = self.lift;
        let live = move |m: LiveMsg| lift(Msg::Live(m));
        let mut lengths = Row::new().spacing(gap::XS);
        for (minutes, label) in LENGTHS {
            lengths = lengths.push(pill(
                label,
                f.minutes == minutes,
                live(LiveMsg::Minutes(minutes)),
            ));
        }
        let mut form = column![
            text("Go live").size(size::BODY).font(theme::SEMIBOLD),
            ui::muted(
                "People see a red ring on your picture that opens your stream, until the time runs out."
            ),
            ui::field("https://twitch.tv/you", &f.url)
                .on_input(move |u| live(LiveMsg::Url(u)))
                .on_submit(live(LiveMsg::Start)),
            lengths.wrap().vertical_spacing(gap::XS),
        ]
        .spacing(gap::M);
        if let Some(why) = &f.error {
            form = form.push(text(why).size(size::SMALL).style(theme::danger_text));
        }
        form = form.push(
            row![
                ui::primary(if f.saving { "Going live…" } else { "Go live" })
                    .on_press_maybe((!f.saving).then(|| live(LiveMsg::Start))),
                ghost("Cancel", live(LiveMsg::Cancel)),
            ]
            .spacing(gap::S)
            .align_y(Alignment::Center),
        );
        container(form).padding(gap::L).style(theme::raised).into()
    }
}
