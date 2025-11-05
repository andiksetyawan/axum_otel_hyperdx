use crate::models::{ApiResponse, GetUserQuery};
use crate::services::UserService;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;
use tracing::{error, info, instrument};

pub struct AppState {
    pub user_service: UserService,
}

#[instrument(skip(state))]
pub async fn get_user(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetUserQuery>,
) -> impl IntoResponse {
    let user_id = query.user_id;
    info!(user_id, "Received request to get user");

    match state.user_service.get_user_with_sessions(user_id).await {
        Ok((user, sessions)) => {
            info!(
                user_id,
                username = %user.username,
                sessions,
                "Request completed successfully"
            );

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(serde_json::json!({
                        "user": user,
                        "active_sessions": sessions
                    })),
                    error: None,
                }),
            )
        }
        Err(err) => {
            error!(user_id, error = %err, "Request failed");

            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse::<serde_json::Value> {
                    success: false,
                    data: None,
                    error: Some(err),
                }),
            )
        }
    }
}

#[instrument]
pub async fn health_check() -> impl IntoResponse {
    info!("Health check requested");
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "healthy",
            "service": "axum_otel_hyperdx"
        })),
    )
}
