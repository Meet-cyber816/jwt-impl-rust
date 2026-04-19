use axum::{Json, extract::State, http::StatusCode};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use crate::{auth::middleware::AuthUser, error::AppError, models::*, state::AppState};


pub async fn register(State(state): State<AppState>, Json(payload): Json<AuthRequest>) -> Result<StatusCode, AppError> {
    let mut users = state.users.lock().unwrap();

    if users.contains_key(&payload.username) {
        return Err(AppError::UserExists);
    }

    tracing::info!(username = payload.username, "User registered");
    users.insert(payload.username, payload.password);

    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthRequest>
)    -> Result<Json<AuthResponse>, AppError> {

    let users = state.users.lock().unwrap();

    let stored_password = users.get(&payload.username).ok_or(AppError::InvalidCredentials)?;

    if stored_password != &payload.password {
        return Err(AppError::InvalidCredentials);
    }

    let expiration = Utc::now()
                        .checked_add_signed(Duration::minutes(10))
                        .unwrap()
                        .timestamp() as usize;

    let claims = Claims {
        sub: payload.username,
        exp: expiration
    };

    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(state.jwt_secret.as_bytes()),).map_err(|_| AppError::TokenCreation)?;

    Ok(Json(AuthResponse { token }))
}

pub async fn protected(
    AuthUser { username }: AuthUser
) -> String {
    tracing::info!(username = username, "User logged in");
    format!("Welcome {}, you are authenticated!", username)
}
