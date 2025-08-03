use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;
use serde::Deserialize;

use crate::{
    models::{Edge, CreateEdgeRequest, GraphResponse},
    errors::{ApiError, ApiResult},
    AppState,
};

#[derive(Deserialize)]
pub struct EdgeQuery {
    relationship_type: Option<String>,
}

pub async fn create_edge(
    State(state): State<AppState>,
    Json(payload): Json<CreateEdgeRequest>,
) -> ApiResult<Json<GraphResponse<Edge>>> {
    // Validate input
    if payload.relationship_type.trim().is_empty() {
        return Err(ApiError::ValidationError("Relationship type cannot be empty".to_string()));
    }

    // Check if both nodes exist
    if state.db.get_node(payload.from_id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Source node with id {} not found", payload.from_id)));
    }

    if state.db.get_node(payload.to_id).await?.is_none() {
        return Err(ApiError::NotFound(format!("Target node with id {} not found", payload.to_id)));
    }

    // Check if edge already exists
    if let Some(_) = state.db.get_edge(payload.from_id, payload.to_id, &payload.relationship_type).await? {
        return Err(ApiError::BadRequest(format!(
            "Edge with relationship type '{}' already exists between nodes {} and {}",
            payload.relationship_type, payload.from_id, payload.to_id
        )));
    }

    let now = Utc::now();
    let edge = Edge {
        from_id: payload.from_id,
        to_id: payload.to_id,
        relationship_type: payload.relationship_type,
        properties: payload.properties.unwrap_or_default(),
        created_at: now,
        updated_at: now,
    };

    state.db.create_edge(&edge).await?;

    Ok(Json(GraphResponse::success(edge)))
}

pub async fn get_edge(
    State(state): State<AppState>,
    Path((from_id, to_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<EdgeQuery>,
) -> ApiResult<Json<GraphResponse<Edge>>> {
    let relationship_type = params.relationship_type
        .ok_or_else(|| ApiError::BadRequest("relationship_type query parameter is required".to_string()))?;

    match state.db.get_edge(from_id, to_id, &relationship_type).await? {
        Some(edge) => Ok(Json(GraphResponse::success(edge))),
        None => Err(ApiError::NotFound(format!(
            "Edge with relationship type '{}' not found between nodes {} and {}",
            relationship_type, from_id, to_id
        ))),
    }
}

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

pub async fn delete_edge(
    State(state): State<AppState>,
    Path((from_id, to_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<EdgeQuery>,
) -> ApiResult<Json<GraphResponse<String>>> {
    let relationship_type = params.relationship_type
        .ok_or_else(|| ApiError::BadRequest("relationship_type query parameter is required".to_string()))?;

    // Check if edge exists first
    if state.db.get_edge(from_id, to_id, &relationship_type).await?.is_none() {
        return Err(ApiError::NotFound(format!(
            "Edge with relationship type '{}' not found between nodes {} and {}",
            relationship_type, from_id, to_id
        )));
    }

    state.db.delete_edge(from_id, to_id, &relationship_type).await?;

    Ok(Json(GraphResponse::success(format!(
        "Edge with relationship type '{}' deleted successfully between nodes {} and {}",
        relationship_type, from_id, to_id
    ))))
}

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