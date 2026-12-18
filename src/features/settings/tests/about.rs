//! The About card: the version, updates and reporting a problem.

use super::*;

#[test]
fn about_shows_the_version_and_reports_a_problem() {
    let mut s = Screen::default();
    {
        let mut ui = simulator(&s);
        assert!(ui.find("BiFrost 0.1.0").is_ok());
        assert!(ui.find("Checking…").is_err(), "the check is off");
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
