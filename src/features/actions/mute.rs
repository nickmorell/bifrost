//! Muting accounts: for good, for a while or only their reposts, ending timed mutes,
//! and the menu that offers it all. Also muting one of your threads for a day.

use super::change::{ActorChange, PostChange};
use super::message::{Event, Known, Msg, Toggle};
use crate::api::service::ActionsApi;
use crate::components::{self as ui, Icon, check_item, menu, menu_divider, menu_item};
use crate::features::Update;
use crate::model::{ActorViewer, AtUri, Did, KeptMutes, Mute, MuteFor, TimedMute};
use crate::theme::gap;
use chrono::{DateTime, Utc};
use iced::widget::container;
use iced::{Element, Task};

type Out = Update<Msg, Event>;

/// A mute being saved.
#[derive(Debug, Clone)]
pub struct Muting {
    did: Did,
    what: Mute,
    /// How to show the account again if Bluesky refuses.
    was: ActorChange,
    /// When the mute ends, if it does.
    end: Option<TimedMute>,
    /// A timed mute that is over: failing to end it is tried again, not reported.
    ending: bool,
}

/// Shows the change at once and saves it.
pub(super) fn set(did: Did, what: Mute, known: &impl Known, api: &impl ActionsApi) -> Out {
    let before = known.actor(&did).unwrap_or_default();
    let end = match what {
        Mute::All(Some(length)) => Some(TimedMute {
            until: Utc::now() + length.length(),
            then_reposts: before.muted_only_reposts,
        }),
        _ => None,
    };
    let saving = Muting {
        did,
        what,
        was: ActorChange::Muted {
            all: before.muted,
            reposts: before.muted_only_reposts,
        },
        end,
        ending: false,
    };
    save(saving, api)
}

/// Ends the timed mutes of accounts and threads that are over.
pub(super) fn end_due(now: DateTime<Utc>, known: &impl Known, api: &impl ActionsApi) -> Out {
    let mut out = Update::none();
    for root in known.ended_threads(now) {
        let api = api.clone();
        let r = root.clone();
        out = out.then(Update::task(Task::perform(
            async move { api.mute_thread(&r, false).await },
            move |result| Msg::ThreadUnquieted(root.clone(), result),
        )));
    }
    for (did, t) in known.ended_mutes(now) {
        let ended = Muting {
            did,
            what: if t.then_reposts {
                Mute::Reposts
            } else {
                Mute::Off
            },
            was: ActorChange::Muted {
                all: true,
                reposts: false,
            },
            end: None,
            ending: true,
        };
        out = out.then(save(ended, api));
    }
    out
}

fn save(m: Muting, api: &impl ActionsApi) -> Out {
    let shown = ActorChange::Muted {
        all: matches!(m.what, Mute::All(_)),
        reposts: m.what == Mute::Reposts,
    };
    let event = Event::Actor(m.did.clone(), shown);
    let (api, did, what) = (api.clone(), m.did.clone(), m.what);
    let task = Task::perform(async move { api.mute(&did, what).await }, move |r| {
        Msg::Muted(m.clone(), r)
    });
    Update::task(task).and(event)
}

/// The answer to a mute. Its end is only remembered, or forgotten, once it is saved.
pub(super) fn saved(m: Muting, result: Result<(), crate::api::ApiError>) -> Out {
    if let Err(e) = result {
        let back = Update::event(Event::Actor(m.did, m.was));
        if m.ending {
            return back;
        }
        let action = match m.what {
            Mute::Off => "unmute",
            Mute::Reposts => "hide their reposts",
            Mute::All(_) => "mute",
        };
        return back.and(Event::Failed(action, e));
    }
    let out = Update::event(Event::MuteEnds(m.did.clone(), m.end));
    match m.what {
        Mute::Reposts if !m.ending => out.and(Event::DropReposts(m.did)).and(Event::Toast(
            "Their reposts are hidden from your feeds.".into(),
        )),
        Mute::All(Some(length)) => out.and(Event::Toast(format!(
            "Muted for {}. BiFrost unmutes them when the time is up, or the next time it opens.",
            length.label()
        ))),
        _ => out,
    }
}

/// Mutes the thread starting at `root` for a day: shown at once, and its end
/// remembered once Bluesky has it.
pub(super) fn quiet_thread(root: AtUri, api: &impl ActionsApi) -> Out {
    let until = Utc::now() + chrono::Duration::days(1);
    let (api, r) = (api.clone(), root.clone());
    let task = Task::perform(async move { api.mute_thread(&r, true).await }, {
        let root = root.clone();
        move |result| Msg::ThreadQuieted(root.clone(), until, result)
    });
    Update::task(task).and(Event::Thread(root, PostChange::ThreadMuted(true)))
}

pub(super) fn thread_quieted(
    root: AtUri,
    until: DateTime<Utc>,
    result: Result<(), crate::api::ApiError>,
) -> Out {
    match result {
        Ok(()) => Update::event(Event::ThreadMuteEnds(root, Some(until))).and(Event::Toast(
            "Replies to this thread won't notify you for a day. BiFrost turns them back on when the time is up, or the next time it opens.".into(),
        )),
        Err(e) => Update::event(Event::Thread(root, PostChange::ThreadMuted(false)))
            .and(Event::Failed("quiet the replies", e)),
    }
}

/// A thread's day is over. Failing to unmute it is tried again, not reported.
pub(super) fn thread_unquieted(root: AtUri, result: Result<(), crate::api::ApiError>) -> Out {
    match result {
        Ok(()) => Update::event(Event::ThreadMuteEnds(root.clone(), None))
            .and(Event::Thread(root, PostChange::ThreadMuted(false))),
        Err(_) => Update::none(),
    }
}

/// What can be muted of the account `did`. Someone a list mutes can't be unmuted on
/// their own, so the menu offers to show them anyway, and to open the list.
pub fn mute_menu<'a>(did: &Did, v: &'a ActorViewer, kept: Option<&KeptMutes>) -> Element<'a, Msg> {
    let set = |what| Msg::Mute(did.clone(), what);
    if let Some(list) = &v.muted_by_list {
        let shown = kept.is_some_and(|k| k.shows(did));
        let toggle = if shown { Toggle::Off } else { Toggle::On };
        return menu(vec![
            note(format!("Muted by the list \"{}\"", list.name)),
            check_item(
                "Show them anyway",
                shown,
                Msg::ShowDespiteList(did.clone(), toggle),
            ),
            menu_item(
                Icon::List,
                "Open the list",
                Some(Msg::OpenList(list.uri.clone())),
            ),
        ]);
    }
    let mut items = Vec::new();
    if v.muted {
        if let Some(until) = kept.and_then(|k| k.until(did)) {
            let when = ui::full_time(&until.to_rfc3339());
            items.push(note(format!("Muted until {when}")));
        }
        items.push(menu_item(Icon::Volume, "Unmute", Some(set(Mute::Off))));
        items.push(menu_divider());
    }
    for length in MuteFor::ALL {
        items.push(menu_item(
            Icon::Clock,
            format!("Mute for {}", length.label()),
            Some(set(Mute::All(Some(length)))),
        ));
    }
    items.push(menu_item(
        Icon::VolumeOff,
        "Mute until I unmute them",
        Some(set(Mute::All(None))),
    ));
    if !v.muted {
        let hidden = v.muted_only_reposts;
        let next = if hidden { Mute::Off } else { Mute::Reposts };
        items.push(menu_divider());
        items.push(check_item("Hide their reposts", hidden, set(next)));
    }
    menu(items)
}

/// A line in the menu that says something and can't be pressed.
fn note<'a>(words: String) -> Element<'a, Msg> {
    container(ui::faint(words))
        .padding([gap::S, gap::M - 2.0])
        .into()
}
