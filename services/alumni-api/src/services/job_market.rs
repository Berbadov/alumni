//! Job market service. Holds the search rules and selects the provider.
//! Controllers call the service; the service calls providers only through
//! the [`JobMarketProvider`] trait.

use std::sync::Arc;

use futures_util::future::BoxFuture;

use crate::models::MarketJob;
use crate::providers::jobicy::JobicyProvider;
use crate::providers::{JobMarketError, JobMarketProvider};

pub const QUERY_MIN: usize = 2;
pub const QUERY_MAX: usize = 64;
pub const COUNT_DEFAULT: u32 = 10;
pub const COUNT_MAX: u32 = 25;

/// Holds one provider behind the [`JobMarketProvider`] trait and validates
/// every search before the call.
#[derive(Clone)]
pub struct JobMarketService {
    provider: Arc<dyn JobMarketProvider>,
}

impl std::fmt::Debug for JobMarketService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobMarketService").finish_non_exhaustive()
    }
}

impl JobMarketService {
    #[must_use]
    pub fn new(provider: Arc<dyn JobMarketProvider>) -> Self {
        Self { provider }
    }

    /// Selects the provider. Jobicy needs no configuration.
    #[must_use]
    pub fn from_env() -> Self {
        Self::new(Arc::new(JobicyProvider::new()))
    }

    /// Checks the search rules, then asks the provider for the jobs.
    pub fn search(
        &self,
        query: &str,
        count: Option<u32>,
    ) -> BoxFuture<'_, Result<Vec<MarketJob>, JobMarketError>> {
        let query = query.trim();
        let length = query.chars().count();
        if !(QUERY_MIN..=QUERY_MAX).contains(&length) {
            let message = format!("q must be {QUERY_MIN} to {QUERY_MAX} characters");
            return Box::pin(async move { Err(JobMarketError::Invalid(message)) });
        }
        let count = count.unwrap_or(COUNT_DEFAULT).clamp(1, COUNT_MAX);
        self.provider.search(query, count)
    }
}
