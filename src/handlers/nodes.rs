use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use time::OffsetDateTime;
use uuid::Uuid;
// use std::collections::HashMap;

use crate::{
    errors::{ApiError, ApiResult},
    graph::{BoundedPathSearch, PathSearchError, TraversalDirection},
    models::{
        CreateNodeRequest, ErrorResponse, GraphPathResponse, GraphResponse, NeighborResponse,
        NeighborResponseWrapper, Node, NodeResponse, NodesResponse, StringResponse,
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
) -> ApiResult<(StatusCode, Json<GraphResponse<Node>>)> {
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

    Ok((
        StatusCode::CREATED,
        Json(GraphResponse::success(node)),
    ))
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

#[derive(Debug, Deserialize)]
pub struct PathQuery {
    max_depth: Option<usize>,
    direction: Option<String>,
    relationship_type: Option<String>,
}

/// Find the shortest bounded path between two nodes.
#[utoipa::path(
    get,
    path = "/api/nodes/{id}/paths/{target_id}",
    params(
        ("id" = Uuid, Path, description = "Source node UUID"),
        ("target_id" = Uuid, Path, description = "Target node UUID"),
        ("max_depth" = Option<usize>, Query, description = "Maximum number of edges to traverse (default 3, maximum 5)"),
        ("direction" = Option<String>, Query, description = "Traversal direction: outgoing, incoming, or both (default outgoing)"),
        ("relationship_type" = Option<String>, Query, description = "Only traverse edges with this relationship type")
    ),
    responses(
        (status = 200, description = "Shortest path found", body = GraphPathResponse),
        (status = 400, description = "Invalid traversal options", body = ErrorResponse),
        (status = 401, description = "Unauthorized - Invalid or missing API key", body = ErrorResponse),
        (status = 404, description = "Source, target, or connecting path not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "graph",
    security(
        ("api_key" = []),
        ("bearer_auth" = [])
    )
)]
pub async fn find_path(
    State(state): State<AppState>,
    Path((source_id, target_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<PathQuery>,
) -> ApiResult<Json<GraphResponse<GraphPathResponse>>> {
    const DEFAULT_MAX_DEPTH: usize = 3;
    const MAX_DEPTH: usize = 5;
    let max_depth = params.max_depth.unwrap_or(DEFAULT_MAX_DEPTH);
    if !(1..=MAX_DEPTH).contains(&max_depth) {
        return Err(ApiError::ValidationError(format!(
            "max_depth must be between 1 and {MAX_DEPTH}"
        )));
    }

    let direction = params
        .direction
        .as_deref()
        .unwrap_or("outgoing");
    let direction = TraversalDirection::parse(direction).ok_or_else(|| {
        ApiError::ValidationError("direction must be outgoing, incoming, or both".to_string())
    })?;

    let source = state
        .db
        .get_node(source_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Source node {source_id} not found")))?;
    let target = state
        .db
        .get_node(target_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Target node {target_id} not found")))?;

    if source_id == target_id {
        return Ok(Json(GraphResponse::success(GraphPathResponse {
            depth: 0,
            nodes: vec![source],
            edges: Vec::new(),
        })));
    }

    // Breadth-first search returns the shortest path. Each queue entry stores
    // the traversal node sequence and the corresponding edge sequence.
    let mut search = BoundedPathSearch::new(
        source_id,
        target_id,
        max_depth,
        direction,
        params.relationship_type,
    );
    let mut found_path = None;

    while let Some(frontier) = search.next_frontier() {
        let mut candidates = Vec::new();
        if direction == TraversalDirection::Outgoing || direction == TraversalDirection::Both {
            candidates.extend(state.db.get_outgoing_edges(frontier.node_id).await?);
        }
        if direction == TraversalDirection::Incoming || direction == TraversalDirection::Both {
            candidates.extend(state.db.get_incoming_edges(frontier.node_id).await?);
        }

        match search.expand(frontier, candidates) {
            Ok(Some(path)) => {
                found_path = Some(path);
                break;
            }
            Ok(None) => {}
            Err(PathSearchError::VisitedNodeLimit) => {
                return Err(ApiError::ValidationError(
                    "Traversal reached the 1000-node safety limit; narrow the relationship type or direction".to_string(),
                ));
            }
        }
    }

    let path = found_path.ok_or_else(|| {
        ApiError::NotFound(format!(
            "No path found from {source_id} to {target_id} within {max_depth} edges"
        ))
    })?;

    let mut nodes = vec![source];
    let mut edges = Vec::with_capacity(path.len());
    for (node_id, edge) in path {
        let node = state
            .db
            .get_node(node_id)
            .await?
            .ok_or_else(|| ApiError::NotFound(format!("Node {node_id} disappeared during traversal")))?;
        nodes.push(node);
        edges.push(edge);
    }

    // The target lookup above confirms the node exists before traversal. Keep
    // the response sequence from the BFS and avoid another database read.
    debug_assert_eq!(nodes.last().map(|node| node.id), Some(target.id));

    Ok(Json(GraphResponse::success(GraphPathResponse {
        depth: edges.len(),
        nodes,
        edges,
    })))
}
