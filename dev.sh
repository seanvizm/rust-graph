#!/bin/bash

# Development script for running Rust Graph API with hot reload
# This script uses cargo-watch to automatically rebuild and restart the server on file changes

set -euo pipefail

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${BLUE}🚀 Starting Rust Graph API in development mode...${NC}"

# Check if cargo-watch is installed
if ! command -v cargo-watch &> /dev/null; then
    echo -e "${YELLOW}⚠️  cargo-watch is not installed. Installing now...${NC}"
    if ! command -v cargo &> /dev/null; then
        echo -e "${YELLOW}❌ cargo is not installed or not on PATH.${NC}" >&2
        exit 1
    fi
    cargo install --locked cargo-watch
    echo -e "${GREEN}✅ cargo-watch installed successfully${NC}"
fi

# Check if Cassandra is running
echo -e "${BLUE}🔍 Checking Cassandra connection...${NC}"
if ! command -v nc &> /dev/null; then
    echo -e "${YELLOW}❌ nc (netcat) is required to check Cassandra on localhost:9042.${NC}" >&2
    exit 1
fi
wait_for_compose_cassandra=false
if ! nc -z localhost 9042 2>/dev/null; then
    if ! command -v docker-compose &> /dev/null; then
        echo -e "${YELLOW}❌ Cassandra is not running and docker-compose is unavailable.${NC}" >&2
        exit 1
    fi
    echo -e "${YELLOW}⚠️  Cassandra is not running. Starting Cassandra...${NC}"
    docker-compose up -d cassandra
    wait_for_compose_cassandra=true
elif command -v docker-compose &> /dev/null && \
     [ -n "$(docker-compose ps --status running -q cassandra 2>/dev/null || true)" ]; then
    wait_for_compose_cassandra=true
fi

if [ "$wait_for_compose_cassandra" = true ]; then
    echo -e "${BLUE}⏳ Waiting for Cassandra to be ready (this may take 30-60 seconds)...${NC}"
    
    # Wait for Cassandra to be healthy
    wait_limit=60
    elapsed=0
    while [ "$elapsed" -lt "$wait_limit" ]; do
        if docker-compose exec -T cassandra cqlsh -e 'describe keyspaces' >/dev/null 2>&1; then
            echo -e "${GREEN}✅ Cassandra is ready${NC}"
            break
        fi
        sleep 2
        elapsed=$((elapsed + 2))
        echo -n "."
    done
    echo ""
    
    if [ "$elapsed" -ge "$wait_limit" ]; then
        echo -e "${YELLOW}❌ Cassandra did not become ready within ${wait_limit} seconds. Recent logs:${NC}" >&2
        docker-compose logs --tail=50 cassandra >&2 || true
        exit 1
    fi
    # Cassandra advertises rpc_address to native-protocol clients. The Docker
    # image may report 0.0.0.0 here, which differs from the container interface IP.
    cassandra_peer_address=$(docker-compose exec -T cassandra \
        cqlsh -e 'SELECT rpc_address FROM system.local' \
        | awk '$1 ~ /^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$/ { print $1; exit }')
    if [ -z "$cassandra_peer_address" ]; then
        echo -e "${YELLOW}❌ Could not determine Cassandra's advertised RPC address.${NC}" >&2
        exit 1
    fi
    export CASSANDRA_PEER_ADDRESS="${cassandra_peer_address}:9042"
else
    echo -e "${GREEN}✅ Cassandra is already running${NC}"
fi

echo -e "${BLUE}📝 Starting server with hot reload...${NC}"
echo -e "${GREEN}Server will be available at: http://localhost:3000${NC}"
echo -e "${GREEN}Swagger UI: http://localhost:3000/swagger-ui${NC}"
echo -e "${YELLOW}Press Ctrl+C to stop${NC}"
echo ""

# Run cargo-watch with clear screen and color output
cargo watch \
    -c \
    -w src \
    -w Cargo.toml \
    -w Cargo.lock \
    -x 'run'
