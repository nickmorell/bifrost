//! Starter packs Bluesky suggests to someone new, for the topics they picked.

use super::{AnyAgent, ApiError, Client, conv, lenient_items, xrpc_err};
use crate::auth::xrpc::with_headers;
use crate::model::StarterPackBasic;
use serde_json::{Value, json};

/// How many suggested packs to ask for.
const SUGGESTED_PACKS: u8 = 6;

/// The headers that tell Bluesky which topics to suggest for: the PDS passes on
/// `x-bsky-topics`, and Bluesky's own app sends the newer name too.
fn topic_headers(interests: &[String]) -> Vec<(String, String)> {
    let topics = interests.join(",");
    ["x-bsky-topics", "x-atproto-bsky-topics"]
        .into_iter()
        .map(|name| (name.to_string(), topics.clone()))
        .collect()
}

impl Client {
    /// Up to six starter packs for someone interested in `interests`. The call is
    /// unspecced, so it may change or go away; callers treat a failure as "none".
    pub async fn suggested_starter_packs(
        &self,
        interests: &[String],
    ) -> Result<Vec<StarterPackBasic>, ApiError> {
        with_headers(
            topic_headers(interests),
            Box::pin(async {
                let out = xrpc!(self, |a| a
                    .api
                    .app
                    .bsky
                    .unspecced
                    .get_onboarding_suggested_starter_packs(conv(
                        json!({"limit": SUGGESTED_PACKS})
                    )?));
                let v: Value = conv(&out)?;
                Ok::<_, ApiError>(lenient_items(
                    serde_json::from_value(v["starterPacks"].clone()).unwrap_or_default(),
                ))
            }),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_go_comma_separated_under_both_names() {
        let h = topic_headers(&["art".into(), "dev".into()]);
        assert_eq!(
            h,
            [
                ("x-bsky-topics".to_string(), "art,dev".to_string()),
                ("x-atproto-bsky-topics".to_string(), "art,dev".to_string()),
            ]
        );
    }

    #[test]
    fn a_suggested_pack_reads_as_a_pack_card() {
        let packs: Vec<StarterPackBasic> = lenient_items(
            serde_json::from_value(json!([{
                "uri": "at://did:plc:a/app.bsky.graph.starterpack/1", "cid": "c",
                "record": {"$type": "app.bsky.graph.starterpack", "name": "Rust folks",
                    "list": "at://l", "createdAt": "2024-01-01T00:00:00Z"},
                "creator": {"did": "did:plc:a", "handle": "a.test"},
                "listItemCount": 12, "joinedWeekCount": 3, "indexedAt": "2024-01-01T00:00:00Z"
            }]))
            .unwrap(),
        );
        assert_eq!(packs[0].record.name, "Rust folks");
        assert_eq!(packs[0].list_item_count, Some(12));
    }
}
