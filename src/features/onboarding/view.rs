//! The Find your people screen: topics to pick, then the suggested starter packs.

use super::{FindPeople, Msg, Packs, TOPICS};
use crate::components::{self as ui, pill, status};
use crate::features::pack_card;
use crate::theme::{self, gap, size};
use iced::widget::{Column, Row, row, space, text};
use iced::{Alignment, Element, Length};

impl FindPeople {
    pub fn view(&self) -> Element<'_, Msg> {
        let col = Column::new().spacing(gap::L).padding([gap::S, gap::XL]);
        match &self.packs {
            Packs::Picking => self.topics(col),
            Packs::Loading => col.push(status("Looking for starter packs…")).into(),
            Packs::Ready(packs) => results(col, packs),
        }
    }

    fn topics<'a>(&'a self, col: Column<'a, Msg>) -> Element<'a, Msg> {
        let mut chips = Row::new().spacing(gap::S);
        for (id, name) in TOPICS {
            chips = chips.push(pill(name, self.picked.contains(id), Msg::Pick(id.into())));
        }
        let next = ui::primary("Show starter packs")
            .on_press_maybe((!self.picked.is_empty()).then_some(Msg::Next));
        col.push(text("What are you into?").size(size::TITLE).font(theme::SEMIBOLD))
            .push(ui::muted(
                "Pick a few topics and BiFrost will suggest starter packs: ready-made groups of people to follow, so Home has posts from day one. Your picks are saved to your Bluesky account, so other apps can use them too.",
            ))
            .push(chips.wrap().vertical_spacing(gap::S))
            .push(
                row![
                    next,
                    space::horizontal(),
                    ui::ghost("Skip", Msg::Close)
                ]
                .align_y(Alignment::Center),
            )
            .into()
    }
}

fn results<'a>(
    col: Column<'a, Msg>,
    packs: &'a [crate::model::StarterPackBasic],
) -> Element<'a, Msg> {
    let mut col = col.push(
        row![
            text("Starter packs for you")
                .size(size::TITLE)
                .font(theme::SEMIBOLD)
                .width(Length::Fill),
            ui::ghost("Change topics", Msg::Change),
        ]
        .align_y(Alignment::Center),
    );
    if packs.is_empty() {
        return col
            .push(ui::muted(
                "Bluesky has no starter packs to suggest right now. You can still find people and topics in Search.",
            ))
            .push(
                row![
                    ui::primary("Open Search").on_press(Msg::Search),
                    ui::ghost("Done", Msg::Close),
                ]
                .spacing(gap::S),
            )
            .into();
    }
    col = col.push(ui::muted(
        "Open one to see who is in it, and follow them all at once.",
    ));
    let mut cards = Column::new().spacing(gap::XXS);
    for p in packs {
        cards = cards.push(pack_card(p, Msg::OpenPack(p.uri.clone())));
    }
    col.push(cards)
        .push(row![
            space::horizontal(),
            ui::primary("Done").on_press(Msg::Close)
        ])
        .into()
}
