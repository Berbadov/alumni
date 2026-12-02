//! Email provider layer. Each provider wraps one external email API and
//! implements [`EmailProvider`]. The mail service calls providers only
//! through this trait, so Provider B can join without changes above.

pub mod mailtrap;

use futures_util::future::BoxFuture;
use serde::Serialize;
use thiserror::Error;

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
                "mail provider is not configured: set MAILTRAP_API_KEY and MAILTRAP_FROM_EMAIL"
                    .to_owned(),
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
