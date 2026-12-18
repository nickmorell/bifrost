//! The bell on a profile.

use super::*;
use crate::model::Subscription;

fn ann(viewer: serde_json::Value) -> Profiles {
    let mut p = Profiles::default();
    let mut who = profile(ANN, viewer);
    who.associated = serde_json::from_value(
        json!({"activitySubscription": {"allowSubscriptions": "followers"}}),
    )
    .unwrap();
    loaded(&mut p, ANN, who);
    p
}

#[test]
fn the_bell_menu_picks_what_to_be_notified_about() {
    let mut p = ann(json!({"following": "at://me/app.bsky.graph.follow/1"}));
    assert!(
        simulator(screen(&p, ANN, Tab::Posts))
            .find("Posts and replies")
            .is_err(),
        "closed to begin with"
    );

    let _ = run(&mut p, Msg::Bell(true));
    let mut ui = simulator(screen(&p, ANN, Tab::Posts));
    ui.click("Posts and replies").unwrap();
    let sent: Vec<Msg> = ui.into_messages().collect();
    assert!(matches!(
        &sent[..],
        [Msg::Subscribe(d, Subscription::POSTS_AND_REPLIES)] if d.as_str() == ANN
    ));
    let ev = events(&mut p, sent[0].clone());
    assert!(matches!(&ev[..], [Event::Subscribe(..)]));
    assert!(!p.bell_open, "picking closes the menu");
}

#[test]
fn the_bell_needs_you_to_follow_them_unless_it_is_already_on() {
    let offered = |viewer| {
        let mut p = ann(viewer);
        let _ = run(&mut p, Msg::Bell(true));
        simulator(screen(&p, ANN, Tab::Posts))
            .find("Posts and replies")
            .is_ok()
    };
    assert!(!offered(json!({})));
    assert!(offered(
        json!({"activitySubscription": {"post": true, "reply": false}})
    ));
}
