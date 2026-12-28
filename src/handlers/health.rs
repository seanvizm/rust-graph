use axum::{extract::State, response::Json};
use time::OffsetDateTime;
use utoipa;

use crate::{
    errors::ApiResult,
    models::{ErrorResponse, GraphResponse, HealthResponse, HealthResponseWrapper},
    AppState,
};

/// Check the health status of the API and database connection
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Health check successful", body = HealthResponseWrapper),
        (status = 500, description = "Health check failed", body = ErrorResponse)
    )
)]
pub async fn health_check(
    State(state): State<AppState>,
) -> ApiResult<Json<GraphResponse<HealthResponse>>> {
    // Try to perform a health check query to verify database connectivity
    let database_status = match state.db.health_check().await {
        Ok(_) => "connected",
        Err(_) => "disconnected",
    };

    let health = HealthResponse {
        status: if database_status == "connected" {
            "healthy"
        } else {
            "unhealthy"
        }
        .to_string(),
        timestamp: OffsetDateTime::now_utc(),
        database: database_status.to_string(),
    };

    Ok(Json(GraphResponse::success(health)))
}
