//! What sits beside an account's name: the blue check of a verified account, and
//! the robot of one its owner marked as automated.

use super::icon::{Icon, icon};
use super::tip;
use crate::theme::Tone;
use iced::Element;

/// A verified account's check, or a trusted verifier's rosette when `verifier`, at
/// `px` and with a tooltip saying which.
pub fn verified<'a, M: 'a>(verifier: bool, px: f32) -> Element<'a, M> {
    let (i, label) = if verifier {
        (
            Icon::Verifier,
            "Trusted verifier: can verify other accounts",
        )
    } else {
        (Icon::Verified, "Verified account")
    };
    tip(icon(i, px, Tone::Verified), label)
}

/// The robot beside the name of an account its owner marked as automated, at `px`.
pub fn automated<'a, M: 'a>(px: f32) -> Element<'a, M> {
    tip(
        icon(Icon::Robot, px, Tone::Muted),
        "Automated account: its owner marked it as a bot",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator;

    #[test]
    fn both_checks_draw() {
        for verifier in [false, true] {
            let view: Element<'_, ()> = verified(verifier, 16.0);
            assert!(simulator(view).snapshot(&iced::Theme::Dark).is_ok());
        }
    }

    #[test]
    fn the_robot_draws() {
        let view: Element<'_, ()> = automated(16.0);
        assert!(simulator(view).snapshot(&iced::Theme::Dark).is_ok());
    }
}
