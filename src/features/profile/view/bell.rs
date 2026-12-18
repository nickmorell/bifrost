//! The bell on a profile: being notified when the account posts.

use super::{Host, View};
use crate::components::{self as ui, Icon, check_item, icon_toggle, menu, popover};
use crate::features::profile::message::Msg;
use crate::model::{Profile, Subscription};
use iced::Element;

/// What the menu offers.
const CHOICES: [(&str, Subscription); 3] = [
    ("Posts", Subscription::POSTS),
    ("Posts and replies", Subscription::POSTS_AND_REPLIES),
    ("Off", Subscription::OFF),
];

impl<'a, H: Host<M>, M: Clone + 'a> View<'a, H, M> {
    /// The bell, tinted while it is on, and its menu. `None` when the account doesn't
    /// let you be notified and you aren't already.
    pub(super) fn bell(&self, p: &'a Profile) -> Option<Element<'a, M>> {
        let now = p.viewer.subscription();
        let on = now != Subscription::OFF;
        if !on && !p.can_subscribe() {
            return None;
        }
        let open = self.profiles.bell_open;
        let button = ui::tip(
            icon_toggle(Icon::Bell, on, self.msg(Msg::Bell(!open))),
            if on {
                "You're notified when they post"
            } else {
                "Get notified when they post"
            },
        );
        let choices = open.then(|| {
            menu(
                CHOICES
                    .map(|(label, what)| {
                        let pick = Msg::Subscribe(p.did.clone(), what);
                        check_item(label, now == what, self.msg(pick))
                    })
                    .into(),
            )
        });
        Some(popover(button, choices, self.msg(Msg::Bell(false))).into())
    }
}
