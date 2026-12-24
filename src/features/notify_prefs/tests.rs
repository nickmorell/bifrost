//! Bluesky's notification settings against a fake Bluesky.

use super::*;
use iced_test::simulator;
use serde_json::json;

#[derive(Clone)]
struct Fake;

impl NotifyPrefsApi for Fake {
    async fn notify_prefs(&self) -> Result<Saved, ApiError> {
        Ok(Saved::default())
    }
    async fn set_notify_prefs(&self, _: Vec<(NotifyKind, NotifyPref)>) -> Result<(), ApiError> {
        Ok(())
    }
}

fn loaded() -> NotifyPrefs {
    let mut p = NotifyPrefs::default();
    let saved = Saved::from_json(&json!({
        "like": {"include": "all", "list": true, "push": true}
    }));
    let _ = p.update(Msg::Loaded(Ok(saved)), None, &Fake);
    p
}

#[test]
fn pressing_a_pill_changes_only_that_and_a_refusal_reads_them_again() {
    let mut p = loaded();
    let mut ui = simulator(p.view(false));
    ui.click("Only people I follow").unwrap();
    let sent: Vec<Msg> = ui.into_messages().collect();
    let want = NotifyPref {
        list: true,
        push: true,
        follows_only: Some(true),
    };
    assert!(matches!(&sent[..], [Msg::Set(NotifyKind::Likes, p)] if *p == want));

    assert_eq!(p.update(sent[0].clone(), None, &Fake).task.units(), 1);
    assert!(matches!(&p.now, Some(Ok(now)) if now.get(NotifyKind::Likes) == Some(want)));

    let out = p.update(Msg::Done(Err(ApiError::Other("no".into()))), None, &Fake);
    assert_eq!(out.task.units(), 1, "read again");
    assert!(matches!(out.events[..], [Event::Failed(_)]));
}

#[test]
fn nothing_changes_before_the_settings_are_read_and_failing_offers_to_retry() {
    let mut p = NotifyPrefs::default();
    let pref = NotifyPref {
        list: true,
        push: true,
        follows_only: None,
    };
    let set = Msg::Set(NotifyKind::Posts, pref);
    assert_eq!(p.update(set, None, &Fake).task.units(), 0);

    let _ = p.update(
        Msg::Loaded(Err(ApiError::Other("offline".into()))),
        None,
        &Fake,
    );
    let mut ui = simulator(p.view(false));
    ui.click("Try again").unwrap();
    assert!(matches!(
        ui.into_messages().collect::<Vec<_>>()[..],
        [Msg::Load]
    ));
}

fn pref(p: &NotifyPrefs, kind: NotifyKind) -> Option<NotifyPref> {
    match &p.now {
        Some(Ok(now)) => now.get(kind),
        _ => None,
    }
}

#[test]
fn quiet_mode_narrows_in_one_request_and_turning_it_off_puts_back_what_was_there() {
    let mut p = loaded();
    let was = pref(&p, NotifyKind::Likes);
    assert!(simulator(p.view(false)).find("Quiet mode").is_ok());
    let on = p.update(Msg::Quiet(true), None, &Fake);
    assert_eq!(on.task.units(), 1, "one request");
    let [Event::Quiet(Some(kept))] = &on.events[..] else {
        panic!("Quiet mode is remembered with what to put back");
    };
    assert_eq!(
        pref(&p, NotifyKind::Likes).unwrap().follows_only,
        Some(true)
    );

    assert_eq!(
        p.update(Msg::Quiet(true), Some(kept), &Fake).task.units(),
        0,
        "already on"
    );
    let off = p.update(Msg::Quiet(false), Some(kept), &Fake);
    assert_eq!(off.task.units(), 1);
    assert!(matches!(off.events[..], [Event::Quiet(None)]));
    assert_eq!(pref(&p, NotifyKind::Likes), was);
}

#[test]
fn quiet_mode_refused_goes_back_to_how_it_was() {
    let mut p = loaded();
    let refused = || Err(ApiError::Other("no".into()));
    let out = p.update(
        Msg::QuietDone {
            back: None,
            result: refused(),
        },
        None,
        &Fake,
    );
    assert_eq!(out.task.units(), 1, "read again");
    assert!(matches!(
        out.events[..],
        [Event::Quiet(None), Event::Failed(_)]
    ));

    let kept = Quiet::default();
    let out = p.update(
        Msg::QuietDone {
            back: Some(kept.clone()),
            result: refused(),
        },
        None,
        &Fake,
    );
    assert!(matches!(&out.events[..], [Event::Quiet(Some(k)), Event::Failed(_)] if *k == kept));
}

#[test]
fn quiet_mode_turns_off_even_before_the_settings_are_read() {
    let mut p = NotifyPrefs::default();
    let mut saved = Saved::default();
    let (kept, _) = saved.quieten();
    let out = p.update(Msg::Quiet(false), Some(&kept), &Fake);
    assert!(matches!(out.events[..], [Event::Quiet(None)]));
}
