use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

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
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Timestamp when the node was last updated
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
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
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Timestamp when the edge was last updated
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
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
pub struct GraphResponse<T: Serialize> {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Response data (present on success)
    pub data: Option<T>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

impl<T: Serialize> GraphResponse<T> {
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
pub struct NeighborResponse {
    /// List of neighboring nodes
    pub neighbors: Vec<Node>,
    /// List of edges connecting to neighbors
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphPathResponse {
    /// Number of edges in the path
    pub depth: usize,
    /// Nodes ordered from the requested source to the target
    pub nodes: Vec<Node>,
    /// Edges ordered along the path
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Overall system status
    #[schema(example = "healthy")]
    pub status: String,
    /// Current timestamp
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    /// Database connection status
    #[schema(example = "connected")]
    pub database: String,
}

// Add serde_json import for examples
// use serde_json::json;

// Specific response types for OpenAPI documentation
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NodeResponse {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Node data (present on success)
    pub data: Option<Node>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NodesResponse {
    /// Indicates if the operation was successful
    pub success: bool,
    /// List of nodes (present on success)
    pub data: Option<Vec<Node>>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EdgeResponse {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Edge data (present on success)
    pub data: Option<Edge>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EdgesResponse {
    /// Indicates if the operation was successful
    pub success: bool,
    /// List of edges (present on success)
    pub data: Option<Vec<Edge>>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NeighborResponseWrapper {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Neighbor data (present on success)
    pub data: Option<NeighborResponse>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponseWrapper {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Health data (present on success)
    pub data: Option<HealthResponse>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StringResponse {
    /// Indicates if the operation was successful
    pub success: bool,
    /// String message (present on success)
    pub data: Option<String>,
    /// Error message (present on failure)
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// Always false for error responses
    #[schema(example = "false")]
    pub success: bool,
    /// Error message
    pub error: String,
}
