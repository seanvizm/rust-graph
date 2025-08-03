use cassandra_cpp::{Cluster, Session, Statement, Error as CassError};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tracing::{info, error};
use crate::models::{Node, Edge};
use crate::errors::DatabaseError;

pub struct CassandraClient {
    session: Session,
}

impl CassandraClient {
    pub async fn new() -> Result<Self, DatabaseError> {
        let contact_points = std::env::var("CASSANDRA_CONTACT_POINTS")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        
        let cluster = Cluster::default();
        cluster.set_contact_points(&contact_points)?;
        cluster.set_load_balance_round_robin();

        let session = cluster.connect_async().await?;
        
        info!("Connected to Cassandra cluster");
        
        Ok(Self { session })
    }

    pub async fn init_schema(&self) -> Result<(), DatabaseError> {
        // Create keyspace
        let create_keyspace = "
            CREATE KEYSPACE IF NOT EXISTS graph_db 
            WITH REPLICATION = {
                'class': 'SimpleStrategy',
                'replication_factor': 1
            }
        ";
        
        self.session.execute(&Statement::new(create_keyspace)).await?;
        
        // Use the keyspace
        self.session.execute(&Statement::new("USE graph_db")).await?;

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
        
        self.session.execute(&Statement::new(create_nodes_table)).await?;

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
        
        self.session.execute(&Statement::new(create_edges_table)).await?;

        // Create index for incoming edges lookup
        let create_incoming_edges_index = "
            CREATE INDEX IF NOT EXISTS edges_to_id_idx ON edges (to_id)
        ";
        
        self.session.execute(&Statement::new(create_incoming_edges_index)).await?;

        // Create index for edges by relationship type
        let create_relationship_index = "
            CREATE INDEX IF NOT EXISTS edges_relationship_type_idx ON edges (relationship_type)
        ";
        
        self.session.execute(&Statement::new(create_relationship_index)).await?;

        info!("Database schema initialized");
        Ok(())
    }

    // Node operations
    pub async fn create_node(&self, node: &Node) -> Result<(), DatabaseError> {
        let query = "
            INSERT INTO nodes (id, label, properties, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?)
        ";
        
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, node.id)?;
        statement.bind_string(1, &node.label)?;
        // Note: Cassandra-cpp binding for maps might need custom serialization
        statement.bind_string(2, &serde_json::to_string(&node.properties)?)?;
        statement.bind_int64(3, node.created_at.timestamp_millis())?;
        statement.bind_int64(4, node.updated_at.timestamp_millis())?;

        self.session.execute(&statement).await?;
        Ok(())
    }

    pub async fn get_node(&self, id: Uuid) -> Result<Option<Node>, DatabaseError> {
        let query = "SELECT id, label, properties, created_at, updated_at FROM nodes WHERE id = ?";
        
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, id)?;

        let result = self.session.execute(&statement).await?;
        
        if let Some(row) = result.first_row() {
            let properties_json: String = row.get_column_by_name("properties")
                .ok_or(DatabaseError::ColumnNotFound("properties".to_string()))?
                .get_string()
                .ok_or(DatabaseError::InvalidColumnType)?;
                
            let properties: HashMap<String, String> = serde_json::from_str(&properties_json)?;
            
            let created_at_ms: i64 = row.get_column_by_name("created_at")
                .ok_or(DatabaseError::ColumnNotFound("created_at".to_string()))?
                .get_i64()
                .ok_or(DatabaseError::InvalidColumnType)?;
                
            let updated_at_ms: i64 = row.get_column_by_name("updated_at")
                .ok_or(DatabaseError::ColumnNotFound("updated_at".to_string()))?
                .get_i64()
                .ok_or(DatabaseError::InvalidColumnType)?;
            
            Ok(Some(Node {
                id: row.get_column_by_name("id")
                    .ok_or(DatabaseError::ColumnNotFound("id".to_string()))?
                    .get_uuid()
                    .ok_or(DatabaseError::InvalidColumnType)?,
                label: row.get_column_by_name("label")
                    .ok_or(DatabaseError::ColumnNotFound("label".to_string()))?
                    .get_string()
                    .ok_or(DatabaseError::InvalidColumnType)?,
                properties,
                created_at: DateTime::from_timestamp_millis(created_at_ms)
                    .ok_or(DatabaseError::InvalidTimestamp)?,
                updated_at: DateTime::from_timestamp_millis(updated_at_ms)
                    .ok_or(DatabaseError::InvalidTimestamp)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn list_nodes(&self) -> Result<Vec<Node>, DatabaseError> {
        let query = "SELECT id, label, properties, created_at, updated_at FROM nodes";
        let result = self.session.execute(&Statement::new(query)).await?;
        
        let mut nodes = Vec::new();
        for row in result.iter() {
            // Similar parsing logic as get_node
            let properties_json: String = row.get_column_by_name("properties")
                .ok_or(DatabaseError::ColumnNotFound("properties".to_string()))?
                .get_string()
                .ok_or(DatabaseError::InvalidColumnType)?;
                
            let properties: HashMap<String, String> = serde_json::from_str(&properties_json)?;
            
            let created_at_ms: i64 = row.get_column_by_name("created_at")
                .ok_or(DatabaseError::ColumnNotFound("created_at".to_string()))?
                .get_i64()
                .ok_or(DatabaseError::InvalidColumnType)?;
                
            let updated_at_ms: i64 = row.get_column_by_name("updated_at")
                .ok_or(DatabaseError::ColumnNotFound("updated_at".to_string()))?
                .get_i64()
                .ok_or(DatabaseError::InvalidColumnType)?;
            
            nodes.push(Node {
                id: row.get_column_by_name("id")
                    .ok_or(DatabaseError::ColumnNotFound("id".to_string()))?
                    .get_uuid()
                    .ok_or(DatabaseError::InvalidColumnType)?,
                label: row.get_column_by_name("label")
                    .ok_or(DatabaseError::ColumnNotFound("label".to_string()))?
                    .get_string()
                    .ok_or(DatabaseError::InvalidColumnType)?,
                properties,
                created_at: DateTime::from_timestamp_millis(created_at_ms)
                    .ok_or(DatabaseError::InvalidTimestamp)?,
                updated_at: DateTime::from_timestamp_millis(updated_at_ms)
                    .ok_or(DatabaseError::InvalidTimestamp)?,
            });
        }
        
        Ok(nodes)
    }

    pub async fn delete_node(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let query = "DELETE FROM nodes WHERE id = ?";
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, id)?;
        
        self.session.execute(&statement).await?;
        Ok(true)
    }

    // Edge operations
    pub async fn create_edge(&self, edge: &Edge) -> Result<(), DatabaseError> {
        let query = "
            INSERT INTO edges (from_id, to_id, relationship_type, properties, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?)
        ";
        
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, edge.from_id)?;
        statement.bind_uuid(1, edge.to_id)?;
        statement.bind_string(2, &edge.relationship_type)?;
        statement.bind_string(3, &serde_json::to_string(&edge.properties)?)?;
        statement.bind_int64(4, edge.created_at.timestamp_millis())?;
        statement.bind_int64(5, edge.updated_at.timestamp_millis())?;

        self.session.execute(&statement).await?;
        Ok(())
    }

    pub async fn get_edge(&self, from_id: Uuid, to_id: Uuid, relationship_type: &str) -> Result<Option<Edge>, DatabaseError> {
        let query = "
            SELECT from_id, to_id, relationship_type, properties, created_at, updated_at 
            FROM edges 
            WHERE from_id = ? AND to_id = ? AND relationship_type = ?
        ";
        
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, from_id)?;
        statement.bind_uuid(1, to_id)?;
        statement.bind_string(2, relationship_type)?;

        let result = self.session.execute(&statement).await?;
        
        if let Some(row) = result.first_row() {
            Ok(Some(self.parse_edge_from_row(&row)?))
        } else {
            Ok(None)
        }
    }

    pub async fn get_outgoing_edges(&self, from_id: Uuid) -> Result<Vec<Edge>, DatabaseError> {
        let query = "SELECT from_id, to_id, relationship_type, properties, created_at, updated_at FROM edges WHERE from_id = ?";
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, from_id)?;

        let result = self.session.execute(&statement).await?;
        let mut edges = Vec::new();
        
        for row in result.iter() {
            edges.push(self.parse_edge_from_row(&row)?);
        }
        
        Ok(edges)
    }

    pub async fn get_incoming_edges(&self, to_id: Uuid) -> Result<Vec<Edge>, DatabaseError> {
        let query = "SELECT from_id, to_id, relationship_type, properties, created_at, updated_at FROM edges WHERE to_id = ?";
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, to_id)?;

        let result = self.session.execute(&statement).await?;
        let mut edges = Vec::new();
        
        for row in result.iter() {
            edges.push(self.parse_edge_from_row(&row)?);
        }
        
        Ok(edges)
    }

    pub async fn delete_edge(&self, from_id: Uuid, to_id: Uuid, relationship_type: &str) -> Result<bool, DatabaseError> {
        let query = "DELETE FROM edges WHERE from_id = ? AND to_id = ? AND relationship_type = ?";
        let mut statement = Statement::new(query);
        statement.bind_uuid(0, from_id)?;
        statement.bind_uuid(1, to_id)?;
        statement.bind_string(2, relationship_type)?;
        
        self.session.execute(&statement).await?;
        Ok(true)
    }

    // Helper method to parse edge from row
    fn parse_edge_from_row(&self, row: &cassandra_cpp::Row) -> Result<Edge, DatabaseError> {
        let properties_json: String = row.get_column_by_name("properties")
            .ok_or(DatabaseError::ColumnNotFound("properties".to_string()))?
            .get_string()
            .ok_or(DatabaseError::InvalidColumnType)?;
            
        let properties: HashMap<String, String> = serde_json::from_str(&properties_json)?;
        
        let created_at_ms: i64 = row.get_column_by_name("created_at")
            .ok_or(DatabaseError::ColumnNotFound("created_at".to_string()))?
            .get_i64()
            .ok_or(DatabaseError::InvalidColumnType)?;
            
        let updated_at_ms: i64 = row.get_column_by_name("updated_at")
            .ok_or(DatabaseError::ColumnNotFound("updated_at".to_string()))?
            .get_i64()
            .ok_or(DatabaseError::InvalidColumnType)?;
        
        Ok(Edge {
            from_id: row.get_column_by_name("from_id")
                .ok_or(DatabaseError::ColumnNotFound("from_id".to_string()))?
                .get_uuid()
                .ok_or(DatabaseError::InvalidColumnType)?,
            to_id: row.get_column_by_name("to_id")
                .ok_or(DatabaseError::ColumnNotFound("to_id".to_string()))?
                .get_uuid()
                .ok_or(DatabaseError::InvalidColumnType)?,
            relationship_type: row.get_column_by_name("relationship_type")
                .ok_or(DatabaseError::ColumnNotFound("relationship_type".to_string()))?
                .get_string()
                .ok_or(DatabaseError::InvalidColumnType)?,
            properties,
            created_at: DateTime::from_timestamp_millis(created_at_ms)
                .ok_or(DatabaseError::InvalidTimestamp)?,
            updated_at: DateTime::from_timestamp_millis(updated_at_ms)
                .ok_or(DatabaseError::InvalidTimestamp)?,
        })
    }
}