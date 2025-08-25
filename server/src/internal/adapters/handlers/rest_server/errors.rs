use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct ErrorMessage {
    pub public: String,
    pub private: String,
}
pub enum AppError {
    Generic(anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, public_message, message) = match self {
            AppError::Generic(err) => {
                let mut source = String::new();
                if let Some(msg) = err.source() {
                    source = format!(" [{}]", msg);
                }
                let err_with_source = err.to_string() + source.as_str();

                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    err.to_string(),
                    err_with_source,
                )
            }
        };

        let mut resp = (status, "").into_response();
        resp.extensions_mut().insert(ErrorMessage {
            private: message,
            public: public_message,
        });
        resp
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        Self::Generic(error.into())
    }
}

