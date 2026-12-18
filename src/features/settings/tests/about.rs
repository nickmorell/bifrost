//! The About card: the version, updates and reporting a problem.

use super::*;

#[test]
fn about_shows_the_version_and_reports_a_problem() {
    let mut s = Screen::default();
    {
        let mut ui = simulator(&s);
        assert!(ui.find("BiFrost 0.1.0").is_ok());
        assert!(ui.find("Checking…").is_err(), "nothing is checked yet");
    }
    assert!(matches!(press(&s, "Report…")[..], [Msg::ReportProblem]));
    assert_eq!(s.update(Msg::ReportProblem).events, [Event::ReportProblem]);
}

#[test]
fn the_update_check_says_what_it_found() {
    let mut s = Screen::default();
    let with = |update| Prefs { update, ..prefs() };
    for (update, words) in [
        (UpdateCheck::Checking, "Checking…"),
        (UpdateCheck::UpToDate, "You have the newest version."),
        (
            UpdateCheck::Failed("no connection".into()),
            "Couldn't check for updates: no connection",
        ),
        (
            UpdateCheck::Available {
                version: "0.2.0".into(),
                url: "https://x/0.2.0".into(),
            },
            "BiFrost 0.2.0 is out.",
        ),
        (
            UpdateCheck::Installing {
                version: "0.2.0".into(),
            },
            "Downloading BiFrost 0.2.0…",
        ),
        (
            UpdateCheck::InstallFailed {
                version: "0.2.0".into(),
                url: "https://x/0.2.0".into(),
                why: "no connection".into(),
            },
            "Couldn't install BiFrost 0.2.0: no connection",
        ),
    ] {
        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            Size::new(1024.0, 4000.0),
            screen_with(&s, with(update)),
        );
        assert!(ui.find(words).is_ok(), "{words} is missing");
    }
    let mut ui = Simulator::with_size(
        iced::Settings::default(),
        Size::new(1024.0, 4000.0),
        screen_with(
            &s,
            with(UpdateCheck::Available {
                version: "0.2.0".into(),
                url: "https://x/0.2.0".into(),
            }),
        ),
    );
    ui.click("Download").unwrap();
    let msgs: Vec<Msg> = ui.into_messages().collect();
    assert!(matches!(&msgs[..], [Msg::OpenRelease(u)] if u == "https://x/0.2.0"));
    assert_eq!(
        s.update(Msg::OpenRelease("https://x/0.2.0".into())).events,
        [Event::Browse("https://x/0.2.0".into())]
    );
}

#[test]
fn the_button_checks_with_the_automatic_check_off() {
    let s = Screen::default();
    let shown = |update| {
        Simulator::with_size(
            iced::Settings::default(),
            Size::new(1024.0, 4000.0),
            screen_with(&s, Prefs { update, ..prefs() }),
        )
    };
    for update in [
        UpdateCheck::Off,
        UpdateCheck::UpToDate,
        UpdateCheck::Failed("no connection".into()),
    ] {
        let mut ui = shown(update);
        ui.click("Check for updates").unwrap();
        let msgs: Vec<Msg> = ui.into_messages().collect();
        assert!(matches!(&msgs[..], [Msg::CheckNow]));
    }
    let mut ui = shown(UpdateCheck::Checking);
    assert!(ui.find("Check for updates").is_err(), "one at a time");

    let mut ui = shown(UpdateCheck::Available {
        version: "0.2.0".into(),
        url: "https://x/0.2.0".into(),
    });
    assert!(ui.find("Install").is_ok(), "what it found is offered");
    assert!(
        ui.find("Install updates automatically").is_err(),
        "the automatic check stays off"
    );
}

#[test]
fn updates_install_from_settings() {
    let s = Screen::default();
    let shown = |p: Prefs| {
        Simulator::with_size(
            iced::Settings::default(),
            Size::new(1024.0, 4000.0),
            screen_with(&s, p),
        )
    };
    let mut ui = shown(prefs());
    assert!(
        ui.find("Install updates automatically").is_err(),
        "only once checking is on"
    );
    let checking = Prefs {
        update: UpdateCheck::UpToDate,
        check_updates: true,
        ..prefs()
    };
    let mut ui = shown(checking.clone());
    assert!(ui.find("Install updates automatically").is_ok());

    let mut ui = shown(Prefs {
        update: UpdateCheck::Available {
            version: "0.2.0".into(),
            url: "https://x/0.2.0".into(),
        },
        ..checking.clone()
    });
    ui.click("Install").unwrap();
    let msgs: Vec<Msg> = ui.into_messages().collect();
    assert!(matches!(&msgs[..], [Msg::InstallUpdate]));

    let mut ui = shown(Prefs {
        update: UpdateCheck::Installed {
            version: "0.2.0".into(),
        },
        ..checking
    });
    assert!(
        ui.find("BiFrost 0.2.0 is ready. It starts the next time you open BiFrost.")
            .is_ok()
    );
    ui.click("Restart now").unwrap();
    let msgs: Vec<Msg> = ui.into_messages().collect();
    assert!(matches!(&msgs[..], [Msg::Restart]));
}
