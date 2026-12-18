//! Delete and redraft: asking first, and only opening the text once the post is gone.

use super::*;
use crate::model::Redraft;
use iced_test::simulator;

#[test]
fn it_says_what_is_lost_and_asks() {
    let (mut a, mut c) = (Actions::default(), cache());
    let (tasks, events) = run(&mut a, &mut c, Msg::AskRedraft(uri()));
    assert_eq!((tasks, events.len()), (0, 0), "nothing is deleted yet");
    let asked = a.redrafting().unwrap().clone();
    assert_eq!(asked.text, "hi");
    let lost = "Pictures, video and anything else attached are lost too, so you'll have to add them again.";
    let mut ui = simulator(redraft_dialog(&asked));
    assert!(ui.find(lost).is_err());
    ui.click("Cancel").unwrap();
    let cancel = ui.into_messages().next().unwrap();
    let _ = run(&mut a, &mut c, cancel);
    assert!(a.redrafting().is_none());

    let with_pictures = Redraft {
        loses_attachment: true,
        ..asked
    };
    let mut ui = simulator(redraft_dialog(&with_pictures));
    assert!(ui.find(lost).is_ok());
    ui.click("Delete and redraft").unwrap();
    assert!(matches!(ui.into_messages().next(), Some(Msg::Redraft)));
}

#[test]
fn the_text_opens_once_the_post_is_deleted() {
    let (mut a, mut c) = (Actions::default(), cache());
    assert_eq!(run(&mut a, &mut c, Msg::Redraft).0, 0, "not asked for");
    let _ = run(&mut a, &mut c, Msg::AskRedraft(uri()));
    let kept = a.redrafting().unwrap().clone();
    let (tasks, events) = run(&mut a, &mut c, Msg::Redraft);
    assert_eq!(tasks, 1);
    assert!(matches!(&events[..], [Event::Remove(u)] if *u == uri()));
    assert!(a.redrafting().is_none());

    let done = |r| Msg::Done(message::Undo::Redraft(Box::new(kept.clone())), r);
    let (_, events) = run(&mut a, &mut c, done(Ok(())));
    assert!(matches!(
        &events[..],
        [Event::Removed(u), Event::Redraft(r)] if *u == uri() && r.text == "hi"
    ));
    let refused = done(Err(ApiError::Other("no".into())));
    let (_, events) = run(&mut a, &mut c, refused);
    assert!(matches!(
        &events[..],
        [Event::PutBack(_), Event::Failed("delete the post", _)]
    ));
}
