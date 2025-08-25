use crate::internal::adapters::handlers::rest_server::errors::AppError;
use crate::internal::adapters::handlers::rest_server::models::generic::SuccessResponse;
use crate::internal::adapters::handlers::rest_server::models::voting::{
    AddCandidateBody, CandidateResponse, VoteBody, WinnerResponse,
};
use crate::internal::adapters::handlers::rest_server::RestServer;
use crate::internal::core::domain::{CandidateName};
use axum::extract::{Json, State};
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/candidates",
    responses(
        (status = OK, body = SuccessResponse),
        (status = 400, body = ())
    ),
    request_body(content = AddCandidateBody),
    tag = "voting"
)]
pub async fn add_candidate(
    State(state): State<Arc<RestServer>>,
    Json(body): Json<AddCandidateBody>,
) -> Result<Json<SuccessResponse>, AppError> {
    state
        .voting_svc
        .add_candidate(CandidateName::from(body.name))
        .await?;
    Ok(Json(SuccessResponse {}))
}

#[utoipa::path(
    get,
    path = "/candidates",
    responses(
        (status = OK, body = Vec<CandidateResponse>),
        (status = 400, body = ())
    ),
    tag = "voting"
)]
pub async fn get_candidates(
    State(state): State<Arc<RestServer>>,
) -> Result<Json<Vec<CandidateResponse>>, AppError> {
    let candidates = state.voting_svc.get_candidates().await?;
    let resp = candidates.into_iter().map(|x| x.into()).collect();
    Ok(Json(resp))
}

#[utoipa::path(
    post,
    path = "/vote",
    responses(
        (status = OK, body = SuccessResponse),
        (status = 400, body = ())
    ),
    request_body(content = VoteBody),
    tag = "voting"
)]
pub async fn vote(
    State(state): State<Arc<RestServer>>,
    Json(body): Json<VoteBody>,
) -> Result<Json<SuccessResponse>, AppError> {
    state.voting_svc.vote(body.into()).await?;
    Ok(Json(SuccessResponse {}))
}

#[utoipa::path(
    get,
    path = "/winner",
    responses(
        (status = OK, body = WinnerResponse),
        (status = 400, body = ())
    ),
    tag = "voting"
)]
pub async fn get_winner(
    State(state): State<Arc<RestServer>>,
) -> Result<Json<WinnerResponse>, AppError> {
    Ok(Json(state.voting_svc.get_winner().await?.into()))
}
