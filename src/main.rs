use axum::{
    // extract::State,
    // http::StatusCode,
    // response::Json,
    routing::{get, post, delete},
    Router,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tracing::{info, Level};
use tracing_subscriber;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod database;
mod handlers;
mod models;
mod errors;

use database::CassandraClient;
use handlers::{nodes, edges, health};

#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_check,
        nodes::create_node,
        nodes::get_node,
        nodes::list_nodes,
        nodes::delete_node,
        nodes::get_neighbors,
        edges::create_edge,
        edges::get_edge,
        edges::list_edges,
        edges::delete_edge,
        edges::get_outgoing_edges,
        edges::get_incoming_edges,
    ),
    components(
        schemas(
            models::Node,
            models::CreateNodeRequest,
            models::Edge,
            models::CreateEdgeRequest,
            models::GraphResponse<models::Node>,
            models::GraphResponse<Vec<models::Node>>,
            models::GraphResponse<models::Edge>,
            models::GraphResponse<Vec<models::Edge>>,
            models::GraphResponse<String>,
            models::GraphResponse<models::NeighborResponse>,
            models::GraphResponse<models::HealthResponse>,
            models::NeighborResponse,
            models::HealthResponse,
        )
    ),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "nodes", description = "Node management endpoints"),
        (name = "edges", description = "Edge management endpoints"),
        (name = "graph", description = "Graph traversal endpoints")
    ),
    info(
        title = "Rust Cassandra Graph API",
        version = "1.0.0",
        description = "A high-performance graph database API built with Rust, Axum, and Apache Cassandra",
        contact(
            name = "API Support",
            email = "support@example.com"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development server"),
        (url = "https://api.example.com", description = "Production server")
    )
)]
struct ApiDoc;
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<CassandraClient>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting Rust Cassandra Graph API server...");

    // Initialize Cassandra connection
    let cassandra_client = CassandraClient::new().await?;
    
    // Initialize keyspace and tables
    cassandra_client.init_schema().await?;

    let app_state = AppState {
        db: Arc::new(cassandra_client),
    };

    // Build our application with routes
    let app = Router::new()
        .route("/health", get(health::health_check))
        
        // Node routes
        .route("/api/nodes", post(nodes::create_node))
        .route("/api/nodes/:id", get(nodes::get_node))
        .route("/api/nodes", get(nodes::list_nodes))
        .route("/api/nodes/:id", delete(nodes::delete_node))
        
        // Edge routes
        .route("/api/edges", post(edges::create_edge))
        .route("/api/edges/:from_id/:to_id", get(edges::get_edge))
        .route("/api/edges", get(edges::list_edges))
        .route("/api/edges/:from_id/:to_id", delete(edges::delete_edge))
        
        // Graph traversal routes
        .route("/api/nodes/:id/neighbors", get(nodes::get_neighbors))
        .route("/api/nodes/:id/outgoing", get(edges::get_outgoing_edges))
        .route("/api/nodes/:id/incoming", get(edges::get_incoming_edges))
        
        // Swagger UI
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        )

        .layer(CorsLayer::permissive())
        .with_state(app_state);

    // Run the server
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    info!("Server running on http://127.0.0.1:3000");
    info!("Swagger UI available at http://127.0.0.1:3000/swagger-ui");
    
    axum::serve(listener, app).await?;

    Ok(())
}