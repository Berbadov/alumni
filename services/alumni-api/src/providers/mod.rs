//! Provider layer. Each provider wraps one external API and implements its
//! trait. The services call providers only through those traits, so another
//! provider can join without changes above.

pub mod jobicy;
pub mod mailtrap;

use futures_util::future::BoxFuture;
use serde::Serialize;
use thiserror::Error;

use crate::models::MarketJob;

/// One email message in provider-agnostic form.
#[derive(Debug, Clone)]
pub struct EmailMessage {
    pub to: String,
    pub subject: String,
    pub text: String,
}

/// The answer of a provider after a send.
#[derive(Debug, Clone, Serialize)]
pub struct EmailReceipt {
    pub provider: String,
    pub message_ids: Vec<String>,
}

#[derive(Debug, Error)]
pub enum EmailError {
    /// A message rule failed (recipient, subject, or body).
    #[error("{0}")]
    Invalid(String),
    /// No provider is configured in the environment.
    #[error("{0}")]
    NotConfigured(String),
    /// The provider API rejected the message or was not reachable.
    #[error("{0}")]
    Send(String),
}

/// The one interface that every email provider implements.
pub trait EmailProvider: Send + Sync {
    fn send(&self, message: EmailMessage) -> BoxFuture<'_, Result<EmailReceipt, EmailError>>;

    /// Reports whether the provider holds real credentials.
    fn is_configured(&self) -> bool {
        true
    }
}

/// Stands in when the environment has no mail provider configured.
#[derive(Debug, Default)]
pub struct UnconfiguredProvider;

impl EmailProvider for UnconfiguredProvider {
    fn send(&self, _message: EmailMessage) -> BoxFuture<'_, Result<EmailReceipt, EmailError>> {
        Box::pin(async {
            Err(EmailError::NotConfigured(
                "mail provider is not configured: set MAILTRAP_API_KEY".to_owned(),
            ))
        })
    }

    fn is_configured(&self) -> bool {
        false
    }
}

/// Records messages instead of sending. Tests use it as the provider.
#[cfg(test)]
#[derive(Default)]
pub struct FakeMailProvider {
    pub sent: std::sync::Mutex<Vec<EmailMessage>>,
}

#[cfg(test)]
impl EmailProvider for FakeMailProvider {
    fn send(&self, message: EmailMessage) -> BoxFuture<'_, Result<EmailReceipt, EmailError>> {
        Box::pin(async move {
            self.sent
                .lock()
                .expect("fake mail provider mutex")
                .push(message);
            Ok(EmailReceipt {
                provider: "fake".to_owned(),
                message_ids: vec!["fake-1".to_owned()],
            })
        })
    }
}

#[derive(Debug, Error)]
pub enum JobMarketError {
    /// The search rules failed (query length).
    #[error("{0}")]
    Invalid(String),
    /// The job market API rejected the search or was not reachable.
    #[error("{0}")]
    Upstream(String),
}

/// The one interface that every job market provider implements.
pub trait JobMarketProvider: Send + Sync {
    fn search(
        &self,
        query: &str,
        count: u32,
    ) -> BoxFuture<'_, Result<Vec<MarketJob>, JobMarketError>>;
}

/// Returns one fixed job. Tests use it as the provider.
#[cfg(test)]
#[derive(Debug)]
pub struct FakeJobMarketProvider;

#[cfg(test)]
impl JobMarketProvider for FakeJobMarketProvider {
    fn search(
        &self,
        _query: &str,
        _count: u32,
    ) -> BoxFuture<'_, Result<Vec<MarketJob>, JobMarketError>> {
        Box::pin(async {
            Ok(vec![MarketJob {
                id: "1".to_owned(),
                title: "Rust Engineer".to_owned(),
                company: "Kotko".to_owned(),
                location: "Remote".to_owned(),
                level: "Senior".to_owned(),
                job_type: "Full-Time".to_owned(),
                salary: Some("EUR 100000-120000 yearly".to_owned()),
                url: "https://jobicy.com/jobs/1-rust-engineer".to_owned(),
                published_at: "2026-12-02T05:12:17+00:00".to_owned(),
            }])
        })
    }
}
