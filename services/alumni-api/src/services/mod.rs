//! Mail service. The service holds the message rules, builds the message,
//! and selects the provider. Controllers call the service; the service calls
//! providers only through the [`EmailProvider`] trait.

pub mod job_market;

use std::sync::Arc;

use futures_util::future::BoxFuture;

use crate::config::Config;
use crate::models::{clean_email, validate_email};
use crate::providers::mailtrap::MailtrapProvider;
use crate::providers::{
    EmailError, EmailMessage, EmailProvider, EmailReceipt, UnconfiguredProvider,
};

pub const SUBJECT_MAX: usize = 200;
pub const TEXT_MAX: usize = 10_000;

/// Holds one provider behind the [`EmailProvider`] trait and validates
/// every message before a send.
#[derive(Clone)]
pub struct MailService {
    provider: Arc<dyn EmailProvider>,
}

impl std::fmt::Debug for MailService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MailService").finish_non_exhaustive()
    }
}

impl MailService {
    #[must_use]
    pub fn new(provider: Arc<dyn EmailProvider>) -> Self {
        Self { provider }
    }

    /// Selects the provider from the environment. Provider A is Mailtrap.
    /// Without `MAILTRAP_API_KEY` the service answers `NotConfigured` on
    /// every send.
    #[must_use]
    pub fn from_config(cfg: &Config) -> Self {
        match &cfg.mailtrap_api_key {
            Some(api_key) => Self::new(Arc::new(MailtrapProvider::new(
                api_key,
                &cfg.mailtrap_from_email,
                &cfg.mailtrap_from_name,
                cfg.mailtrap_sandbox_id.as_deref(),
            ))),
            None => Self::new(Arc::new(UnconfiguredProvider)),
        }
    }

    /// Checks the message rules, then hands the message to the provider.
    pub fn send(
        &self,
        to: &str,
        subject: &str,
        text: &str,
    ) -> BoxFuture<'_, Result<EmailReceipt, EmailError>> {
        match build_message(to, subject, text) {
            Ok(message) => self.provider.send(message),
            Err(err) => Box::pin(async move { Err(err) }),
        }
    }

    /// Reports whether a provider with real credentials is selected.
    #[must_use]
    pub fn is_configured(&self) -> bool {
        self.provider.is_configured()
    }
}

fn mail_invalid(err: crate::models::ModelError) -> EmailError {
    match err {
        crate::models::ModelError::Invalid(msg)
        | crate::models::ModelError::Unauthenticated(msg)
        | crate::models::ModelError::Forbidden(msg)
        | crate::models::ModelError::Blocked(msg) => EmailError::Invalid(msg.to_owned()),
        crate::models::ModelError::NotFound => {
            EmailError::Invalid("recipient email must not be empty".to_owned())
        }
        crate::models::ModelError::Duplicate => {
            EmailError::Invalid("recipient email already in use".to_owned())
        }
        crate::models::ModelError::Internal(msg) => EmailError::Invalid(msg),
    }
}

fn build_message(to: &str, subject: &str, text: &str) -> Result<EmailMessage, EmailError> {
    validate_email(to).map_err(mail_invalid)?;
    let subject = subject.trim();
    if subject.is_empty() {
        return Err(EmailError::Invalid("subject must not be empty".to_owned()));
    }
    if subject.chars().count() > SUBJECT_MAX {
        return Err(EmailError::Invalid(format!(
            "subject must be at most {SUBJECT_MAX} characters"
        )));
    }
    if text.trim().is_empty() {
        return Err(EmailError::Invalid("text must not be empty".to_owned()));
    }
    if text.chars().count() > TEXT_MAX {
        return Err(EmailError::Invalid(format!(
            "text must be at most {TEXT_MAX} characters"
        )));
    }
    Ok(EmailMessage {
        to: clean_email(to),
        subject: subject.to_owned(),
        text: text.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with(key: Option<&str>, from: Option<&str>) -> Config {
        Config {
            mongo_uri: "mongodb://localhost:27017".to_owned(),
            mongo_db: "alumni".to_owned(),
            bind_addr: "0.0.0.0:8080".to_owned(),
            error_log: "logs/error.log".to_owned(),
            require_email_verification: false,
            require_sms_verification: false,
            bootstrap_admin_email: None,
            bootstrap_admin_password: None,
            mailtrap_api_key: key.map(str::to_owned),
            mailtrap_from_email: from.unwrap_or("no-reply@demomailtrap.co").to_owned(),
            mailtrap_from_name: "Alumni Office".to_owned(),
            mailtrap_sandbox_id: None,
            app_base_url: "http://localhost".to_owned(),
        }
    }

    #[test]
    fn build_message_applies_the_rules() {
        let message = build_message(" Ada@Example.COM ", "  Hello  ", "Body text").unwrap();
        assert_eq!(message.to, "ada@example.com");
        assert_eq!(message.subject, "Hello");
        assert_eq!(message.text, "Body text");

        for (to, subject, text) in [
            ("ada@example.com", "   ", "Body"),
            ("ada@example.com", "Hello", "   "),
            ("not-an-email", "Hello", "Body"),
        ] {
            assert!(build_message(to, subject, text).is_err());
        }

        let long_subject = "s".repeat(SUBJECT_MAX + 1);
        assert!(build_message("ada@example.com", &long_subject, "Body").is_err());
        let long_text = "b".repeat(TEXT_MAX + 1);
        assert!(build_message("ada@example.com", "Hello", &long_text).is_err());
    }

    #[test]
    fn config_selects_mailtrap_or_unconfigured() {
        let ready = config_with(Some("token"), Some("no-reply@alumni.edu"));
        assert!(MailService::from_config(&ready).is_configured());

        let absent = config_with(None, None);
        assert!(!MailService::from_config(&absent).is_configured());
    }
}
