mod errors;
mod handlers;
mod middlewares;
mod models;

use crate::internal::core::interfaces::inner::VotingService;
use axum::middleware::{self};
use handlers::voting_service::{self};
use std::sync::Arc;
use tower_http::trace::{self, TraceLayer};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi()]
struct ApiDoc;

pub struct RestServer {
    voting_svc: Arc<dyn VotingService + Send + Sync>,
}

impl RestServer {
    pub fn new(
        voting_svc: Arc<dyn VotingService + Send + Sync>,
    ) -> Self {
        RestServer {
            voting_svc,
        }
    }
    pub async fn run(self: Arc<Self>) -> std::io::Result<()> {
        let voting_service = OpenApiRouter::new()
            .routes(routes!(voting_service::add_candidate))
            .routes(routes!(voting_service::get_candidates))
            .routes(routes!(voting_service::vote))
            .routes(routes!(voting_service::get_winner));

        let api_v1 = OpenApiRouter::new().nest("/voting/v1", voting_service);

        let api = OpenApiRouter::new().nest("/v1", api_v1);

        let (r, a) = OpenApiRouter::with_openapi(ApiDoc::openapi())
            .nest("/api", api)
            .split_for_parts();

        let router = r
            .layer(
                TraceLayer::new_for_http()
                    .make_span_with(trace::DefaultMakeSpan::new().level(tracing::Level::INFO))
                    .on_response(trace::DefaultOnResponse::new().level(tracing::Level::INFO)),
            )
            .layer(middleware::from_fn(middlewares::errors::error_handler))
            .with_state(Arc::clone(&self))
            .merge(SwaggerUi::new("/swagger-ui").url("/apidoc/openapi.json", a));

        let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
        tracing::info!("listening server on {}", listener.local_addr().unwrap());
        axum::serve(listener, router).await
    }
}
