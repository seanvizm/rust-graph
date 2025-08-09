use scylla::{Session, SessionBuilder, IntoTypedRows, FromRow};
// use scylla::transport::errors::{QueryError, NewSessionError};
use scylla::prepared_statement::PreparedStatement;
// use scylla::frame::value::ValueList;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tracing::{info, error, warn};
use serde_json;
use crate::models::{Node, Edge};
use crate::errors::DatabaseError;

pub struct CassandraClient {
    session: Session,
    // Prepared statements for better performance
    create_node_stmt: PreparedStatement,
    get_node_stmt: PreparedStatement,
    list_nodes_stmt: PreparedStatement,
    delete_node_stmt: PreparedStatement,
    create_edge_stmt: PreparedStatement,
    get_edge_stmt: PreparedStatement,
    delete_edge_stmt: PreparedStatement,
    get_outgoing_edges_stmt: PreparedStatement,
    get_incoming_edges_stmt: PreparedStatement,
}

#[derive(FromRow)]
struct NodeRow {
    id: Uuid,
    label: String,
    properties: String, // JSON string
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct EdgeRow {
    from_id: Uuid,
    to_id: Uuid,
    relationship_type: String,
    properties: String, // JSON string
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl CassandraClient {
    pub async fn new() -> Result<Self, DatabaseError> {
        let contact_points = std::env::var("CASSANDRA_CONTACT_POINTS")
            .unwrap_or_else(|_| "127.0.0.1:9042".to_string());

        info!("Connecting to Cassandra/ScyllaDB at: {}", contact_points);

        let session = SessionBuilder::new()
            .known_node(&contact_points)
            .compression(Some(scylla::transport::Compression::Snappy))
            .build()
            .await
            .map_err(DatabaseError::from)?;

        info!("Connected to Cassandra/ScyllaDB cluster");

        // Initialize schema first
        Self::init_schema_static(&session).await?;

        // Prepare all statements
        let create_node_stmt = session
            .prepare("INSERT INTO nodes (id, label, properties, created_at, updated_at) VALUES (?, ?, ?, ?, ?)")
            .await
            .map_err(DatabaseError::from)?;

        let get_node_stmt = session
            .prepare("SELECT id, label, properties, created_at, updated_at FROM nodes WHERE id = ?")
            .await
            .map_err(DatabaseError::from)?;

        let list_nodes_stmt = session
            .prepare("SELECT id, label, properties, created_at, updated_at FROM nodes")
            .await
            .map_err(DatabaseError::from)?;

        let delete_node_stmt = session
            .prepare("DELETE FROM nodes WHERE id = ?")
            .await
            .map_err(DatabaseError::from)?;

        let create_edge_stmt = session
            .prepare("INSERT INTO edges (from_id, to_id, relationship_type, properties, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)")
            .await
            .map_err(DatabaseError::from)?;

        let get_edge_stmt = session
            .prepare("SELECT from_id, to_id, relationship_type, properties, created_at, updated_at FROM edges WHERE from_id = ? AND to_id = ? AND relationship_type = ?")
            .await
            .map_err(DatabaseError::from)?;

        let delete_edge_stmt = session
            .prepare("DELETE FROM edges WHERE from_id = ? AND to_id = ? AND relationship_type = ?")
            .await
            .map_err(DatabaseError::from)?;

        let get_outgoing_edges_stmt = session
            .prepare("SELECT from_id, to_id, relationship_type, properties, created_at, updated_at FROM edges WHERE from_id = ?")
            .await
            .map_err(DatabaseError::from)?;

        let get_incoming_edges_stmt = session
            .prepare("SELECT from_id, to_id, relationship_type, properties, created_at, updated_at FROM edges WHERE to_id = ?")
            .await
            .map_err(DatabaseError::from)?;

        Ok(Self {
            session,
            create_node_stmt,
            get_node_stmt,
            list_nodes_stmt,
            delete_node_stmt,
            create_edge_stmt,
            get_edge_stmt,
            delete_edge_stmt,
            get_outgoing_edges_stmt,
            get_incoming_edges_stmt,
        })
    }

    async fn init_schema_static(session: &Session) -> Result<(), DatabaseError> {
        // Create keyspace
        let create_keyspace = "
            CREATE KEYSPACE IF NOT EXISTS graph_db 
            WITH REPLICATION = {
                'class': 'SimpleStrategy',
                'replication_factor': 1
            }
        ";
        
        session.query(create_keyspace, ()).await
            .map_err(DatabaseError::from)?;

        // Use the keyspace
        session.use_keyspace("graph_db", false).await
            .map_err(DatabaseError::from)?;

        // Create nodes table
        let create_nodes_table = "
            CREATE TABLE IF NOT EXISTS nodes (
                id UUID PRIMARY KEY,
                label TEXT,
                properties MAP<TEXT, TEXT>,
                created_at TIMESTAMP,
                updated_at TIMESTAMP
            )
        ";
        
        session.query(create_nodes_table, ()).await
            .map_err(DatabaseError::from)?;

        // Create edges table
        let create_edges_table = "
            CREATE TABLE IF NOT EXISTS edges (
                from_id UUID,
                to_id UUID,
                relationship_type TEXT,
                properties MAP<TEXT, TEXT>,
                created_at TIMESTAMP,
                updated_at TIMESTAMP,
                PRIMARY KEY (from_id, to_id, relationship_type)
            )
        ";
        
        session.query(create_edges_table, ()).await
            .map_err(DatabaseError::from)?;

        // Create index for incoming edges lookup
        let create_incoming_edges_index = "
            CREATE INDEX IF NOT EXISTS edges_to_id_idx ON edges (to_id)
        ";
        
        session.query(create_incoming_edges_index, ()).await
            .map_err(DatabaseError::from)?;

        // Create index for edges by relationship type
        let create_relationship_index = "
            CREATE INDEX IF NOT EXISTS edges_relationship_type_idx ON edges (relationship_type)
        ";
        
        session.query(create_relationship_index, ()).await
            .map_err(DatabaseError::from)?;

        info!("Database schema initialized");
        Ok(())
    }

    pub async fn init_schema(&self) -> Result<(), DatabaseError> {
        // Schema is already initialized in new(), this is kept for API compatibility
        Ok(())
    }

    // Node operations
    pub async fn create_node(&self, node: &Node) -> Result<(), DatabaseError> {
        let properties_json = serde_json::to_string(&node.properties)
            .map_err(DatabaseError::from)?;

        let values = (
            node.id,
            &node.label,
            properties_json,
            node.created_at,
            node.updated_at,
        );

        self.session
            .execute(&self.create_node_stmt, values)
            .await
            .map_err(DatabaseError::from)?;

        Ok(())
    }

    pub async fn get_node(&self, id: Uuid) -> Result<Option<Node>, DatabaseError> {
        let result = self.session
            .execute(&self.get_node_stmt, (id,))
            .await
            .map_err(DatabaseError::from)?;

        if let Some(rows) = result.rows {
            if let Some(row) = rows.into_typed::<NodeRow>().next() {
                let node_row = row.map_err(|e| {
                    error!("Failed to parse node row: {}", e);
                    DatabaseError::InvalidColumnType
                })?;

                let properties: HashMap<String, String> = 
                    serde_json::from_str(&node_row.properties)
                        .map_err(DatabaseError::from)?;

                return Ok(Some(Node {
                    id: node_row.id,
                    label: node_row.label,
                    properties,
                    created_at: node_row.created_at,
                    updated_at: node_row.updated_at,
                }));
            }
        }

        Ok(None)
    }

    pub async fn list_nodes(&self) -> Result<Vec<Node>, DatabaseError> {
        let result = self.session
            .execute(&self.list_nodes_stmt, ())
            .await
            .map_err(DatabaseError::from)?;

        let mut nodes = Vec::new();

        if let Some(rows) = result.rows {
            for row in rows.into_typed::<NodeRow>() {
                let node_row = row.map_err(|e| {
                    error!("Failed to parse node row: {}", e);
                    DatabaseError::InvalidColumnType
                })?;

                let properties: HashMap<String, String> = 
                    serde_json::from_str(&node_row.properties)
                        .map_err(DatabaseError::from)?;

                nodes.push(Node {
                    id: node_row.id,
                    label: node_row.label,
                    properties,
                    created_at: node_row.created_at,
                    updated_at: node_row.updated_at,
                });
            }
        }

        Ok(nodes)
    }

    pub async fn delete_node(&self, id: Uuid) -> Result<bool, DatabaseError> {
        self.session
            .execute(&self.delete_node_stmt, (id,))
            .await
            .map_err(DatabaseError::from)?;

        Ok(true)
    }

    // Edge operations
    pub async fn create_edge(&self, edge: &Edge) -> Result<(), DatabaseError> {
        let properties_json = serde_json::to_string(&edge.properties)
            .map_err(DatabaseError::from)?;

        let values = (
            edge.from_id,
            edge.to_id,
            &edge.relationship_type,
            properties_json,
            edge.created_at,
            edge.updated_at,
        );

        self.session
            .execute(&self.create_edge_stmt, values)
            .await
            .map_err(DatabaseError::from)?;

        Ok(())
    }

    pub async fn get_edge(&self, from_id: Uuid, to_id: Uuid, relationship_type: &str) -> Result<Option<Edge>, DatabaseError> {
        let result = self.session
            .execute(&self.get_edge_stmt, (from_id, to_id, relationship_type))
            .await
            .map_err(DatabaseError::from)?;

        if let Some(rows) = result.rows {
            if let Some(row) = rows.into_typed::<EdgeRow>().next() {
                let edge_row = row.map_err(|e| {
                    error!("Failed to parse edge row: {}", e);
                    DatabaseError::InvalidColumnType
                })?;

                return Ok(Some(self.edge_row_to_edge(edge_row)?));
            }
        }

        Ok(None)
    }

    pub async fn get_outgoing_edges(&self, from_id: Uuid) -> Result<Vec<Edge>, DatabaseError> {
        let result = self.session
            .execute(&self.get_outgoing_edges_stmt, (from_id,))
            .await
            .map_err(DatabaseError::from)?;

        self.parse_edges_from_result(result).await
    }

    pub async fn get_incoming_edges(&self, to_id: Uuid) -> Result<Vec<Edge>, DatabaseError> {
        let result = self.session
            .execute(&self.get_incoming_edges_stmt, (to_id,))
            .await
            .map_err(DatabaseError::from)?;

        self.parse_edges_from_result(result).await
    }

    pub async fn delete_edge(&self, from_id: Uuid, to_id: Uuid, relationship_type: &str) -> Result<bool, DatabaseError> {
        self.session
            .execute(&self.delete_edge_stmt, (from_id, to_id, relationship_type))
            .await
            .map_err(DatabaseError::from)?;

        Ok(true)
    }

    // Helper methods
    fn edge_row_to_edge(&self, edge_row: EdgeRow) -> Result<Edge, DatabaseError> {
        let properties: HashMap<String, String> = 
            serde_json::from_str(&edge_row.properties)
                .map_err(DatabaseError::from)?;

        Ok(Edge {
            from_id: edge_row.from_id,
            to_id: edge_row.to_id,
            relationship_type: edge_row.relationship_type,
            properties,
            created_at: edge_row.created_at,
            updated_at: edge_row.updated_at,
        })
    }

    async fn parse_edges_from_result(&self, result: scylla::QueryResult) -> Result<Vec<Edge>, DatabaseError> {
        let mut edges = Vec::new();

        if let Some(rows) = result.rows {
            for row in rows.into_typed::<EdgeRow>() {
                let edge_row = row.map_err(|e| {
                    error!("Failed to parse edge row: {}", e);
                    DatabaseError::InvalidColumnType
                })?;

                edges.push(self.edge_row_to_edge(edge_row)?);
            }
        }

        Ok(edges)
    }

    // Health check method
    pub async fn health_check(&self) -> Result<bool, DatabaseError> {
        match self.session.query("SELECT now() FROM system.local", ()).await {
            Ok(_) => Ok(true),
            Err(e) => {
                warn!("Health check failed: {}", e);
                Err(DatabaseError::from(e))
            }
        }
    }

    // Get session statistics for monitoring
    pub fn get_session_stats(&self) -> String {
        format!("Scylla session active - cluster info available via session metrics")
    }
}