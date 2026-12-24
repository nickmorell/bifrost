//! Muting: for a while, only reposts, exceptions to a muted list, and threads for a day.

use super::*;
use crate::model::{Mute, MuteFor, TimedMute};
use iced_test::simulator;

fn ann() -> Did {
    Did::from("did:plc:ann")
}

/// Presses `label` in the mute menu for the account in `c`.
fn press(c: &Cache, label: &str) -> Msg {
    let did = ann();
    let mut ui = simulator(mute_menu(&did, &c.actor, Some(&c.kept)));
    ui.click(label).unwrap();
    ui.into_messages().next().unwrap()
}

/// Sends `msg`, then answers the mute it starts as Bluesky would.
fn answered(a: &mut Actions, c: &mut Cache, msg: Msg, answer: Result<(), ApiError>) -> Vec<Event> {
    let out = a.update(msg, c, &Fake { answer });
    for e in &out.events {
        c.apply(e);
    }
    let mut events = Vec::new();
    for msg in results(out.task) {
        events.extend(run(a, c, msg).1);
    }
    events
}

/// What a task answers, waiting for it to finish.
fn results(task: iced::Task<Msg>) -> Vec<Msg> {
    use iced::futures::StreamExt;
    let Some(stream) = iced_test::runtime::task::into_stream(task) else {
        return Vec::new();
    };
    iced::futures::executor::block_on(stream.collect::<Vec<_>>())
        .into_iter()
        .filter_map(|a| match a {
            iced_test::runtime::Action::Output(m) => Some(m),
            _ => None,
        })
        .collect()
}

#[test]
fn a_timed_mute_ends_and_hides_reposts_again_if_it_did_before() {
    let (mut a, mut c) = (Actions::default(), cache());
    c.actor.muted_only_reposts = true;
    let day = press(&c, "Mute for a day");
    answered(&mut a, &mut c, day, Ok(()));
    assert!(c.actor.muted && !c.actor.muted_only_reposts);
    let until = c.kept.until(&ann()).expect("its end is remembered");

    let early = Msg::EndMutes(until - MuteFor::Hour.length());
    assert!(answered(&mut a, &mut c, early, Ok(())).is_empty());
    assert!(c.actor.muted);

    // Offline when the time is up: still muted, said to nobody, and tried again.
    let offline = Err(ApiError::Other("offline".into()));
    let events = answered(&mut a, &mut c, Msg::EndMutes(until), offline);
    assert!(!events.iter().any(|e| matches!(e, Event::Failed(..))));
    assert!(c.actor.muted && c.kept.any_timed());

    answered(&mut a, &mut c, Msg::EndMutes(until), Ok(()));
    assert!(!c.actor.muted && c.actor.muted_only_reposts);
    assert!(!c.kept.any_timed());
}

#[test]
fn unmuting_by_hand_forgets_the_end_and_a_refusal_puts_the_mute_back() {
    let (mut a, mut c) = (Actions::default(), cache());
    c.actor.muted = true;
    c.kept.set_end(
        &ann(),
        Some(TimedMute {
            until: chrono::Utc::now(),
            then_reposts: false,
        }),
    );
    let unmute = press(&c, "Unmute");
    let refused = Err(ApiError::Other("no".into()));
    let events = answered(&mut a, &mut c, unmute.clone(), refused);
    assert!(matches!(events.last(), Some(Event::Failed("unmute", _))));
    assert!(c.actor.muted && c.kept.any_timed());

    answered(&mut a, &mut c, unmute, Ok(()));
    assert!(!c.actor.muted && !c.kept.any_timed());
}

#[test]
fn hiding_reposts_leaves_their_posts_and_turns_off_again() {
    let (mut a, mut c) = (Actions::default(), cache());
    let hide = press(&c, "Hide their reposts");
    let events = answered(&mut a, &mut c, hide, Ok(()));
    assert!(events.iter().any(|e| matches!(e, Event::DropReposts(_))));
    assert!(c.actor.muted_only_reposts && !c.actor.muted);
    assert!(matches!(
        press(&c, "Hide their reposts"),
        Msg::Mute(_, Mute::Off)
    ));
}

#[test]
fn someone_a_list_mutes_can_be_shown_anyway() {
    let mut c = cache();
    c.actor = serde_json::from_value(json!({
        "muted": true,
        "mutedByList": {"uri": "at://did:plc:bob/app.bsky.graph.list/1", "name": "Spoilers"},
    }))
    .unwrap();
    let mut ui = simulator(mute_menu(&ann(), &c.actor, Some(&c.kept)));
    assert!(ui.find("Muted by the list \"Spoilers\"").is_ok());
    assert!(ui.find("Unmute").is_err(), "Bluesky can't unmute just them");
    drop(ui);
    assert!(matches!(press(&c, "Open the list"), Msg::OpenList(_)));

    let show = press(&c, "Show them anyway");
    let _ = run(&mut Actions::default(), &mut c, show);
    assert!(c.kept.shows(&ann()));
    let hide = press(&c, "Show them anyway");
    let _ = run(&mut Actions::default(), &mut c, hide);
    assert!(!c.kept.shows(&ann()));
}

#[test]
fn quiet_replies_last_a_day_and_end_on_their_own() {
    let (mut a, mut c) = (Actions::default(), cache());
    answered(&mut a, &mut c, Msg::QuietThread(uri()), Ok(()));
    assert!(c.post.viewer.thread_muted);
    let until = c.kept.thread_until(&uri()).expect("its end is remembered");
    let day = chrono::Duration::days(1);
    assert!((until - chrono::Utc::now() - day).num_minutes().abs() <= 1);

    let early = Msg::EndMutes(until - MuteFor::Hour.length());
    assert!(answered(&mut a, &mut c, early, Ok(())).is_empty());

    // Offline when the day is up: still muted, said to nobody, and tried again.
    let events = answered(
        &mut a,
        &mut c,
        Msg::EndMutes(until),
        Err(ApiError::Other("offline".into())),
    );
    assert!(events.is_empty());
    assert!(c.post.viewer.thread_muted);
    answered(&mut a, &mut c, Msg::EndMutes(until), Ok(()));
    assert!(!c.post.viewer.thread_muted);
    assert!(!c.kept.any_timed(), "nothing left to end");
}

#[test]
fn quiet_replies_refused_are_taken_back_and_unmuting_by_hand_forgets_the_day() {
    let (mut a, mut c) = (Actions::default(), cache());
    let events = answered(
        &mut a,
        &mut c,
        Msg::QuietThread(uri()),
        Err(ApiError::Other("no".into())),
    );
    assert!(!c.post.viewer.thread_muted);
    assert!(events.iter().any(|e| matches!(e, Event::Failed(..))));
    assert!(!c.kept.any_timed());

    answered(&mut a, &mut c, Msg::QuietThread(uri()), Ok(()));
    let _ = run(&mut a, &mut c, Msg::MuteThread(uri(), Toggle::Off));
    assert!(c.kept.thread_until(&uri()).is_none());
}
