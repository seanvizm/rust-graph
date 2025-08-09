use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Node {
    /// Unique identifier for the node
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub id: Uuid,
    /// Label/type of the node
    #[schema(example = "Person")]
    pub label: String,
    /// Key-value properties of the node
    #[schema(example = json!({"name": "Sean VizM", "age": "48"}))]
    pub properties: HashMap<String, String>,
    /// Timestamp when the node was created
    pub created_at: DateTime<Utc>,
    /// Timestamp when the node was last updated
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateNodeRequest {
    /// Label/type for the new node
    #[schema(example = "Person")]
    pub label: String,
    /// Optional properties for the node
    #[schema(example = json!({"name": "Sean VizM", "age": "48"}))]
    pub properties: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Edge {
    /// Source node UUID
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub from_id: Uuid,
    /// Target node UUID
    #[schema(example = "6ba7b810-9dad-11d1-80b4-00c04fd430c8")]
    pub to_id: Uuid,
    /// Type of relationship
    #[schema(example = "WORKS_FOR")]
    pub relationship_type: String,
    /// Key-value properties of the edge
    #[schema(example = json!({"position": "Software Engineer", "start_date": "2022-02-08"}))]
    pub properties: HashMap<String, String>,
    /// Timestamp when the edge was created
    pub created_at: DateTime<Utc>,
    /// Timestamp when the edge was last updated
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateEdgeRequest {
    /// Source node UUID
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub from_id: Uuid,
    /// Target node UUID
    #[schema(example = "6ba7b810-9dad-11d1-80b4-00c04fd430c8")]
    pub to_id: Uuid,
    /// Type of relationship
    #[schema(example = "WORKS_FOR")]
    pub relationship_type: String,
    /// Optional properties for the edge
    #[schema(example = json!({"position": "Software Engineer", "start_date": "2022-02-08"}))]
    pub properties: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphResponse<T> {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Response data (present on success)
    pub data: Option<T>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

impl<T> GraphResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    // pub fn error(message: String) -> Self {
    //     Self {
    //         success: false,
    //         data: None,
    //         message: Some(message),
    //     }
    // }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NodeWithEdges {
    /// The node data
    pub node: Node,
    /// Edges going out from this node
    pub outgoing_edges: Vec<Edge>,
    /// Edges coming into this node
    pub incoming_edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NeighborResponse {
    /// List of neighboring nodes
    pub neighbors: Vec<Node>,
    /// List of edges connecting to neighbors
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Overall system status
    #[schema(example = "healthy")]
    pub status: String,
    /// Current timestamp
    pub timestamp: DateTime<Utc>,
    /// Database connection status
    #[schema(example = "connected")]
    pub database: String,
}

// Add serde_json import for examples
// use serde_json::json;