#!/bin/bash

# Test script for API authentication
# This script demonstrates how to use the API with authentication

set -e

API_URL="http://localhost:3000"
API_KEY="${API_KEY:-your-secret-api-key-here}"

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${BLUE}=== Rust Graph API Authentication Tests ===${NC}\n"

# Fail with a useful message before the individual requests if the API is not
# listening. Without this check, `set -e` exits during the first quiet curl.
if ! curl -sS --max-time 3 "$API_URL/health" >/dev/null; then
    echo -e "${RED}✗ Cannot reach the API at $API_URL. Start the server (for example, with ./dev.sh or cargo run) and try again.${NC}" >&2
    exit 1
fi
echo "API is reachable at $API_URL"
echo ""

# Test 1: Health check (no auth required)
echo -e "${BLUE}Test 1: Health Check (No Auth Required)${NC}"
response=$(curl -s -w "\nHTTP_CODE:%{http_code}" "$API_URL/health")
http_code=$(echo "$response" | grep "HTTP_CODE" | cut -d':' -f2)
body=$(echo "$response" | grep -v "HTTP_CODE")

if [ "$http_code" = "200" ]; then
    echo -e "${GREEN}✓ Health check passed${NC}"
    echo "$body" | jq '.'
else
    echo -e "${RED}✗ Health check failed (HTTP $http_code)${NC}"
fi
echo ""

# Test 2: List nodes without authentication (should fail)
echo -e "${BLUE}Test 2: List Nodes Without Authentication (Should Fail)${NC}"
response=$(curl -s -w "\nHTTP_CODE:%{http_code}" "$API_URL/api/nodes")
http_code=$(echo "$response" | grep "HTTP_CODE" | cut -d':' -f2)
body=$(echo "$response" | grep -v "HTTP_CODE")

if [ "$http_code" = "401" ]; then
    echo -e "${GREEN}✓ Authentication correctly required (HTTP 401)${NC}"
    echo "$body" | jq '.'
else
    echo -e "${RED}✗ Expected 401, got HTTP $http_code${NC}"
fi
echo ""

# Test 3: List nodes with invalid API key (should fail)
echo -e "${BLUE}Test 3: List Nodes With Invalid API Key (Should Fail)${NC}"
response=$(curl -s -w "\nHTTP_CODE:%{http_code}" \
    -H "X-API-Key: invalid-key" \
    "$API_URL/api/nodes")
http_code=$(echo "$response" | grep "HTTP_CODE" | cut -d':' -f2)
body=$(echo "$response" | grep -v "HTTP_CODE")

if [ "$http_code" = "401" ]; then
    echo -e "${GREEN}✓ Invalid key correctly rejected (HTTP 401)${NC}"
    echo "$body" | jq '.'
else
    echo -e "${RED}✗ Expected 401, got HTTP $http_code${NC}"
fi
echo ""

# Test 4: List nodes with valid API key (should succeed)
echo -e "${BLUE}Test 4: List Nodes With Valid API Key (Should Succeed)${NC}"
response=$(curl -s -w "\nHTTP_CODE:%{http_code}" \
    -H "X-API-Key: $API_KEY" \
    "$API_URL/api/nodes")
http_code=$(echo "$response" | grep "HTTP_CODE" | cut -d':' -f2)
body=$(echo "$response" | grep -v "HTTP_CODE")

if [ "$http_code" = "200" ]; then
    echo -e "${GREEN}✓ Authentication successful (HTTP 200)${NC}"
    echo "$body" | jq '.'
else
    echo -e "${RED}✗ Expected 200, got HTTP $http_code${NC}"
    echo "$body"
fi
echo ""

# Test 5: Create node with Bearer token authentication
echo -e "${BLUE}Test 5: Create Node With Bearer Token Authentication${NC}"
response=$(curl -s -w "\nHTTP_CODE:%{http_code}" \
    -X POST \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $API_KEY" \
    -d '{
        "label": "TestNode",
        "properties": {
            "name": "Auth Test",
            "created_by": "test_script"
        }
    }' \
    "$API_URL/api/nodes")
http_code=$(echo "$response" | grep "HTTP_CODE" | cut -d':' -f2)
body=$(echo "$response" | grep -v "HTTP_CODE")

if [ "$http_code" = "201" ]; then
    echo -e "${GREEN}✓ Node created with Bearer token (HTTP 201)${NC}"
    echo "$body" | jq '.'
else
    echo -e "${RED}✗ Expected 201, got HTTP $http_code${NC}"
    echo "$body"
fi

# Clean up the node whenever the server created it, including older servers
# that returned HTTP 200 and would otherwise leave the test node behind.
if [ "$http_code" = "200" ] || [ "$http_code" = "201" ]; then
    NODE_ID=$(echo "$body" | jq -r '.data.id')
    if [ -n "$NODE_ID" ] && [ "$NODE_ID" != "null" ]; then
        echo -e "\n${YELLOW}Cleaning up test node...${NC}"
        curl -sS --fail -X DELETE \
            -H "X-API-Key: $API_KEY" \
            "$API_URL/api/nodes/$NODE_ID" > /dev/null
        echo -e "${GREEN}✓ Test node deleted${NC}"
    fi
fi
echo ""

echo -e "${BLUE}=== Authentication Tests Complete ===${NC}"
