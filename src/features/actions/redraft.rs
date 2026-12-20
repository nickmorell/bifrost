//! "Delete and redraft": the question asked before a post is deleted to be written
//! again.

use super::Msg;
use crate::components as ui;
use crate::model::Redraft;
use crate::theme::{self, gap, layout, size};
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element};

/// Says what is lost, and asks.
pub fn redraft_dialog(post: &Redraft) -> Element<'_, Msg> {
    let mut col = column![
        text("Delete and redraft?")
            .size(size::TITLE)
            .font(theme::SEMIBOLD),
        ui::muted(
            "BiFrost deletes this post, then opens its text for you to change and post again. Its likes, reposts and replies are lost, and don't come back with the new post."
        ),
    ]
    .spacing(gap::M);
    if post.loses_attachment {
        col = col.push(ui::muted(
            "Pictures, video and anything else attached are lost too, so you'll have to add them again.",
        ));
    }
    container(
        col.push(
            row![
                space::horizontal(),
                ui::ghost("Cancel", Msg::CancelRedraft),
                ui::danger("Delete and redraft", Msg::Redraft),
            ]
            .spacing(gap::S)
            .align_y(Alignment::Center),
        ),
    )
    .padding(gap::XL)
    .max_width(layout::DIALOG)
    .style(theme::dialog)
    .into()
}
