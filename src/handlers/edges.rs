use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use time::OffsetDateTime;
use uuid::Uuid;
// use std::collections::HashMap;
use serde::Deserialize;

use crate::{
    errors::{ApiError, ApiResult},
    models::{
        CreateEdgeRequest, Edge, EdgeResponse, EdgesResponse, ErrorResponse, GraphResponse,
        StringResponse,
    },
    AppState,
};

#[derive(Deserialize)]
pub struct EdgeQuery {
    relationship_type: Option<String>,
}

/// Create a new edge between two nodes
#[utoipa::path(
    post,
    path = "/api/edges",
    tag = "edges",
    request_body = CreateEdgeRequest,
    responses(
        (status = 201, description = "Edge created successfully", body = EdgeResponse),
        (status = 400, description = "Bad request - validation failed or edge already exists", body = ErrorResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "One or both nodes not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn create_edge(
    State(state): State<AppState>,
    Json(payload): Json<CreateEdgeRequest>,
) -> ApiResult<(StatusCode, Json<GraphResponse<Edge>>)> {
    // Validate input
    if payload.relationship_type.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Relationship type cannot be empty".to_string(),
        ));
    }

    // Check if both nodes exist
    if state.db.get_node(payload.from_id).await?.is_none() {
        return Err(ApiError::NotFound(format!(
            "Source node with id {} not found",
            payload.from_id
        )));
    }

    if state.db.get_node(payload.to_id).await?.is_none() {
        return Err(ApiError::NotFound(format!(
            "Target node with id {} not found",
            payload.to_id
        )));
    }

    // Check if edge already exists
    if let Some(_) = state
        .db
        .get_edge(payload.from_id, payload.to_id, &payload.relationship_type)
        .await?
    {
        return Err(ApiError::BadRequest(format!(
            "Edge with relationship type '{}' already exists between nodes {} and {}",
            payload.relationship_type, payload.from_id, payload.to_id
        )));
    }

    let now = OffsetDateTime::now_utc();
    let edge = Edge {
        from_id: payload.from_id,
        to_id: payload.to_id,
        relationship_type: payload.relationship_type,
        properties: payload.properties.unwrap_or_default(),
        created_at: now,
        updated_at: now,
    };

    state.db.create_edge(&edge).await?;

    Ok((
        StatusCode::CREATED,
        Json(GraphResponse::success(edge)),
    ))
}

/// Get an edge between two nodes by relationship type
#[utoipa::path(
    get,
    path = "/api/edges/{from_id}/{to_id}",
    tag = "edges",
    params(
        ("from_id" = Uuid, Path, description = "Source node UUID"),
        ("to_id" = Uuid, Path, description = "Target node UUID"),
        ("relationship_type" = String, Query, description = "Type of relationship")
    ),
    responses(
        (status = 200, description = "Edge found", body = EdgeResponse),
        (status = 400, description = "Bad request - missing relationship_type parameter", body = ErrorResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Edge not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn get_edge(
    State(state): State<AppState>,
    Path((from_id, to_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<EdgeQuery>,
) -> ApiResult<Json<GraphResponse<Edge>>> {
    let relationship_type = params.relationship_type.ok_or_else(|| {
        ApiError::BadRequest("relationship_type query parameter is required".to_string())
    })?;

    match state
        .db
        .get_edge(from_id, to_id, &relationship_type)
        .await?
    {
        Some(edge) => Ok(Json(GraphResponse::success(edge))),
        None => Err(ApiError::NotFound(format!(
            "Edge with relationship type '{}' not found between nodes {} and {}",
            relationship_type, from_id, to_id
        ))),
    }
}

/// List all edges in the graph
#[utoipa::path(
    get,
    path = "/api/edges",
    tag = "edges",
    responses(
        (status = 200, description = "List of edges", body = EdgesResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn list_edges(
    State(state): State<AppState>,
) -> ApiResult<Json<GraphResponse<Vec<Edge>>>> {
    // This is a simplified implementation that gets all edges
    // In a production system, you might want to paginate this
    let nodes = state.db.list_nodes().await?;
    let mut all_edges = Vec::new();

    for node in nodes {
        let outgoing_edges = state.db.get_outgoing_edges(node.id).await?;
        all_edges.extend(outgoing_edges);
    }

    Ok(Json(GraphResponse::success(all_edges)))
}

/// Delete an edge between two nodes
#[utoipa::path(
    delete,
    path = "/api/edges/{from_id}/{to_id}",
    tag = "edges",
    params(
        ("from_id" = Uuid, Path, description = "Source node UUID"),
        ("to_id" = Uuid, Path, description = "Target node UUID"),
        ("relationship_type" = String, Query, description = "Type of relationship")
    ),
    responses(
        (status = 200, description = "Edge deleted successfully", body = StringResponse),
        (status = 400, description = "Bad request - missing relationship_type parameter", body = ErrorResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Edge not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn delete_edge(
    State(state): State<AppState>,
    Path((from_id, to_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<EdgeQuery>,
) -> ApiResult<Json<GraphResponse<String>>> {
    let relationship_type = params.relationship_type.ok_or_else(|| {
        ApiError::BadRequest("relationship_type query parameter is required".to_string())
    })?;

    // Check if edge exists first
    if state
        .db
        .get_edge(from_id, to_id, &relationship_type)
        .await?
        .is_none()
    {
        return Err(ApiError::NotFound(format!(
            "Edge with relationship type '{}' not found between nodes {} and {}",
            relationship_type, from_id, to_id
        )));
    }

    state
        .db
        .delete_edge(from_id, to_id, &relationship_type)
        .await?;

    Ok(Json(GraphResponse::success(format!(
        "Edge with relationship type '{}' deleted successfully between nodes {} and {}",
        relationship_type, from_id, to_id
    ))))
}

/// Get all outgoing edges from a node
#[utoipa::path(
    get,
    path = "/api/nodes/{id}/outgoing",
    tag = "graph",
    params(
        ("id" = Uuid, Path, description = "Node UUID")
    ),
    responses(
        (status = 200, description = "List of outgoing edges", body = EdgesResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Node not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn get_outgoing_edges(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<GraphResponse<Vec<Edge>>>> {
    // Check if node exists
    if state.db.get_node(id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Node with id {} not found", id)));
    }

    let edges = state.db.get_outgoing_edges(id).await?;
    Ok(Json(GraphResponse::success(edges)))
}

/// Get all incoming edges to a node
#[utoipa::path(
    get,
    path = "/api/nodes/{id}/incoming",
    tag = "graph",
    params(
        ("id" = Uuid, Path, description = "Node UUID")
    ),
    responses(
        (status = 200, description = "List of incoming edges", body = EdgesResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Node not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn get_incoming_edges(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<GraphResponse<Vec<Edge>>>> {
    // Check if node exists
    if state.db.get_node(id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Node with id {} not found", id)));
    }

    let edges = state.db.get_incoming_edges(id).await?;
    Ok(Json(GraphResponse::success(edges)))
}
