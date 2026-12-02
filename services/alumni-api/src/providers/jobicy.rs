//! Job market provider: Jobicy. Keyless remote job search.
//! Docs: <https://jobicy.com/api>

use std::time::Duration;

use futures_util::future::BoxFuture;
use serde::Deserialize;

use super::{JobMarketError, JobMarketProvider};
use crate::models::MarketJob;

const ENDPOINT: &str = "https://jobicy.com/api/v2/remote-jobs";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// The wire shape of one Jobicy answer.
#[derive(Debug, Deserialize)]
pub struct JobicyResponse {
    #[serde(default)]
    pub jobs: Vec<JobicyJob>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobicyJob {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub job_title: String,
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub job_geo: String,
    #[serde(default)]
    pub job_level: String,
    #[serde(default)]
    pub job_type: Vec<String>,
    #[serde(default)]
    pub job_excerpt: String,
    #[serde(default)]
    pub pub_date: String,
    #[serde(default)]
    pub salary_min: Option<i64>,
    #[serde(default)]
    pub salary_max: Option<i64>,
    #[serde(default)]
    pub salary_currency: Option<String>,
    #[serde(default)]
    pub salary_period: Option<String>,
}

impl From<JobicyJob> for MarketJob {
    fn from(job: JobicyJob) -> Self {
        Self {
            id: job.id.to_string(),
            title: job.job_title,
            company: job.company_name,
            location: job.job_geo,
            level: job.job_level,
            job_type: job.job_type.join(", "),
            salary: format_salary(
                job.salary_min,
                job.salary_max,
                job.salary_currency.as_deref(),
                job.salary_period.as_deref(),
            ),
            url: job.url,
            published_at: job.pub_date,
        }
    }
}

fn format_salary(
    min: Option<i64>,
    max: Option<i64>,
    currency: Option<&str>,
    period: Option<&str>,
) -> Option<String> {
    let range = match (min, max) {
        (Some(min), Some(max)) => format!("{min}-{max}"),
        (Some(min), None) => format!("from {min}"),
        (None, Some(max)) => format!("up to {max}"),
        (None, None) => return None,
    };
    let parts: Vec<String> = [
        currency.map(str::to_owned),
        Some(range),
        period.map(str::to_owned),
    ]
    .into_iter()
    .flatten()
    .collect();
    Some(parts.join(" "))
}

/// Jobicy: one keyless HTTP call, searchable by tag.
#[derive(Debug)]
pub struct JobicyProvider {
    http: reqwest::Client,
    endpoint: String,
}

impl JobicyProvider {
    /// Builds the provider with the Jobicy endpoint.
    ///
    /// # Panics
    /// Panics when the HTTP client cannot build. This happens only at
    /// startup, before the server accepts requests.
    #[must_use]
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .expect("reqwest client builds");
        Self {
            http,
            endpoint: ENDPOINT.to_owned(),
        }
    }
}

impl Default for JobicyProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl JobMarketProvider for JobicyProvider {
    fn search(
        &self,
        query: &str,
        count: u32,
    ) -> BoxFuture<'_, Result<Vec<MarketJob>, JobMarketError>> {
        let query = query.to_owned();
        Box::pin(async move {
            let response = self
                .http
                .get(&self.endpoint)
                .query(&[("count", count.to_string()), ("tag", query)])
                .send()
                .await
                .map_err(|err| JobMarketError::Upstream(format!("jobicy request failed: {err}")))?;

            let status = response.status();
            if !status.is_success() {
                return Err(JobMarketError::Upstream(format!(
                    "jobicy returned {status}"
                )));
            }
            let parsed: JobicyResponse = response.json().await.map_err(|err| {
                JobMarketError::Upstream(format!("jobicy sent an unreadable answer: {err}"))
            })?;
            Ok(parsed.jobs.into_iter().map(MarketJob::from).collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "jobCount": 2,
        "jobs": [
            {
                "id": 165371,
                "url": "https://jobicy.com/jobs/165371-manager-security-engineering",
                "jobTitle": "Rust Engineer",
                "companyName": "Kotko",
                "jobGeo": "Germany",
                "jobLevel": "Senior",
                "jobType": ["Full-Time", "Remote"],
                "jobExcerpt": "Build &amp; ship services",
                "pubDate": "2026-12-02T05:12:17+00:00",
                "salaryMin": 107500,
                "salaryMax": 143500,
                "salaryCurrency": "EUR",
                "salaryPeriod": "yearly"
            },
            {
                "id": 2,
                "url": "https://jobicy.com/jobs/2-designer",
                "jobTitle": "Designer",
                "companyName": "Acme",
                "jobType": []
            }
        ]
    }"#;

    #[test]
    fn parses_sample_jobs_and_maps_them() {
        let parsed: JobicyResponse = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(parsed.jobs.len(), 2);
        let jobs: Vec<MarketJob> = parsed.jobs.into_iter().map(MarketJob::from).collect();

        assert_eq!(jobs[0].id, "165371");
        assert_eq!(jobs[0].title, "Rust Engineer");
        assert_eq!(jobs[0].company, "Kotko");
        assert_eq!(jobs[0].location, "Germany");
        assert_eq!(jobs[0].level, "Senior");
        assert_eq!(jobs[0].job_type, "Full-Time, Remote");
        assert_eq!(jobs[0].salary.as_deref(), Some("EUR 107500-143500 yearly"));
        assert_eq!(
            jobs[0].url,
            "https://jobicy.com/jobs/165371-manager-security-engineering"
        );
        assert_eq!(jobs[0].published_at, "2026-12-02T05:12:17+00:00");

        assert_eq!(jobs[1].id, "2");
        assert_eq!(jobs[1].location, "");
        assert_eq!(jobs[1].level, "");
        assert_eq!(jobs[1].job_type, "");
        assert_eq!(jobs[1].published_at, "");
        assert_eq!(jobs[1].salary, None);
    }

    #[test]
    fn salary_keeps_only_the_parts_that_exist() {
        assert_eq!(
            format_salary(Some(10), None, Some("USD"), None).as_deref(),
            Some("USD from 10")
        );
        assert_eq!(
            format_salary(None, Some(20), None, Some("hourly")).as_deref(),
            Some("up to 20 hourly")
        );
        assert_eq!(format_salary(None, None, Some("USD"), Some("yearly")), None);
    }
}
