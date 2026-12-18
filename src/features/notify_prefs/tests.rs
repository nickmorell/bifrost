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
    async fn set_notify_pref(&self, _: NotifyKind, _: NotifyPref) -> Result<(), ApiError> {
        Ok(())
    }
}

fn loaded() -> NotifyPrefs {
    let mut p = NotifyPrefs::default();
    let saved = Saved::from_json(&json!({
        "like": {"include": "all", "list": true, "push": true}
    }));
    let _ = p.update(Msg::Loaded(Ok(saved)), &Fake);
    p
}

#[test]
fn pressing_a_pill_changes_only_that_and_a_refusal_reads_them_again() {
    let mut p = loaded();
    let mut ui = simulator(p.view());
    ui.click("Only people I follow").unwrap();
    let sent: Vec<Msg> = ui.into_messages().collect();
    let want = NotifyPref {
        list: true,
        push: true,
        follows_only: Some(true),
    };
    assert!(matches!(&sent[..], [Msg::Set(NotifyKind::Likes, p)] if *p == want));

    assert_eq!(p.update(sent[0].clone(), &Fake).task.units(), 1);
    assert!(matches!(&p.now, Some(Ok(now)) if now.get(NotifyKind::Likes) == Some(want)));

    let out = p.update(Msg::Done(Err(ApiError::Other("no".into()))), &Fake);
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
    assert_eq!(p.update(set, &Fake).task.units(), 0);

    let _ = p.update(Msg::Loaded(Err(ApiError::Other("offline".into()))), &Fake);
    let mut ui = simulator(p.view());
    ui.click("Try again").unwrap();
    assert!(matches!(
        ui.into_messages().collect::<Vec<_>>()[..],
        [Msg::Load]
    ));
}
