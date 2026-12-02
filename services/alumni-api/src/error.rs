use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use thiserror::Error;

use crate::models::ModelError;
use crate::providers::{EmailError, JobMarketError};

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("internal error: {0}")]
    Internal(String),
    #[error("{0}")]
    BadGateway(String),
    #[error("{0}")]
    ServiceUnavailable(String),
}

impl From<ModelError> for ApiError {
    fn from(err: ModelError) -> Self {
        match err {
            ModelError::Invalid(msg) | ModelError::Blocked(msg) => Self::BadRequest(msg.to_owned()),
            ModelError::Unauthenticated(msg) => Self::Unauthorized(msg.to_owned()),
            ModelError::Forbidden(msg) => Self::Forbidden(msg.to_owned()),
            ModelError::NotFound => Self::NotFound,
            ModelError::Duplicate => Self::BadRequest("email already exists".to_owned()),
            ModelError::Internal(msg) => Self::Internal(msg),
        }
    }
}

impl From<EmailError> for ApiError {
    fn from(err: EmailError) -> Self {
        match err {
            EmailError::Invalid(msg) => Self::BadRequest(msg),
            EmailError::NotConfigured(msg) => Self::ServiceUnavailable(msg),
            EmailError::Send(msg) => Self::BadGateway(msg),
        }
    }
}

impl From<JobMarketError> for ApiError {
    fn from(err: JobMarketError) -> Self {
        match err {
            JobMarketError::Invalid(msg) => Self::BadRequest(msg),
            JobMarketError::Upstream(msg) => Self::BadGateway(msg),
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::BadGateway(_) => StatusCode::BAD_GATEWAY,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .json(serde_json::json!({ "error": self.to_string() }))
    }
}
