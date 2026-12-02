//! `ApiJobMarketController`: keyless remote job search under
//! `/api/v1/job-market`. Routes are defined in `routes::api_job_market`.

use actix_web::web;

use crate::AppState;
use crate::auth_middleware::AuthenticatedUser;
use crate::error::ApiError;
use crate::models::{JobMarketQuery, JobMarketResponse};

/// Searches the Jobicy job market by tag. Any signed-in user may call it.
#[utoipa::path(
    get,
    path = "/api/v1/job-market",
    tag = "ApiJobMarketController",
    params(JobMarketQuery),
    responses(
        (status = 200, description = "Remote jobs from Jobicy", body = JobMarketResponse),
        (status = 400, description = "Query shorter than 2 or longer than 64 characters"),
        (status = 401, description = "Authentication required"),
        (status = 502, description = "Jobicy rejected the search or was not reachable"),
    ),
)]
pub async fn search(
    state: web::Data<AppState>,
    _actor: AuthenticatedUser,
    query: web::Query<JobMarketQuery>,
) -> Result<web::Json<JobMarketResponse>, ApiError> {
    let jobs = state.job_market.search(&query.q, query.count).await?;
    Ok(web::Json(JobMarketResponse {
        source: "jobicy".to_owned(),
        jobs,
    }))
}
