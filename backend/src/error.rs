use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("project not found")]
    NotFound,
    #[error("invalid project")]
    Validation(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Internal(#[from] serde_json::Error),
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Projekt nie został znaleziony.",
            ),
            Self::Validation(reason) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "error": { "code": "invalid_project", "message": reason }
                    })),
                )
                    .into_response();
            }
            Self::Database(error) => {
                tracing::error!(error = %error, "database operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Wystąpił błąd serwera.",
                )
            }
            Self::Internal(error) => {
                tracing::error!(error = %error, "internal data processing failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Wystąpił błąd serwera.",
                )
            }
        };
        (
            status,
            Json(serde_json::json!({ "error": ErrorBody { code, message } })),
        )
            .into_response()
    }
}
