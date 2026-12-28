# Rust Cassandra Graph API

A high-performance graph database API built with Rust, Axum, and Apache Cassandra. This project provides a RESTful API for managing graph data with nodes and edges, complete with interactive Swagger documentation.

## Features

- **Fast and Safe**: Built with Rust and Axum for maximum performance and memory safety
- **Scalable**: Uses Apache Cassandra for horizontal scalability
- **Graph Data Model**: Support for nodes with properties and typed relationships (edges)
- **RESTful API**: Clean HTTP endpoints for all graph operations
- **API Authentication**: Built-in API key authentication for secure access
- **Interactive Swagger UI**: Test endpoints directly in browser with authentication support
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
├── auth.rs              # Authentication middleware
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

**Note**: All API endpoints (except `/health` and Swagger UI) require authentication. See [Authentication](#authentication) section below.

### Health Check
- `GET /health` - Check API and database health (No auth required)

### Node Operations
- `POST /api/nodes` - Create a new node (Auth required)
- `GET /api/nodes/{id}` - Get a node by ID (Auth required)
- `GET /api/nodes` - List all nodes (Auth required)
- `DELETE /api/nodes/{id}` - Delete a node and its edges (Auth required)

### Edge Operations
- `POST /api/edges` - Create a new edge (Auth required)
- `GET /api/edges/{from_id}/{to_id}?relationship_type={type}` - Get an edge (Auth required)
- `GET /api/edges` - List all edges (Auth required)
- `DELETE /api/edges/{from_id}/{to_id}?relationship_type={type}` - Delete an edge (Auth required)

### Graph Operations
- `GET /api/nodes/{id}/neighbors` - Get all neighboring nodes (Auth required)
- `GET /api/nodes/{id}/paths/{target_id}` - Find a shortest bounded path (Auth required)
- `GET /api/nodes/{id}/outgoing` - Get outgoing edges from a node (Auth required)
- `GET /api/nodes/{id}/incoming` - Get incoming edges to a node (Auth required)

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

**Important**: Edit `.env` and set a secure API key:
```bash
# Change this to a secure random value!
API_KEY=your-secret-api-key-here
```

You can generate a secure key with:
```bash
openssl rand -hex 32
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

The API will be available at `http://localhost:3000`. 

The Swagger UI will be available at `http://localhost:3000/swagger-ui` where you can:
- View all API endpoints and schemas
- Test endpoints interactively with authentication
- Click the **Authorize** button to enter your API key

### 4. Optional: Start Cassandra Web UI
```bash
docker-compose up -d cassandra-web
```

Access the web UI at `http://localhost:3001`.

## Authentication

The API uses API key authentication to secure endpoints. All API endpoints (except `/health` and Swagger UI) require a valid API key.

### Configuration

Set your API key in the `.env` file:

```bash
# Single API key
API_KEY=your-secret-api-key-here

# Optional: Admin secret for admin-level operations
API_SECRET=your-secret-api-secret-here

# Optional: Multiple API keys (comma-separated)
API_KEYS=key1,key2,key3
```

**Important**: Change these to secure random values in production!

### Using API Keys

Include your API key in requests using one of these methods:

#### Method 1: X-API-Key Header (Recommended)
```bash
curl -X GET http://localhost:3000/api/nodes \
  -H "X-API-Key: your-secret-api-key-here"
```

#### Method 2: Authorization Bearer Token
```bash
curl -X GET http://localhost:3000/api/nodes \
  -H "Authorization: Bearer your-secret-api-key-here"
```

#### Method 3: Swagger UI (Interactive Testing)

1. Open Swagger UI at `http://localhost:3000/swagger-ui`
2. Click the **Authorize** button (lock icon) at the top right
3. Enter your API key in either:
   - **api_key** field (for X-API-Key header), or
   - **bearer_auth** field (for Bearer token)
4. Click **Authorize**, then **Close**
5. All subsequent requests from Swagger UI will include your API key

This allows you to test all endpoints interactively without manually adding headers!

### Authentication Responses

**Success**: Request proceeds normally with 200/201 status

**Missing API Key**:
```json
{
  "success": false,
  "error": "Missing API key. Provide 'X-API-Key' header or 'Authorization: Bearer <token>' header"
}
```
Status: `401 Unauthorized`

**Invalid API Key**:
```json
{
  "success": false,
  "error": "Invalid API key"
}
```
Status: `401 Unauthorized`

## Example Usage
You can test all these endpoints interactively using the Swagger UI at `http://localhost:3000/swagger-ui`, or use curl commands as shown below:

**Note**: All examples below require authentication. Add `-H "X-API-Key: your-secret-api-key-here"` to each curl command.

### Create Nodes
```bash
# Create a person node
curl -X POST http://localhost:3000/api/nodes \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key-here" \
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
  -H "X-API-Key: your-secret-api-key-here" \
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
  -H "X-API-Key: your-secret-api-key-here" \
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
curl http://localhost:3000/api/nodes/{node-id}/neighbors \
  -H "X-API-Key: your-secret-api-key-here"

# Find the shortest outgoing path of up to 3 edges
curl "http://localhost:3000/api/nodes/{source-id}/paths/{target-id}?max_depth=3&direction=outgoing" \
  -H "X-API-Key: your-secret-api-key-here"

# Get outgoing edges
curl http://localhost:3000/api/nodes/{node-id}/outgoing \
  -H "X-API-Key: your-secret-api-key-here"

# Get incoming edges
curl http://localhost:3000/api/nodes/{node-id}/incoming \
  -H "X-API-Key: your-secret-api-key-here"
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

-- Outgoing adjacency: partitioned by source node
CREATE TABLE edges (
  from_id UUID,
  to_id UUID,
  relationship_type TEXT,
  properties MAP<TEXT, TEXT>,
  created_at TIMESTAMP,
  updated_at TIMESTAMP,
  PRIMARY KEY (from_id, to_id, relationship_type)
);

-- Incoming adjacency: partitioned by target node
CREATE TABLE edges_by_target (
  to_id UUID,
  from_id UUID,
  relationship_type TEXT,
  properties MAP<TEXT, TEXT>,
  created_at TIMESTAMP,
  updated_at TIMESTAMP,
  PRIMARY KEY (to_id, from_id, relationship_type)
);

-- Compatibility indexes used while reading data created by older versions
CREATE INDEX edges_to_id_idx ON edges (to_id);
CREATE INDEX edges_relationship_type_idx ON edges (relationship_type);
```

The edge tables are denormalized for Cassandra's query model: outgoing traversal
reads the source-node partition, and incoming traversal reads the target-node
partition. Edge writes and deletes update both adjacency tables in one logged
batch. Incoming reads also consult the legacy `edges_to_id_idx` so edges written
before `edges_by_target` was introduced remain visible. The API currently stores
node and edge properties as Cassandra `MAP<TEXT, TEXT>` values.

## Configuration

Environment variables (see `.env` file):

**Cassandra Configuration:**
- `CASSANDRA_CONTACT_POINTS`: Cassandra cluster contact points (default: 127.0.0.1:9042)

**Server Configuration:**
- `SERVER_PORT`: API server port (default: 3000)
- `SERVER_HOST`: API server host (default: 0.0.0.0)
- `RUST_LOG`: Logging level (default: info)

**Authentication Configuration:**
- `API_KEY`: Primary API key for authentication (required)
- `API_SECRET`: Admin-level secret for privileged operations (optional)
- `API_KEYS`: Comma-separated list of valid API keys for multi-client support (optional)

**Important**: Always use strong, randomly generated keys in production!

## Production Considerations

1. **Security**: 
   - ✅ API key authentication is implemented
   - Use strong, randomly generated API keys
   - Consider implementing JWT tokens for more advanced auth
   - Enable HTTPS/TLS for all connections
2. **Rate Limiting**: Implement rate limiting for API endpoints
3. **Monitoring**: Add metrics and monitoring (Prometheus, Grafana)
4. **Caching**: Consider adding Redis for frequently accessed data
5. **Connection Pooling**: Configure Cassandra connection pooling
6. **Pagination**: Add pagination for list endpoints
7. **Validation**: Enhanced input validation and sanitization
8. **SSL/TLS**: Enable SSL for Cassandra connections in production
9. **Key Rotation**: Implement API key rotation strategy
10. **Logging**: Enhanced security logging for authentication attempts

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
./run-tests.sh
```

The runner executes `cargo test --all-targets`. The suite covers single and
multiple API keys plus bounded graph traversal behavior, including shortest
paths, direction, relationship filtering, depth limits, and the traversal cap.

### Testing Authentication
A test script is provided to verify authentication is working correctly:

```bash
# Run with default API key from .env
./test-auth.sh

# Run with custom API key
API_KEY=your-custom-key ./test-auth.sh
```

This script tests:
- Health check endpoint (no auth required)
- Rejected requests without API key
- Rejected requests with invalid API key
- Successful requests with valid API key
- Both X-API-Key and Bearer token authentication methods

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details on:

- How to set up your development environment
- Our code style and conventions
- How to submit pull requests
- Testing requirements
- Commit message guidelines

## License

MIT License - see LICENSE file for details.
