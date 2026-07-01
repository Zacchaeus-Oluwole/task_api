use axum::{
    response::{IntoResponse, Response},
    http::StatusCode,
    Json,
};

use serde_json::json;
use validator::ValidationErrors;

#[derive(Debug)]
pub enum AppError {
    ValidationError(ValidationErrors),
    NotFound{ resource: String, id: String },
    InternalError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::ValidationError(errors) => {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    json!({
                        "error": {
                            "code": "VALIDATION_ERROR",
                            "message": "Validation failed",
                            "details": errors.field_errors()
                        }
                    })
                )
            }
            AppError::NotFound { resource, id } => {
                (
                    StatusCode::NOT_FOUND,
                    json!({
                        "error": {
                            "code": "NOT_FOUND",
                            "message": format!("{resource} with id {id} not found")
                        }
                    })
                )
            }

            AppError::InternalError(msg) => {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({
                        "error": {
                            "code": "INTERNAL_SERVER_ERROR",
                            "message": msg
                        }
                    })
                )
            }
        };
        (status, Json(error_message)).into_response()
    }
}

impl From<ValidationErrors> for AppError {
    fn from(err: ValidationErrors) -> Self {
        AppError::ValidationError(err)
    }
}

pub type AppResult<T> = Result<T, AppError>;