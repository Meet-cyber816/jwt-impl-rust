use std::{collections::HashMap, sync::{Arc, Mutex}};
use axum::{Router, routing::{get, post}};
mod state;
mod auth;
mod error;
use state::AppState;
mod models;
use auth::{handlers::{register,login, protected}};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    
    let state = AppState {
        users: Arc::new(Mutex::new(HashMap::new())),
        jwt_secret: "super_secret_key".to_string()
    };

    let app = Router::new()
                    .route("/register", post(register))
                    .route("/login", post(login))
                    .route("/protected", get(protected))
                    .with_state(state);

    let addr = "127.0.0.1:3300";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Starting Server at http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}
