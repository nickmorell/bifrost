//! Reporting a post or an account to Bluesky's moderators.

use super::{AnyAgent, ApiError, Client, conv, xrpc_err};
use crate::model::{Did, StrongRef};
use serde_json::json;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportReason {
    Spam,
    Violation,
    Misleading,
    Sexual,
    Rude,
    Other,
}

impl ReportReason {
    pub const ALL: [ReportReason; 6] = [
        Self::Spam,
        Self::Violation,
        Self::Misleading,
        Self::Sexual,
        Self::Rude,
        Self::Other,
    ];

    fn nsid(self) -> &'static str {
        match self {
            Self::Spam => "com.atproto.moderation.defs#reasonSpam",
            Self::Violation => "com.atproto.moderation.defs#reasonViolation",
            Self::Misleading => "com.atproto.moderation.defs#reasonMisleading",
            Self::Sexual => "com.atproto.moderation.defs#reasonSexual",
            Self::Rude => "com.atproto.moderation.defs#reasonRude",
            Self::Other => "com.atproto.moderation.defs#reasonOther",
        }
    }
}

impl Display for ReportReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Spam => "Spam",
            Self::Violation => "Breaks the rules",
            Self::Misleading => "Misleading",
            Self::Sexual => "Unwanted sexual content",
            Self::Rude => "Harassment or rudeness",
            Self::Other => "Something else",
        })
    }
}

/// What is being reported.
#[derive(Debug, Clone)]
pub enum ReportSubject {
    Post(StrongRef),
    Account(Did),
}

impl Client {
    pub async fn report(
        &self,
        subject: &ReportSubject,
        reason: ReportReason,
        details: &str,
    ) -> Result<(), ApiError> {
        let subject = match subject {
            ReportSubject::Post(r) => {
                json!({"$type": "com.atproto.repo.strongRef", "uri": r.uri, "cid": r.cid})
            }
            ReportSubject::Account(did) => {
                json!({"$type": "com.atproto.admin.defs#repoRef", "did": did})
            }
        };
        let details = (!details.trim().is_empty()).then(|| details.trim().to_string());
        xrpc!(self, |a| a.api.com.atproto.moderation.create_report(conv(
            json!({
                "reasonType": reason.nsid(), "subject": subject, "reason": details
            })
        )?));
        Ok(())
    }
}
