use axum::{
    extract::State,
    response::Json,
};
use chrono::Utc;

use crate::{
    models::{HealthResponse, GraphResponse},
    errors::ApiResult,
    AppState,
};

pub async fn health_check(
    State(state): State<AppState>,
) -> ApiResult<Json<GraphResponse<HealthResponse>>> {
    // Try to perform a simple query to check database connectivity
    let database_status = match state.db.list_nodes().await {
        Ok(_) => "connected",
        Err(_) => "disconnected",
    };

    let health = HealthResponse {
        status: "healthy".to_string(),
        timestamp: Utc::now(),
        database: database_status.to_string(),
    };

    Ok(Json(GraphResponse::success(health)))
}