use axum::{http:: StatusCode, response::IntoResponse};

pub enum AppError {
    UserExists,
    InvalidCredentials,
    MissingAuthHeader,
    InvalidToken,
    TokenCreation,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, msg) = match self {
            AppError::UserExists => (StatusCode::BAD_REQUEST, "User already exists"),
            AppError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "Invalid credentials"),
            AppError::MissingAuthHeader => (StatusCode::UNAUTHORIZED, "Missing auth header"),
            AppError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AppError::TokenCreation => (StatusCode::INTERNAL_SERVER_ERROR, "Token creation failed"),
        };

        (status, msg).into_response()
    }
}
