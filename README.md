# Rust Cassandra Graph API

A high-performance graph database API built with Rust, Axum, and Apache Cassandra. This project provides a RESTful API for managing graph data with nodes and edges, complete with interactive Swagger documentation.

## Features

- **Fast and Safe**: Built with Rust and Axum for maximum performance and memory safety
- **Scalable**: Uses Apache Cassandra for horizontal scalability
- **Graph Data Model**: Support for nodes with properties and typed relationships (edges)
- **RESTful API**: Clean HTTP endpoints for all graph operations
- **Docker Support**: Easy development setup with Docker Compose
- **Health Monitoring**: Built-in health check endpoints
- **Error Handling**: Comprehensive error handling with proper HTTP status codes

## Quick Links

- API Documentation: http://localhost:3000/swagger-ui (when server is running)
- OpenAPI Spec: http://localhost:3000/api-docs/openapi.json
- Health Check: http://localhost:3000/health

## Project Structure

```
src/
├── main.rs              # Application entry point
├── models.rs            # Data models and request/response types
├── database.rs          # Cassandra client and database operations
├── errors.rs            # Error types and handling
└── handlers/            # HTTP request handlers
    ├── mod.rs
    ├── nodes.rs         # Node CRUD operations
    ├── edges.rs         # Edge CRUD operations
    └── health.rs        # Health check endpoint
```

## Data Model

### Node
```json
{
  "id": "uuid",
  "label": "string",
  "properties": {
    "key": "value"
  },
  "created_at": "timestamp",
  "updated_at": "timestamp"
}
```

### Edge
```json
{
  "from_id": "uuid",
  "to_id": "uuid", 
  "relationship_type": "string",
  "properties": {
    "key": "value"
  },
  "created_at": "timestamp",
  "updated_at": "timestamp"
}
```

## API Endpoints

### Health Check
- `GET /health` - Check API and database health

### Node Operations
- `POST /api/nodes` - Create a new node
- `GET /api/nodes/{id}` - Get a node by ID
- `GET /api/nodes` - List all nodes
- `DELETE /api/nodes/{id}` - Delete a node and its edges

### Edge Operations
- `POST /api/edges` - Create a new edge
- `GET /api/edges/{from_id}/{to_id}?relationship_type={type}` - Get an edge
- `GET /api/edges` - List all edges
- `DELETE /api/edges/{from_id}/{to_id}?relationship_type={type}` - Delete an edge

### Graph Operations
- `GET /api/nodes/{id}/neighbors` - Get all neighboring nodes
- `GET /api/nodes/{id}/outgoing` - Get outgoing edges from a node
- `GET /api/nodes/{id}/incoming` - Get incoming edges to a node

## Quick Start

### Prerequisites
- Rust 1.70+
- Docker and Docker Compose

### 1. Clone and Setup
```bash
git clone https://github.com/seanvizm/rust-graph.git
cd rust-graph
cp .env.example .env
```

### 2. Start Cassandra
```bash
docker-compose up -d cassandra
```

Wait for Cassandra to be ready (check with `docker-compose logs cassandra`).

### 3. Run the Application

#### Quick Development Mode (Recommended)
Use the included development script that automatically sets everything up:

```bash
./dev.sh
```

This script will:
- Check and install `cargo-watch` if needed
- Start Cassandra if not already running
- Run the server with hot reload enabled
- Automatically rebuild and restart on file changes

#### Standard Run
```bash
cargo run
```

#### Manual Development with Hot Reload
For development, you can use `cargo-watch` to automatically rebuild and restart the server when files change:

```bash
# Install cargo-watch (one-time setup)
cargo install cargo-watch

# Run with hot reload
cargo watch -x run
```

Or with more detailed output:
```bash
# Watch and clear screen between runs
cargo watch -c -x run

# Watch specific files and run tests before starting
cargo watch -x test -x run
```

The API will be available at `http://localhost:3000`. The Swagger UI will be available at `http://localhost:3000/swagger-ui`.

### 4. Optional: Start Cassandra Web UI
```bash
docker-compose up -d cassandra-web
```

Access the web UI at `http://localhost:3001`.

## Example Usage
You can test all these endpoints interactively using the Swagger UI at `http://localhost:3000/swagger-ui`, or use curl commands as shown below:

### Create Nodes
```bash
# Create a person node
curl -X POST http://localhost:3000/api/nodes \
  -H "Content-Type: application/json" \
  -d '{
    "label": "Person",
    "properties": {
      "name": "Sean VizM",
      "age": "48"
    }
  }'

# Create a company node
curl -X POST http://localhost:3000/api/nodes \
  -H "Content-Type: application/json" \
  -d '{
    "label": "Company", 
    "properties": {
      "name": "YongTechCorp",
      "industry": "Technology"
    }
  }'
```

### Create Edge
```bash
curl -X POST http://localhost:3000/api/edges \
  -H "Content-Type: application/json" \
  -d '{
    "from_id": "seanvizm-node-uuid",
    "to_id": "yongtechcorp-node-uuid",
    "relationship_type": "WORKS_FOR",
    "properties": {
      "position": "Software Engineer",
      "start_date": "2022-02-08"
    }
  }'
```

### Query Graph
```bash
# Get a node's neighbors
curl http://localhost:3000/api/nodes/{node-id}/neighbors

# Get outgoing edges
curl http://localhost:3000/api/nodes/{node-id}/outgoing

# Get incoming edges
curl http://localhost:3000/api/nodes/{node-id}/incoming
```

## Database Schema

The application automatically creates the following Cassandra schema:

```cql
-- Keyspace
CREATE KEYSPACE graph_db WITH REPLICATION = {
  'class': 'SimpleStrategy',
  'replication_factor': 1
};

-- Nodes table
CREATE TABLE nodes (
  id UUID PRIMARY KEY,
  label TEXT,
  properties MAP<TEXT, TEXT>,
  created_at TIMESTAMP,
  updated_at TIMESTAMP
);

-- Edges table  
CREATE TABLE edges (
  from_id UUID,
  to_id UUID,
  relationship_type TEXT,
  properties MAP<TEXT, TEXT>,
  created_at TIMESTAMP,
  updated_at TIMESTAMP,
  PRIMARY KEY (from_id, to_id, relationship_type)
);

-- Indexes
CREATE INDEX edges_to_id_idx ON edges (to_id);
CREATE INDEX edges_relationship_type_idx ON edges (relationship_type);
```

## Configuration

Environment variables (see `.env.example`):

- `CASSANDRA_CONTACT_POINTS`: Cassandra cluster contact points
- `SERVER_PORT`: API server port (default: 3000)
- `SERVER_HOST`: API server host (default: 0.0.0.0)
- `RUST_LOG`: Logging level (default: info)

## Production Considerations

1. **Security**: Add authentication/authorization middleware
2. **Rate Limiting**: Implement rate limiting for API endpoints
3. **Monitoring**: Add metrics and monitoring (Prometheus, Grafana)
4. **Caching**: Consider adding Redis for frequently accessed data
5. **Connection Pooling**: Configure Cassandra connection pooling
6. **Pagination**: Add pagination for list endpoints
7. **Validation**: Enhanced input validation and sanitization
8. **SSL/TLS**: Enable SSL for Cassandra connections in production

## Development

### Hot Reload with cargo-watch

The project supports hot reload for faster development. When you change any Rust source files, the application will automatically rebuild and restart.

```bash
# Basic hot reload - watches for changes and reruns
cargo watch -x run

# Clear screen on reload for cleaner output
cargo watch -c -x run

# Run tests before restarting (recommended)
cargo watch -x test -x run

# Watch specific files or ignore certain paths
cargo watch -w src -x run
cargo watch -i "*.md" -x run
```

**Tips:**
- The `-c` flag clears the terminal before each run
- The `-x` flag specifies commands to run (can chain multiple)
- Changes to `Cargo.toml` will also trigger a reload
- Use `Ctrl+C` to stop the watcher

### Running Tests
```bash
cargo test
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## License

MIT License - see LICENSE file for details.