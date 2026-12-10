//! A chat message's menu, and replying to one message: the line above the message
//! field while you write, and the quoted line at the top of a reply.

use super::{Host, View};
use crate::components::{self as ui, Icon, icon};
use crate::features::chat::Msg;
use crate::features::chat::state::REACTIONS;
use crate::model::{ChatMessage, Convo};
use crate::theme::{self, Tone, gap, icon_size, size};
use iced::widget::{Row, button, column, container, row, text};
use iced::{Alignment, Element, Length};

/// The start of a message, cut to one short line.
fn snippet(m: &ChatMessage) -> String {
    let p = m.preview();
    match p.char_indices().nth(80) {
        Some((i, _)) => format!("{}…", &p[..i]),
        None => p,
    }
}

impl<'a, H: Host<M>, M: Clone + 'a> View<'a, H, M> {
    /// Who sent `m`: "you", or their name as the chat knows it.
    fn sender_name(&self, m: &ChatMessage, convo: Option<&'a Convo>) -> String {
        if m.sender.did == *self.me {
            return "you".into();
        }
        convo
            .and_then(|c| c.members.iter().find(|a| a.did == m.sender.did))
            .map_or_else(|| "someone".into(), |a| a.name().to_string())
    }

    /// The quoted line at the top of a reply: who it answers and what they said.
    pub(super) fn replied(&self, parent: &ChatMessage, convo: Option<&'a Convo>) -> Element<'a, M> {
        let what = if parent.is_deleted() {
            "Message deleted".to_string()
        } else {
            snippet(parent)
        };
        container(
            column![
                ui::faint(format!("Replying to {}", self.sender_name(parent, convo)))
                    .size(size::CAPTION),
                ui::muted(what).size(size::SMALL),
            ]
            .spacing(gap::XXS),
        )
        .padding([gap::XS, gap::S])
        .width(Length::Fill)
        .style(theme::raised)
        .into()
    }

    /// The line above the message field while you reply: who to, what they said, and
    /// a button to stop replying.
    pub(super) fn replying_bar(
        &self,
        convo_id: &'a str,
        m: &ChatMessage,
        convo: Option<&'a Convo>,
    ) -> Element<'a, M> {
        row![
            icon(Icon::Reply, icon_size::S, Tone::Faint),
            column![
                ui::faint(format!("Replying to {}", self.sender_name(m, convo)))
                    .size(size::CAPTION),
                ui::muted(snippet(m)).size(size::SMALL),
            ]
            .spacing(gap::XXS)
            .width(Length::Fill),
            ui::tip(
                button(icon(Icon::Close, icon_size::S, Tone::Faint))
                    .padding(gap::XS)
                    .style(theme::ghost)
                    .on_press(self.msg(Msg::Reply(convo_id.into(), None))),
                "Stop replying",
            ),
        ]
        .spacing(gap::S)
        .align_y(Alignment::Center)
        .into()
    }

    /// A message's menu: quick reactions, Reply, Copy text and Delete for you.
    pub(super) fn menu(&self, convo_id: &'a str, m: &'a ChatMessage) -> Element<'a, M> {
        let mut emoji = Row::new().spacing(gap::XXS);
        for value in REACTIONS {
            let by_me = m
                .reactions
                .iter()
                .any(|r| r.value == value && r.sender.did == *self.me);
            emoji = emoji.push(
                button(text(value).size(size::EMOJI + 4.0))
                    .padding([gap::XS, gap::S - 2.0])
                    .style(theme::pill(by_me))
                    .on_press(self.msg(Msg::React(
                        convo_id.into(),
                        m.id.clone(),
                        value.into(),
                        !by_me,
                    ))),
            );
        }
        let item = |i: Icon, label: &'a str, tint: Tone, msg: M| {
            button(
                row![
                    icon(i, icon_size::SM, tint),
                    text(label).size(size::SMALL).style(theme::tone(tint))
                ]
                .spacing(gap::S)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([gap::S, gap::M - 2.0])
            .style(theme::row_button)
            .on_press(msg)
        };
        container(
            column![
                container(emoji).padding(gap::XS),
                item(
                    Icon::Reply,
                    "Reply",
                    Tone::Text,
                    self.msg(Msg::Reply(convo_id.into(), Some(m.id.clone())))
                ),
                item(
                    Icon::Copy,
                    "Copy text",
                    Tone::Text,
                    self.msg(Msg::CopyText(m.body.text.clone()))
                ),
                item(
                    Icon::Trash,
                    "Delete for you",
                    Tone::Danger,
                    self.msg(Msg::Delete(convo_id.into(), m.id.clone()))
                ),
            ]
            .spacing(gap::XXS)
            .width(250),
        )
        .padding(gap::XS)
        .style(theme::overlay)
        .into()
    }
}
