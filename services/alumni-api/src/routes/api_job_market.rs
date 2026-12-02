//! API routes: job market search under `/api/v1/job-market` goes to
//! `ApiJobMarketController`.

use actix_web::web;

use crate::controllers::api_job_market_controller as job_market;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/api/v1/job-market").route(web::get().to(job_market::search)));
}
