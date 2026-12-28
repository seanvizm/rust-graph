use axum::{
    extract::{Path, State},
    // http::StatusCode,
    response::Json,
};
use time::OffsetDateTime;
use uuid::Uuid;
// use std::collections::HashMap;

use crate::{
    errors::{ApiError, ApiResult},
    models::{
        CreateNodeRequest, ErrorResponse, GraphResponse, NeighborResponse, NeighborResponseWrapper,
        Node, NodeResponse, NodesResponse, StringResponse,
    },
    AppState,
};

// Create a new node
#[utoipa::path(
    post,
    path = "/api/nodes",
    request_body = CreateNodeRequest,
    responses(
        (status = 201, description = "Node created", body = NodeResponse),
        (status = 400, description = "Invalid input", body = ErrorResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 500, description = "Internal server error",body = ErrorResponse)
    ),
    tag = "nodes",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn create_node(
    State(state): State<AppState>,
    Json(payload): Json<CreateNodeRequest>,
) -> ApiResult<Json<GraphResponse<Node>>> {
    // Validate input
    if payload.label.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Label cannot be empty".to_string(),
        ));
    }

    let now = OffsetDateTime::now_utc();
    let node = Node {
        id: Uuid::new_v4(),
        label: payload.label,
        properties: payload.properties.unwrap_or_default(),
        created_at: now,
        updated_at: now,
    };

    state.db.create_node(&node).await?;

    Ok(Json(GraphResponse::success(node)))
}

// Get a node by ID
#[utoipa::path(
    get,
    path = "/api/nodes/{id}",
    responses(
        (status = 200, description = "Node found", body = NodeResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Node not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "nodes",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn get_node(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<GraphResponse<Node>>> {
    match state.db.get_node(id).await? {
        Some(node) => Ok(Json(GraphResponse::success(node))),
        None => Err(ApiError::NotFound(format!("Node with id {} not found", id))),
    }
}

// List all nodes
#[utoipa::path(
    get,
    path = "/api/nodes",
    responses(
        (status = 200, description = "List of nodes", body = NodesResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "nodes",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn list_nodes(
    State(state): State<AppState>,
) -> ApiResult<Json<GraphResponse<Vec<Node>>>> {
    let nodes = state.db.list_nodes().await?;
    Ok(Json(GraphResponse::success(nodes)))
}

// Delete a node by ID
#[utoipa::path(
    delete,
    path = "/api/nodes/{id}",
    params(
        ("id" = String, Path, description = "Node ID")
    ),
    responses(
        (status = 200, description = "Node deleted successfully", body = StringResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Node not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "nodes",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn delete_node(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<GraphResponse<String>>> {
    // Check if node exists first
    if state.db.get_node(id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Node with id {} not found", id)));
    }

    // Delete all edges connected to this node first
    let outgoing_edges = state.db.get_outgoing_edges(id).await?;
    let incoming_edges = state.db.get_incoming_edges(id).await?;

    // Delete outgoing edges
    for edge in outgoing_edges {
        state
            .db
            .delete_edge(edge.from_id, edge.to_id, &edge.relationship_type)
            .await?;
    }

    // Delete incoming edges
    for edge in incoming_edges {
        state
            .db
            .delete_edge(edge.from_id, edge.to_id, &edge.relationship_type)
            .await?;
    }

    // Delete the node
    state.db.delete_node(id).await?;

    Ok(Json(GraphResponse::success(format!(
        "Node {} deleted successfully",
        id
    ))))
}

#[utoipa::path(
    get,
    path = "/api/nodes/{id}/neighbors",
     params(
        ("id" = String, Path, description = "Node ID")
    ),
    responses(
        (status = 200, description = "List of neighboring nodes and edges", body = NeighborResponseWrapper),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Node not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "graph",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn get_neighbors(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<GraphResponse<NeighborResponse>>> {
    // Check if node exists
    if state.db.get_node(id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Node with id {} not found", id)));
    }

    let outgoing_edges = state.db.get_outgoing_edges(id).await?;
    let incoming_edges = state.db.get_incoming_edges(id).await?;

    let mut neighbor_ids = Vec::new();
    let mut all_edges = Vec::new();

    // Collect neighbor IDs from outgoing edges
    for edge in &outgoing_edges {
        neighbor_ids.push(edge.to_id);
        all_edges.push(edge.clone());
    }

    // Collect neighbor IDs from incoming edges
    for edge in &incoming_edges {
        neighbor_ids.push(edge.from_id);
        all_edges.push(edge.clone());
    }

    // Remove duplicates and get neighbor nodes
    neighbor_ids.sort();
    neighbor_ids.dedup();

    let mut neighbors = Vec::new();
    for neighbor_id in neighbor_ids {
        if let Some(neighbor) = state.db.get_node(neighbor_id).await? {
            neighbors.push(neighbor);
        }
    }

    let response = NeighborResponse {
        neighbors,
        edges: all_edges,
    };

    Ok(Json(GraphResponse::success(response)))
}
