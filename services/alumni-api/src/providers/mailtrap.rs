//! Provider A: Mailtrap. Sends one message through the Mailtrap Email
//! Sending API. Docs: <https://docs.mailtrap.io/api-docs>

use std::time::Duration;

use futures_util::future::BoxFuture;
use reqwest::header::AUTHORIZATION;
use serde_json::json;

use super::{EmailError, EmailMessage, EmailProvider, EmailReceipt};

const LIVE_ENDPOINT: &str = "https://send.api.mailtrap.io/api/send";
const SANDBOX_ENDPOINT: &str = "https://sandbox.api.mailtrap.io/api/send";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const ERROR_PREVIEW_CHARS: usize = 300;

/// Provider A. Sends with `Authorization: Bearer <token>` against the live
/// endpoint, or against the sandbox endpoint when a sandbox id is set.
#[derive(Debug)]
pub struct MailtrapProvider {
    http: reqwest::Client,
    endpoint: String,
    api_key: String,
    from_email: String,
    from_name: String,
}

impl MailtrapProvider {
    /// Builds the provider. `sandbox_id` switches to the Mailtrap sandbox.
    ///
    /// # Panics
    /// Panics when the HTTP client cannot build. This happens only at
    /// startup, before the server accepts requests.
    #[must_use]
    pub fn new(api_key: &str, from_email: &str, from_name: &str, sandbox_id: Option<&str>) -> Self {
        let endpoint = match sandbox_id {
            Some(id) => format!("{SANDBOX_ENDPOINT}/{id}"),
            None => LIVE_ENDPOINT.to_owned(),
        };
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .expect("reqwest client builds");
        Self {
            http,
            endpoint,
            api_key: api_key.to_owned(),
            from_email: from_email.to_owned(),
            from_name: from_name.to_owned(),
        }
    }
}

impl EmailProvider for MailtrapProvider {
    fn send(&self, message: EmailMessage) -> BoxFuture<'_, Result<EmailReceipt, EmailError>> {
        Box::pin(async move {
            let payload = json!({
                "from": { "email": self.from_email, "name": self.from_name },
                "to": [{ "email": message.to }],
                "subject": message.subject,
                "text": message.text,
            });
            let response = self
                .http
                .post(&self.endpoint)
                .header(AUTHORIZATION, format!("Bearer {}", self.api_key))
                .json(&payload)
                .send()
                .await
                .map_err(|err| EmailError::Send(format!("mailtrap request failed: {err}")))?;

            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(EmailError::Send(format!(
                    "mailtrap returned {status}: {}",
                    preview(&body)
                )));
            }
            let parsed: serde_json::Value = serde_json::from_str(&body).map_err(|err| {
                EmailError::Send(format!("mailtrap sent an unreadable answer: {err}"))
            })?;
            if parsed.get("success").and_then(serde_json::Value::as_bool) == Some(false) {
                return Err(EmailError::Send(format!(
                    "mailtrap rejected the message: {}",
                    preview(&body)
                )));
            }
            let message_ids = parsed
                .get("message_ids")
                .and_then(serde_json::Value::as_array)
                .map(|ids| {
                    ids.iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            Ok(EmailReceipt {
                provider: "mailtrap".to_owned(),
                message_ids,
            })
        })
    }
}

fn preview(value: &str) -> String {
    if value.chars().count() <= ERROR_PREVIEW_CHARS {
        return value.to_owned();
    }
    let cut: String = value.chars().take(ERROR_PREVIEW_CHARS).collect();
    format!("{cut}...")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_id_switches_the_endpoint() {
        let live = MailtrapProvider::new("key", "from@example.com", "Alumni", None);
        assert_eq!(live.endpoint, LIVE_ENDPOINT);

        let sandbox = MailtrapProvider::new("key", "from@example.com", "Alumni", Some("2564102"));
        assert_eq!(sandbox.endpoint, format!("{SANDBOX_ENDPOINT}/2564102"));
    }

    #[test]
    fn preview_cuts_long_answers() {
        let long = "x".repeat(ERROR_PREVIEW_CHARS + 10);
        let cut = preview(&long);
        assert_eq!(cut.chars().count(), ERROR_PREVIEW_CHARS + 3);
        assert!(cut.ends_with("..."));
        assert_eq!(preview("short"), "short");
    }
}
