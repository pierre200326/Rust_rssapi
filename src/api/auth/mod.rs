pub mod model;
pub mod service;

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::IntoResponse,
    routing::post,
};

use crate::api::AppState;
use model::{Claims, LoginRequest, LoginResponse, RegisterRequest};
use service::{create_jwt, hash_password, verify_password};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> impl IntoResponse {
    let hashed = match hash_password(&body.password) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let result = sqlx::query!(
        "INSERT INTO users (username, password) VALUES (?, ?)",
        body.username,
        hashed
    )
    .execute(&state.db)
    .await;

    match result {
        Ok(_) => StatusCode::CREATED.into_response(),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            (StatusCode::CONFLICT, "Username already taken").into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn login(State(state): State<AppState>, Json(body): Json<LoginRequest>) -> impl IntoResponse {
    let user = sqlx::query!(
        "SELECT id, password FROM users WHERE username = ?",
        body.username
    )
    .fetch_optional(&state.db)
    .await;

    let user = match user {
        Ok(Some(u)) => u,
        Ok(None) => return (StatusCode::UNAUTHORIZED, "Invalid credentials").into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    match verify_password(&body.password, &user.password) {
        Ok(true) => {}
        _ => return (StatusCode::UNAUTHORIZED, "Invalid credentials").into_response(),
    }

    let user_id = match user.id {
        Some(id) => id,
        None => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    match create_jwt(user_id, &body.username, &state.jwt_secret) {
        Ok(token) => Json(LoginResponse { token }).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

// Middleware — extrait et valide le JWT, injecte les Claims dans les extensions
pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut req: Request,
    next: Next,
) -> impl IntoResponse {
    let token = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    match token {
        Some(t) => match service::decode_jwt(t, &state.jwt_secret) {
            Ok(claims) => {
                req.extensions_mut().insert(claims);
                next.run(req).await.into_response()
            }
            Err(_) => (StatusCode::UNAUTHORIZED, "Invalid token").into_response(),
        },
        None => (StatusCode::UNAUTHORIZED, "Missing token").into_response(),
    }
}

// Helper pour extraire les Claims depuis un handler
pub fn extract_claims(req: &Request) -> Option<&Claims> {
    req.extensions().get::<Claims>()
}
