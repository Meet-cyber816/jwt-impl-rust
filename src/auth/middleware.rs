use axum::{extract::FromRequestParts, http::request::Parts};
use jsonwebtoken::{DecodingKey, Validation, decode};
use crate::models::Claims;
use crate::{error::AppError, state::AppState};

#[derive(Debug)]
pub struct AuthUser {
    pub username: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {

        let auth_header = parts.headers
            .get("Authorization")
            .ok_or(AppError::MissingAuthHeader)?
            .to_str()
            .map_err(|_| AppError::InvalidToken)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(AppError::InvalidToken)?;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
            &Validation::default(),
        ).map_err(|_| AppError::InvalidToken)?;

        Ok(AuthUser {
            username: token_data.claims.sub,
        })
    }
}
