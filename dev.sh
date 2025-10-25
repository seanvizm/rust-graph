#!/bin/bash

# Development script for running Rust Graph API with hot reload
# This script uses cargo-watch to automatically rebuild and restart the server on file changes

set -e

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${BLUE}🚀 Starting Rust Graph API in development mode...${NC}"

# Check if cargo-watch is installed
if ! command -v cargo-watch &> /dev/null; then
    echo -e "${YELLOW}⚠️  cargo-watch is not installed. Installing now...${NC}"
    cargo install cargo-watch
    echo -e "${GREEN}✅ cargo-watch installed successfully${NC}"
fi

# Check if Cassandra is running
echo -e "${BLUE}🔍 Checking Cassandra connection...${NC}"
if ! nc -z localhost 9042 2>/dev/null; then
    echo -e "${YELLOW}⚠️  Cassandra is not running. Starting Cassandra...${NC}"
    docker-compose up -d cassandra
    echo -e "${BLUE}⏳ Waiting for Cassandra to be ready (this may take 30-60 seconds)...${NC}"
    
    # Wait for Cassandra to be healthy
    timeout=60
    elapsed=0
    while [ $elapsed -lt $timeout ]; do
        if nc -z localhost 9042 2>/dev/null; then
            echo -e "${GREEN}✅ Cassandra is ready${NC}"
            sleep 5  # Give it a few more seconds to fully initialize
            break
        fi
        sleep 2
        elapsed=$((elapsed + 2))
        echo -n "."
    done
    echo ""
    
    if [ $elapsed -ge $timeout ]; then
        echo -e "${YELLOW}⚠️  Cassandra took longer than expected to start. Continuing anyway...${NC}"
    fi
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
    -x 'run'
