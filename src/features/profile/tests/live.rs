//! "Go live" and "End live" on your own profile.

use super::*;

fn live(p: &mut Profiles, m: LiveMsg) -> features::Update<Msg, Event> {
    run(p, Msg::Live(m))
}

#[test]
fn going_live_needs_a_stream_link_and_waits_for_bluesky() {
    let mut p = Profiles::default();
    let _ = live(&mut p, LiveMsg::Open);
    let _ = live(&mut p, LiveMsg::Url("https://example.com/me".into()));
    assert_eq!(live(&mut p, LiveMsg::Start).task.units(), 0);
    assert!(
        p.go_live.as_ref().and_then(|f| f.error.as_ref()).is_some(),
        "a link that isn't a stream is refused"
    );

    let _ = live(&mut p, LiveMsg::Url("https://www.twitch.tv/me".into()));
    let _ = live(&mut p, LiveMsg::Minutes(120));
    assert_eq!(live(&mut p, LiveMsg::Start).task.units(), 1);
    assert_eq!(
        live(&mut p, LiveMsg::Start).task.units(),
        0,
        "pressed twice, it goes live once"
    );

    let done = live(&mut p, LiveMsg::Done(Ok(true))).events;
    assert!(matches!(done[..], [Event::LiveSet(true)]));
    assert!(p.go_live.is_none());
}

#[test]
fn a_refused_go_live_keeps_the_form_with_why() {
    let mut p = Profiles::default();
    let _ = live(&mut p, LiveMsg::Open);
    let _ = live(&mut p, LiveMsg::Url("https://stream.place/me".into()));
    let _ = live(&mut p, LiveMsg::Start);
    let out = live(&mut p, LiveMsg::Done(Err(ApiError::Other("no".into()))));
    assert!(matches!(out.events[..], [Event::Failed(_)]));
    let form = p.go_live.as_ref().unwrap();
    assert!(!form.saving && form.error.is_some());
}

#[test]
fn your_profile_offers_go_live_or_end_live() {
    let mut p = Profiles::default();
    loaded(&mut p, ME, profile(ME, json!({})));
    let mut ui = simulator(screen(&p, ME, Tab::Posts));
    ui.click("Go live").unwrap();
    assert!(matches!(
        &ui.into_messages().collect::<Vec<_>>()[..],
        [Msg::Live(LiveMsg::Open)]
    ));

    let _ = live(&mut p, LiveMsg::Open);
    let mut ui = simulator(screen(&p, ME, Tab::Posts));
    assert!(ui.find("1 hour").is_ok() && ui.find("Cancel").is_ok());

    let mut me = profile(ME, json!({}));
    me.status = serde_json::from_value(json!({
        "status": "app.bsky.actor.status#live",
        "embed": {"external": {"uri": "https://twitch.tv/me", "title": ""}},
        "expiresAt": "2999-01-01T00:00:00Z",
    }))
    .ok();
    let mut p = Profiles::default();
    loaded(&mut p, ME, me);
    let mut ui = simulator(screen(&p, ME, Tab::Posts));
    ui.click("End live").unwrap();
    assert!(matches!(
        &ui.into_messages().collect::<Vec<_>>()[..],
        [Msg::Live(LiveMsg::End)]
    ));
}

#[test]
fn someone_elses_profile_has_no_go_live() {
    let mut p = Profiles::default();
    loaded(&mut p, ANN, profile(ANN, json!({})));
    let mut ui = simulator(screen(&p, ANN, Tab::Posts));
    assert!(ui.find("Go live").is_err());
}
