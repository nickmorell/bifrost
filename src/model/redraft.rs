//! Writing a post again: what can be carried over from a post that is being deleted to
//! the composer.

use super::{AtUri, Did, Embed, EmbeddedRecord, FacetFeature, PostRecord, PostView};

/// What is kept of a deleted post to write it again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redraft {
    pub uri: AtUri,
    /// Who wrote it.
    pub account: Did,
    pub text: String,
    pub reply_to: Option<AtUri>,
    pub quote: Option<AtUri>,
    /// Its language code, or empty when it has none.
    pub lang: String,
    /// It has pictures, a video or something else attached that can't be carried over.
    pub loses_attachment: bool,
}

impl Redraft {
    pub fn of(post: &PostView) -> Self {
        let (record, media) = match &post.embed {
            Some(Embed::Record { record }) => (Some(record), None),
            Some(Embed::RecordWithMedia { record, media }) => {
                (Some(&record.record), Some(media.as_ref()))
            }
            other => (None, other.as_ref()),
        };
        let quote = match record {
            Some(EmbeddedRecord::Post(q)) => Some(q.uri.clone()),
            _ => None,
        };
        let mut text = text_with_links(&post.record);
        // A link card is made again from its link, which the text may not have.
        if let Some(Embed::External { external }) = media
            && !text.contains(&external.uri)
        {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(&external.uri);
        }
        Self {
            uri: post.uri.clone(),
            account: post.author.did.clone(),
            text,
            reply_to: post.record.reply.as_ref().map(|r| r.parent.uri.clone()),
            lang: post.record.langs.first().cloned().unwrap_or_default(),
            loses_attachment: (record.is_some() && quote.is_none())
                || !matches!(media, None | Some(Embed::External { .. })),
            quote,
        }
    }
}

/// The post's text with each link written out, since the composer finds links by
/// reading the text. A shortened link ("example.com/a-long…") becomes the whole one, and
/// a link behind other words follows them.
fn text_with_links(record: &PostRecord) -> String {
    let mut links: Vec<(usize, usize, &str)> = record
        .facets
        .iter()
        .flat_map(|f| f.features.iter().map(move |feature| (&f.index, feature)))
        .filter_map(|(at, feature)| match feature {
            FacetFeature::Link { uri } => Some((at.byte_start, at.byte_end, uri.as_str())),
            _ => None,
        })
        .collect();
    links.sort_by_key(|(start, ..)| *start);
    let mut text = record.text.clone();
    // From the last to the first, so the places of the others stay right.
    for (start, end, uri) in links.into_iter().rev() {
        let Some(shown) = text.get(start..end) else {
            continue;
        };
        if bare(shown) == bare(uri) {
            continue;
        }
        let cut = shown.trim_end_matches(['.', '…']);
        if cut.len() < shown.len() && bare(uri).starts_with(bare(cut)) {
            text.replace_range(start..end, uri);
        } else {
            text.insert_str(end, &format!(" {uri}"));
        }
    }
    text
}

/// A link without the parts people leave out when writing it.
fn bare(link: &str) -> &str {
    let link = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))
        .unwrap_or(link);
    link.strip_prefix("www.")
        .unwrap_or(link)
        .trim_end_matches('/')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn post(text: &str, more: Value, embed: Value) -> PostView {
        let mut record = json!({"text": text, "createdAt": "2026-01-01T00:00:00Z"});
        for (k, v) in more.as_object().unwrap() {
            record[k] = v.clone();
        }
        serde_json::from_value(json!({
            "uri": "at://did:plc:me/app.bsky.feed.post/1",
            "cid": "c",
            "author": {"did": "did:plc:me", "handle": "me.test"},
            "record": record,
            "embed": embed,
        }))
        .unwrap()
    }

    fn link(text: &str, shown: &str, uri: &str) -> Value {
        let start = text.find(shown).unwrap();
        json!({
            "index": {"byteStart": start, "byteEnd": start + shown.len()},
            "features": [{"$type": "app.bsky.richtext.facet#link", "uri": uri}],
        })
    }

    #[test]
    fn links_are_written_out() {
        let text = "é example.com/a-lo... and bsky.app then here.";
        let facets = json!({"facets": [
            link(text, "example.com/a-lo...", "https://example.com/a-long-one"),
            link(text, "bsky.app", "https://bsky.app/"),
            link(text, "here", "https://x.test/y"),
        ]});
        assert_eq!(
            Redraft::of(&post(text, facets, Value::Null)).text,
            "é https://example.com/a-long-one and bsky.app then here https://x.test/y."
        );
    }

    #[test]
    fn a_link_card_keeps_its_link() {
        let card = json!({
            "$type": "app.bsky.embed.external#view",
            "external": {"uri": "https://x.test/y", "title": "", "description": ""},
        });
        let of = |text| Redraft::of(&post(text, json!({}), card.clone()));
        assert_eq!(of("Look").text, "Look\n\nhttps://x.test/y");
        assert_eq!(of("").text, "https://x.test/y");
        assert_eq!(of("https://x.test/y !").text, "https://x.test/y !");
        assert!(!of("Look").loses_attachment);
    }

    #[test]
    fn replies_and_quotes_keep_what_they_answer_and_pictures_are_lost() {
        let parent =
            |n: u8| json!({"uri": format!("at://did:plc:a/app.bsky.feed.post/{n}"), "cid": "c"});
        let quoted = json!({
            "$type": "app.bsky.embed.record#viewRecord",
            "uri": "at://did:plc:b/app.bsky.feed.post/9",
            "cid": "c",
            "author": {"did": "did:plc:b", "handle": "b.test"},
            "value": {"text": "quoted"},
        });
        let more = json!({"reply": {"root": parent(1), "parent": parent(2)}, "langs": ["de"]});
        let quote = json!({"$type": "app.bsky.embed.record#view", "record": quoted});
        let r = Redraft::of(&post("hi", more.clone(), quote));
        assert_eq!(
            r.reply_to.as_deref(),
            Some("at://did:plc:a/app.bsky.feed.post/2")
        );
        assert_eq!(
            r.quote.as_deref(),
            Some("at://did:plc:b/app.bsky.feed.post/9")
        );
        assert_eq!(r.lang, "de");
        assert!(!r.loses_attachment);

        let both = json!({
            "$type": "app.bsky.embed.recordWithMedia#view",
            "record": {"record": quoted},
            "media": {
                "$type": "app.bsky.embed.images#view",
                "images": [{"thumb": "t", "fullsize": "f", "alt": ""}],
            },
        });
        let r = Redraft::of(&post("hi", more, both));
        assert!(r.quote.is_some() && r.loses_attachment);
    }
}
