//! The calls behind finding people to follow when you join.

use crate::api::{ApiError, Client};
use crate::model::StarterPackBasic;

/// Starter packs suggested for the topics someone picked.
pub trait OnboardingApi: Clone + Send + Sync + 'static {
    fn suggested_packs(
        &self,
        interests: Vec<String>,
    ) -> impl Future<Output = Result<Vec<StarterPackBasic>, ApiError>> + Send;
}

impl OnboardingApi for Client {
    async fn suggested_packs(
        &self,
        interests: Vec<String>,
    ) -> Result<Vec<StarterPackBasic>, ApiError> {
        self.suggested_starter_packs(&interests).await
    }
}
