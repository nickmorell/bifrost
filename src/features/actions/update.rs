//! Making each change: showing it at once, saving it, and putting it back if the
//! server refuses.

use super::Actions;
use super::change::{ActorChange, PostChange};
use super::message::{Event, Known, Made, Msg, Toggle, Undo};
use super::mute;
use crate::api::service::ActionsApi;
use crate::features::Update;
use crate::model::{AtUri, Did, Mine, Redraft, StrongRef, Subscription};
use iced::Task;

type Out = Update<Msg, Event>;

impl Actions {
    pub fn update(&mut self, msg: Msg, known: &impl Known, api: &impl ActionsApi) -> Out {
        match msg {
            Msg::Like(uri, toggle) => record(uri, true, toggle, known, api),
            Msg::Repost(uri, toggle) => record(uri, false, toggle, known, api),
            Msg::Bookmark(uri, toggle) => {
                let Some(post) = known.post(&uri) else {
                    return Update::none();
                };
                let on = toggle.on();
                if post.viewer.bookmarked == on {
                    return Update::none();
                }
                let (api, subject) = (api.clone(), strong(&post.uri, &post.cid));
                let undo = Undo::Post(
                    uri.clone(),
                    PostChange::Bookmarked(!on),
                    if on {
                        "bookmark the post"
                    } else {
                        "remove the bookmark"
                    },
                );
                write(
                    Update::event(Event::Post(uri, PostChange::Bookmarked(on))),
                    undo,
                    async move {
                        if on {
                            api.bookmark(&subject).await
                        } else {
                            api.unbookmark(&subject.uri).await
                        }
                    },
                )
            }
            Msg::MuteThread(root, toggle) => {
                let on = toggle.on();
                let api = api.clone();
                let undo = Undo::Thread(
                    root.clone(),
                    PostChange::ThreadMuted(!on),
                    if on {
                        "mute the thread"
                    } else {
                        "unmute the thread"
                    },
                );
                let toast = if on {
                    "You won't get notifications from this thread."
                } else {
                    "Thread unmuted."
                };
                // Muted or unmuted by hand, a thread no longer ends on its own.
                let shown = Update::event(Event::Thread(root.clone(), PostChange::ThreadMuted(on)))
                    .and(Event::ThreadMuteEnds(root.clone(), None))
                    .and(Event::Toast(toast.into()));
                write(shown, undo, async move { api.mute_thread(&root, on).await })
            }
            Msg::QuietThread(root) => mute::quiet_thread(root, api),
            Msg::ThreadQuieted(root, until, result) => mute::thread_quieted(root, until, result),
            Msg::ThreadUnquieted(root, result) => mute::thread_unquieted(root, result),
            Msg::Pin(uri, toggle) => {
                let Some(post) = known.post(&uri) else {
                    return Update::none();
                };
                let pin = toggle.on().then(|| strong(&post.uri, &post.cid));
                let api = api.clone();
                write(
                    Update::event(Event::ShowPinned(pin.clone())),
                    Undo::Pin(known.pinned()),
                    async move { api.pin(pin).await },
                )
            }
            Msg::AskDelete(uri) => {
                self.confirm_delete = Some(uri);
                Update::none()
            }
            Msg::Delete(uri) => {
                self.confirm_delete = None;
                delete(uri.clone(), Undo::Delete(uri), api)
            }
            Msg::AskRedraft(uri) => {
                self.redrafting = known.post(&uri).as_ref().map(Redraft::of);
                Update::none()
            }
            Msg::CancelRedraft => {
                self.redrafting = None;
                Update::none()
            }
            Msg::Redraft => match self.redrafting.take() {
                Some(post) => delete(post.uri.clone(), Undo::Redraft(Box::new(post)), api),
                None => Update::none(),
            },
            Msg::Follow(did, toggle) => relation(did, true, toggle, known, api),
            Msg::Block(did, toggle) => relation(did, false, toggle, known, api),
            Msg::Mute(did, what) => mute::set(did, what, known, api),
            Msg::Muted(muting, result) => mute::saved(muting, result),
            Msg::EndMutes(now) => mute::end_due(now, known, api),
            Msg::ShowDespiteList(did, toggle) => {
                let out = Update::event(Event::ShowDespiteList(did, toggle.on()));
                if toggle.on() {
                    out.and(Event::Toast(
                        "You'll see them in threads, search and quotes. Bluesky still leaves them out of your feeds while you mute the list.".into(),
                    ))
                } else {
                    out
                }
            }
            Msg::Subscribe(did, what) => {
                let was = known
                    .actor(&did)
                    .map_or(Subscription::OFF, |v| v.subscription());
                let api = api.clone();
                let undo = Undo::Actor(
                    did.clone(),
                    ActorChange::Subscribed(was),
                    "change notifications for this account",
                );
                let toast = if what == Subscription::OFF {
                    "You won't be notified about their posts."
                } else {
                    "You'll be notified when they post."
                };
                let shown = Update::event(Event::Actor(did.clone(), ActorChange::Subscribed(what)))
                    .and(Event::Toast(toast.into()));
                write(
                    shown,
                    undo,
                    async move { api.notify_about(&did, what).await },
                )
            }
            Msg::OpenList(uri) => Update::event(Event::OpenList(uri)),
            Msg::Created(made, Ok(uri)) => Update::event(match made {
                Made::Like(post) => {
                    Event::Post(post, PostChange::Like(Some(Mine::Saved(uri)), None))
                }
                Made::Repost(post) => {
                    Event::Post(post, PostChange::Repost(Some(Mine::Saved(uri)), None))
                }
                Made::Follow(did) => {
                    Event::Actor(did, ActorChange::Following(Some(Mine::Saved(uri))))
                }
                Made::Block(did) => {
                    Event::Actor(did, ActorChange::Blocking(Some(Mine::Saved(uri))))
                }
            }),
            Msg::Created(made, Err(e)) => {
                let (event, action) = match made {
                    Made::Like(post) => (
                        Event::Post(post, PostChange::Like(None, Some(false))),
                        "like",
                    ),
                    Made::Repost(post) => (
                        Event::Post(post, PostChange::Repost(None, Some(false))),
                        "repost",
                    ),
                    Made::Follow(did) => {
                        (Event::Actor(did, ActorChange::Following(None)), "follow")
                    }
                    Made::Block(did) => (Event::Actor(did, ActorChange::Blocking(None)), "block"),
                };
                Update::event(event).and(Event::Failed(action, e))
            }
            Msg::Done(Undo::Delete(uri), Ok(())) => Update::event(Event::Removed(uri)),
            Msg::Done(Undo::Redraft(post), Ok(())) => {
                Update::event(Event::Removed(post.uri.clone())).and(Event::Redraft(post))
            }
            Msg::Done(Undo::Pin(_), Ok(())) => Update::event(Event::PinSaved),
            Msg::Done(_, Ok(())) => Update::none(),
            Msg::Done(undo, Err(e)) => {
                let (event, action) = match undo {
                    Undo::Post(uri, change, action) => (Event::Post(uri, change), action),
                    Undo::Thread(root, change, action) => (Event::Thread(root, change), action),
                    Undo::Actor(did, change, action) => (Event::Actor(did, change), action),
                    Undo::Delete(uri) => (Event::PutBack(uri), "delete the post"),
                    Undo::Redraft(post) => (Event::PutBack(post.uri), "delete the post"),
                    Undo::Pin(before) => (Event::ShowPinned(before), "change the pinned post"),
                };
                Update::event(event).and(Event::Failed(action, e))
            }
        }
    }
}

fn strong(uri: &AtUri, cid: &str) -> StrongRef {
    StrongRef {
        uri: uri.clone(),
        cid: cid.to_string(),
    }
}

/// Takes a post out of sight, then deletes it, putting it back with `undo` if refused.
fn delete(uri: AtUri, undo: Undo, api: &impl ActionsApi) -> Out {
    let api = api.clone();
    write(
        Update::event(Event::Remove(uri.clone())),
        undo,
        async move { api.delete(&uri).await },
    )
}

/// Shows a change at once, then saves it, putting it back with `undo` if refused.
fn write(
    shown: Out,
    undo: Undo,
    save: impl Future<Output = Result<(), crate::api::ApiError>> + Send + 'static,
) -> Out {
    Out {
        task: Task::perform(save, move |r| Msg::Done(undo.clone(), r)),
        events: shown.events,
    }
}

/// Likes (`like`) or reposts a post, or takes the like or repost back.
fn record(
    uri: AtUri,
    like: bool,
    toggle: Toggle,
    known: &impl Known,
    api: &impl ActionsApi,
) -> Out {
    let Some(post) = known.post(&uri) else {
        return Update::none();
    };
    let change = |mine, up| {
        if like {
            PostChange::Like(mine, up)
        } else {
            PostChange::Repost(mine, up)
        }
    };
    let existing = if like {
        post.viewer.like
    } else {
        post.viewer.repost
    };
    let api = api.clone();
    match (toggle, existing) {
        (Toggle::On, None) => {
            let subject = strong(&post.uri, &post.cid);
            let made = if like {
                Made::Like(uri.clone())
            } else {
                Made::Repost(uri.clone())
            };
            Out {
                task: Task::perform(
                    async move {
                        if like {
                            api.like(&subject).await
                        } else {
                            api.repost(&subject).await
                        }
                    },
                    move |r| Msg::Created(made.clone(), r),
                ),
                events: vec![Event::Post(uri, change(Some(Mine::Saving), Some(true)))],
            }
        }
        // Still being saved: there is no record to delete yet.
        (Toggle::Off, Some(Mine::Saved(record))) => {
            let action = if like { "unlike" } else { "undo the repost" };
            let undo = Undo::Post(
                uri.clone(),
                change(Some(Mine::Saved(record.clone())), Some(true)),
                action,
            );
            write(
                Update::event(Event::Post(uri, change(None, Some(false)))),
                undo,
                async move { api.delete(&record).await },
            )
        }
        _ => Update::none(),
    }
}

/// Follows (`follow`) or blocks an account, or undoes it.
fn relation(
    did: Did,
    follow: bool,
    toggle: Toggle,
    known: &impl Known,
    api: &impl ActionsApi,
) -> Out {
    let change = |mine| {
        if follow {
            ActorChange::Following(mine)
        } else {
            ActorChange::Blocking(mine)
        }
    };
    let api = api.clone();
    match toggle {
        Toggle::On => {
            let made = if follow {
                Made::Follow(did.clone())
            } else {
                Made::Block(did.clone())
            };
            let d = did.clone();
            Out {
                task: Task::perform(
                    async move {
                        if follow {
                            api.follow(&d).await
                        } else {
                            api.block(&d).await
                        }
                    },
                    move |r| Msg::Created(made.clone(), r),
                ),
                events: vec![Event::Actor(did, change(Some(Mine::Saving)))],
            }
        }
        Toggle::Off => {
            let viewer = known.actor(&did);
            let existing = viewer.and_then(|v| if follow { v.following } else { v.blocking });
            let Some(Mine::Saved(record)) = existing else {
                return Update::none();
            };
            let action = if follow { "unfollow" } else { "unblock" };
            let undo = Undo::Actor(
                did.clone(),
                change(Some(Mine::Saved(record.clone()))),
                action,
            );
            write(
                Update::event(Event::Actor(did, change(None))),
                undo,
                async move { api.delete(&record).await },
            )
        }
    }
}
