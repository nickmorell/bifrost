//! Find your people against a fake Bluesky.

use super::*;
use iced_test::simulator;

#[derive(Clone)]
struct Fake;

impl OnboardingApi for Fake {
    async fn suggested_packs(&self, _: Vec<String>) -> Result<Vec<StarterPackBasic>, ApiError> {
        Ok(Vec::new())
    }
}

fn pack(name: &str) -> StarterPackBasic {
    serde_json::from_value(serde_json::json!({
        "uri": format!("at://did:plc:a/app.bsky.graph.starterpack/{name}"),
        "record": {"name": name, "list": "at://l", "createdAt": "2024-01-01T00:00:00Z"},
        "creator": {"did": "did:plc:a", "handle": "a.test"},
        "listItemCount": 12
    }))
    .unwrap()
}

fn picked(topics: &[&str]) -> FindPeople {
    let mut f = FindPeople::default();
    let _ = f.update(Msg::Open(Vec::new()), &Fake);
    for t in topics {
        let _ = f.update(Msg::Pick((*t).into()), &Fake);
    }
    f
}

fn asked(topics: &[&str]) -> Vec<String> {
    topics.iter().map(|t| (*t).to_string()).collect()
}

#[test]
fn only_new_accounts_are_offered_it() {
    assert!(due(0, &[]));
    assert!(due(9, &[]));
    assert!(!due(10, &[]), "already follows enough people");
    assert!(!due(0, &asked(&["art"])), "picked topics in another app");
}

#[test]
fn picked_topics_are_saved_once_and_packs_asked_for() {
    let mut f = picked(&[]);
    assert!(
        f.update(Msg::Next, &Fake).events.is_empty(),
        "nothing picked"
    );

    let mut f = picked(&["music", "art", "dev"]);
    let _ = f.update(Msg::Pick("dev".into()), &Fake);
    let out = f.update(Msg::Next, &Fake);
    assert!(matches!(&out.events[..], [Event::SaveInterests(t)] if *t == asked(&["art", "music"])));
    assert!(matches!(f.packs, Packs::Loading));

    // Unchanged topics are not saved again.
    let _ = f.update(Msg::Change, &Fake);
    assert!(f.update(Msg::Next, &Fake).events.is_empty());
}

#[test]
fn opening_with_saved_topics_starts_with_them_picked() {
    let mut f = FindPeople::default();
    let _ = f.update(Msg::Open(asked(&["art"])), &Fake);
    assert!(f.picked.contains("art"));
    assert!(f.update(Msg::Next, &Fake).events.is_empty());
}

#[test]
fn suggestions_show_as_cards_that_open_the_pack() {
    let mut f = picked(&["art"]);
    let _ = f.update(Msg::Next, &Fake);
    let _ = f.update(
        Msg::Loaded(asked(&["art"]), Ok(vec![pack("Artists")])),
        &Fake,
    );
    let mut ui = simulator(f.view());
    ui.click("Artists").unwrap();
    let msgs: Vec<Msg> = ui.into_messages().collect();
    let Some(Msg::OpenPack(uri)) = msgs.last().cloned() else {
        panic!("{msgs:?}")
    };
    assert!(matches!(
        f.update(Msg::OpenPack(uri), &Fake).events[..],
        [Event::OpenPack(_)]
    ));
}

#[test]
fn a_failure_or_no_packs_points_to_search() {
    let mut f = picked(&["art"]);
    let _ = f.update(Msg::Next, &Fake);
    let out = f.update(
        Msg::Loaded(asked(&["art"]), Err(ApiError::Other("gone".into()))),
        &Fake,
    );
    assert!(matches!(out.events[..], [Event::ErrorShown(_)]));
    let mut ui = simulator(f.view());
    ui.click("Open Search").unwrap();
    assert!(matches!(ui.into_messages().last(), Some(Msg::Search)));
}

#[test]
fn an_answer_for_old_topics_is_dropped() {
    let mut f = picked(&["art"]);
    let _ = f.update(Msg::Next, &Fake);
    let _ = f.update(Msg::Change, &Fake);
    let _ = f.update(Msg::Pick("news".into()), &Fake);
    let _ = f.update(Msg::Next, &Fake);
    let _ = f.update(Msg::Loaded(asked(&["art"]), Ok(vec![pack("Old")])), &Fake);
    assert!(matches!(f.packs, Packs::Loading));
}

#[test]
fn skip_leaves_the_screen() {
    let mut f = picked(&[]);
    let mut ui = simulator(f.view());
    assert!(ui.find("What are you into?").is_ok());
    ui.click("Skip").unwrap();
    let msg = ui.into_messages().last();
    let Some(msg) = msg else { panic!("no message") };
    assert!(matches!(f.update(msg, &Fake).events[..], [Event::Close]));
}
