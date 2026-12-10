//! Tangled, git hosting on the AT Protocol: repositories, issues and pull requests,
//! with stars, language and state read from the page's own preview card.

use super::{Details, Fact, Integration, Lookup, Shape, Shown, card, host, parts};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE};
use serde_json::Value;
use std::time::Duration;
use url::Url;

pub struct Tangled;

/// What a link points at: the owner (a handle or DID) and the repository's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    Repo(&'a str, &'a str),
    Issue(&'a str, &'a str, u64),
    Pull(&'a str, &'a str, u64),
}

impl Integration for Tangled {
    fn id(&self) -> &'static str {
        "tangled"
    }

    fn name(&self) -> &'static str {
        "Tangled"
    }

    fn description(&self) -> &'static str {
        "Show Tangled repositories, issues and pull requests as cards, with stars and state from Tangled."
    }

    fn embed(&self, url: &Url, title: Option<&str>) -> Option<Shown> {
        let what = match kind(url)? {
            Kind::Repo(..) => "Repository",
            Kind::Issue(..) => "Issue",
            Kind::Pull(..) => "Pull request",
        };
        Some(card("Tangled", what, "Open", Shape::Cover).open(url, title))
    }

    /// Tangled's API wants the owner's DID, which a link often doesn't have, so the
    /// card reads the page itself: its preview picture carries the numbers.
    fn lookup(&self, url: &Url) -> Option<Lookup> {
        const SITE: &str = "https://tangled.org";
        let (url, keep) = match kind(url)? {
            Kind::Repo(o, r) => (format!("{SITE}/{o}/{r}"), DAY),
            Kind::Issue(o, r, n) => (format!("{SITE}/{o}/{r}/issues/{n}"), HOUR),
            Kind::Pull(o, r, n) => (format!("{SITE}/{o}/{r}/pulls/{n}"), HOUR),
        };
        Some(Lookup { url, keep })
    }

    fn details(&self, url: &Url, body: &[u8]) -> Option<Details> {
        let html = std::str::from_utf8(body).ok()?;
        let card = preview(html)?;
        let text = |k: &str| card.get(k).and_then(Value::as_str).map(str::to_string);
        let count = |k: &str| {
            card.get(k)
                .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
                .unwrap_or(0)
        };
        let place = |o: &str, r: &str| format!("{o}/{r}");
        match kind(url)? {
            Kind::Repo(o, r) => {
                let mut facts = vec![Fact::Count(count("stars"), "stars")];
                facts.extend(top_language(&card).map(Fact::Text));
                Some(Details {
                    title: Some(place(o, r)),
                    text: meta(html, "og:description").filter(|d| !d.trim().is_empty()),
                    thumbnail_url: text("avatarUrl"),
                    facts,
                    live: false,
                })
            }
            Kind::Issue(o, r, n) | Kind::Pull(o, r, n) => {
                let mut facts = vec![Fact::Text(state(&text("status")?)?)];
                if card.get("additions").is_some() {
                    facts.push(Fact::Text(format!(
                        "+{} −{}",
                        count("additions"),
                        count("deletions")
                    )));
                }
                facts.push(Fact::Count(count("commentCount"), "comments"));
                Some(Details {
                    title: text("title"),
                    text: Some(format!("{} #{n}", place(o, r))),
                    thumbnail_url: text("authorAvatarUrl"),
                    facts,
                    live: false,
                })
            }
        }
    }
}

const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn kind(url: &Url) -> Option<Kind<'_>> {
    if !matches!(host(url)?.as_str(), "tangled.org" | "tangled.sh") {
        return None;
    }
    let p = parts(url);
    let (owner, repo) = (*p.first()?, *p.get(1)?);
    let owner = owner.strip_prefix('@').unwrap_or(owner);
    if !is_owner(owner) || !is_repo(repo) {
        return None;
    }
    let number = |n: &str| n.parse::<u64>().ok();
    Some(match p.get(2..)? {
        [] => Kind::Repo(owner, repo),
        ["issues", n] => Kind::Issue(owner, repo, number(n)?),
        ["pulls", n, ..] => Kind::Pull(owner, repo, number(n)?),
        _ => return None,
    })
}

/// An account as Tangled links it: a handle (it has a dot) or a DID.
fn is_owner(name: &str) -> bool {
    name.starts_with("did:")
        || (name.contains('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-.".contains(&b)))
}

/// A repository name: letters, digits, `-`, `_` and `.`, but not only dots.
fn is_repo(name: &str) -> bool {
    (1..=100).contains(&name.len())
        && name.bytes().any(|b| b != b'.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// "Open", "Closed" or "Merged".
fn state(status: &str) -> Option<String> {
    let mut s = status.chars();
    let first = s.next()?.to_uppercase();
    Some(first.chain(s).collect())
}

/// The language with the largest share of the repository.
fn top_language(card: &Value) -> Option<String> {
    card.get("languages")?
        .as_array()?
        .iter()
        .filter_map(|l| {
            let share = l.get("percentage").and_then(Value::as_f64).unwrap_or(0.0);
            Some((share, l.get("name")?.as_str()?))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name)| name.to_string())
}

/// The details Tangled puts in its preview picture's address: a `payload` of base64
/// JSON on `og:image`.
fn preview(html: &str) -> Option<Value> {
    let image = Url::parse(&meta(html, "og:image")?).ok()?;
    let payload = image
        .query_pairs()
        .find_map(|(k, v)| (k == "payload").then(|| v.into_owned()))?;
    let bytes = STANDARD
        .decode(&payload)
        .or_else(|_| URL_SAFE.decode(&payload))
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The `content` of the `<meta>` tag with this `property`, entities undone.
fn meta(html: &str, property: &str) -> Option<String> {
    let needle = format!("\"{property}\"");
    let at = html.find(&needle)?;
    let start = html[..at].rfind("<meta")?;
    let end = at + html[at..].find('>')?;
    let tag = &html[start..end];
    let from = tag.find("content=\"")? + "content=\"".len();
    let value = &tag[from..from + tag[from..].find('"')?];
    Some(
        value
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(u: &str) -> Url {
        Url::parse(u).unwrap()
    }

    fn what(u: &str) -> Option<String> {
        match Tangled.embed(&url(u), None)? {
            Shown::Card(c) => c.subtitle,
            Shown::Gif(_) => None,
        }
    }

    /// A page as Tangled serves it, with `card` as its preview picture's payload.
    fn page(card: &Value, description: &str) -> String {
        let payload = STANDARD.encode(card.to_string());
        let image =
            Url::parse_with_params("https://ogre.tangled.network/card", [("payload", payload)])
                .unwrap()
                .to_string()
                .replace('&', "&amp;");
        format!(
            r#"<html><head><meta property="og:description" content="{description}" />
            <meta property="og:image" content="{image}" /></head></html>"#
        )
    }

    #[test]
    fn recognises_repositories_issues_and_pull_requests() {
        let base = "https://tangled.org/tangled.org/core";
        assert_eq!(what(base).as_deref(), Some("Repository"));
        assert_eq!(
            what("https://tangled.sh/@oppi.li/x").as_deref(),
            Some("Repository")
        );
        assert_eq!(
            what(&format!("{base}/issues/4929")).as_deref(),
            Some("Issue")
        );
        assert_eq!(
            what(&format!("{base}/pulls/4935/latest")).as_deref(),
            Some("Pull request")
        );
        assert_eq!(what(&format!("{base}/issues")), None);
        assert_eq!(what(&format!("{base}/tree/master")), None);
        assert_eq!(what("https://tangled.org/docs/api"), None);
        assert_eq!(what("https://tangled.org/oppi.li"), None);
    }

    #[test]
    fn reads_the_page_the_link_is_to() {
        let l = Tangled
            .lookup(&url("https://tangled.sh/@a.test/b/pulls/9/latest"))
            .unwrap();
        assert_eq!(l.url, "https://tangled.org/a.test/b/pulls/9");
        assert_eq!(l.keep, HOUR);
    }

    #[test]
    fn reads_a_repository_from_its_preview() {
        let card = serde_json::json!({"type": "repository", "stars": 1234,
            "avatarUrl": "https://x/a.png",
            "languages": [{"name": "Go", "percentage": 70.5}, {"name": "HTML", "percentage": 20.0}]});
        let body = page(&card, "Monorepo for Tangled &amp; friends");
        let d = Tangled
            .details(
                &url("https://tangled.org/tangled.org/core"),
                body.as_bytes(),
            )
            .unwrap();
        assert_eq!(d.title.as_deref(), Some("tangled.org/core"));
        assert_eq!(d.text.as_deref(), Some("Monorepo for Tangled & friends"));
        assert_eq!(d.thumbnail_url.as_deref(), Some("https://x/a.png"));
        assert_eq!(
            d.facts,
            [Fact::Count(1234, "stars"), Fact::Text("Go".into())]
        );
    }

    #[test]
    fn reads_issues_and_pull_requests_from_their_previews() {
        let issue = serde_json::json!({"type": "issue", "title": "Hide org accounts",
            "issueNumber": "4929", "status": "open", "commentCount": 2});
        let d = Tangled
            .details(
                &url("https://tangled.org/tangled.org/core/issues/4929"),
                page(&issue, "").as_bytes(),
            )
            .unwrap();
        assert_eq!(d.title.as_deref(), Some("Hide org accounts"));
        assert_eq!(d.text.as_deref(), Some("tangled.org/core #4929"));
        assert_eq!(
            d.facts,
            [Fact::Text("Open".into()), Fact::Count(2, "comments")]
        );

        let pull = serde_json::json!({"type": "pullRequest", "title": "Resolve handles",
            "status": "merged", "commentCount": 3, "additions": 75, "deletions": 1});
        let d = Tangled
            .details(
                &url("https://tangled.org/tangled.org/core/pulls/4935"),
                page(&pull, "").as_bytes(),
            )
            .unwrap();
        assert_eq!(
            d.facts,
            [
                Fact::Text("Merged".into()),
                Fact::Text("+75 −1".into()),
                Fact::Count(3, "comments")
            ]
        );
        assert!(
            Tangled
                .details(
                    &url("https://tangled.org/a.test/b"),
                    b"<html>Not found</html>"
                )
                .is_none()
        );
    }
}
