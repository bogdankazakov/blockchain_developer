use crate::internal::adapters::handlers::rest_server::errors::ErrorMessage;
use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::IntoResponse;
use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
struct RequestInfo {
    path: String,
    method: String,
    status_code: u16,
}
#[derive(Serialize)]
pub struct ErrorResponse {
    error_id: String,
    error: String,
    details: String,
    request: RequestInfo,
}

pub async fn error_handler(req: Request, next: Next) -> impl IntoResponse {
    let path = if let Some(matched_path) = req.extensions().get::<MatchedPath>() {
        matched_path.as_str().to_owned()
    } else {
        req.uri().path().to_owned()
    };
    let method = req.method().clone();

    let mut resp = next.run(req).await;

    let status = resp.status();
    if status.as_u16() >= 400 {
        if let Some(error_message) = resp.extensions_mut().remove::<ErrorMessage>() {
            tracing::error!(%error_message.private);

            let error_resp = ErrorResponse {
                error_id: uuid::Uuid::new_v4().to_string(),
                error: error_message.public.clone(),
                details: error_message.public,
                request: RequestInfo {
                    path: path,
                    method: method.to_string(),
                    status_code: resp.status().as_u16(),
                },
            };

            return (status, Json(error_resp)).into_response();
        }
    }

    resp
}
