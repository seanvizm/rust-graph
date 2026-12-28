use axum::{
    // extract::State,
    // http::StatusCode,
    // response::Json,
    routing::{get, post, delete},
    Router,
    middleware,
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
mod graph;
mod auth;

use database::CassandraClient;
use handlers::{nodes, edges, health};
use auth::auth_middleware;

#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_check,
        nodes::create_node,
        nodes::get_node,
        nodes::list_nodes,
        nodes::delete_node,
        nodes::get_neighbors,
        nodes::find_path,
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
            models::NodeResponse,
            models::NodesResponse,
            models::EdgeResponse,
            models::EdgesResponse,
            models::NeighborResponse,
            models::GraphPathResponse,
            models::NeighborResponseWrapper,
            models::HealthResponse,
            models::HealthResponseWrapper,
            models::StringResponse,
            models::ErrorResponse,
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
            email = "vizmara@gmail.com"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development server"),
        (url = "https://api.example.com", description = "Production server")
    ),
    modifiers(&SecurityAddon)
)]
struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme, HttpAuthScheme, HttpBuilder};
        
        if let Some(components) = openapi.components.as_mut() {
            // Add API Key security scheme (X-API-Key header)
            components.add_security_scheme(
                "api_key",
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-API-Key"))),
            );
            
            // Add Bearer token security scheme
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("API Key")
                        .build()
                ),
            );
        }
    }
}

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

    // Protected API routes (require authentication)
    let protected_routes = Router::new()
        // Node routes
        .route("/api/nodes", post(nodes::create_node))
        .route("/api/nodes/{id}", get(nodes::get_node))
        .route("/api/nodes", get(nodes::list_nodes))
        .route("/api/nodes/{id}", delete(nodes::delete_node))
        
        // Edge routes
        .route("/api/edges", post(edges::create_edge))
        .route("/api/edges/{from_id}/{to_id}", get(edges::get_edge))
        .route("/api/edges", get(edges::list_edges))
        .route("/api/edges/{from_id}/{to_id}", delete(edges::delete_edge))
        
        // Graph traversal routes
        .route("/api/nodes/{id}/neighbors", get(nodes::get_neighbors))
        .route("/api/nodes/{id}/paths/{target_id}", get(nodes::find_path))
        .route("/api/nodes/{id}/outgoing", get(edges::get_outgoing_edges))
        .route("/api/nodes/{id}/incoming", get(edges::get_incoming_edges))
        .layer(middleware::from_fn(auth_middleware))
        .with_state(app_state.clone());

    // Build our application with routes
    let app = Router::new()
        .route("/health", get(health::health_check))
        .merge(protected_routes)
        
        // Swagger UI (public, no auth required)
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
