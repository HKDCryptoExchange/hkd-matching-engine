#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}Deploy Peakpoilt to Judy (Remote Build)${NC}"
echo -e "${BLUE}========================================${NC}"

# Configuration
JUDY_HOST="192.168.31.160"
JUDY_USER="judy"
JUDY_PASS="Judy"
REMOTE_DIR="/home/judy/peakpoilt"
PROJECT_NAME="matching-engine"
SSH_CMD="sshpass -p '${JUDY_PASS}' ssh -o StrictHostKeyChecking=no ${JUDY_USER}@${JUDY_HOST}"
SCP_CMD="sshpass -p '${JUDY_PASS}' scp -o StrictHostKeyChecking=no"

echo -e "\n${GREEN}Step 1: Creating tarball of source code...${NC}"
tar -czf /tmp/${PROJECT_NAME}.tar.gz \
    --exclude='target' \
    --exclude='.git' \
    --exclude='*.log' \
    --exclude='node_modules' \
    -C .. ${PROJECT_NAME}

echo -e "\n${GREEN}Step 2: Creating remote directory...${NC}"
${SSH_CMD} "mkdir -p ${REMOTE_DIR}"

echo -e "\n${GREEN}Step 3: Uploading source code to Judy...${NC}"
${SCP_CMD} /tmp/${PROJECT_NAME}.tar.gz ${JUDY_USER}@${JUDY_HOST}:${REMOTE_DIR}/

echo -e "\n${GREEN}Step 4: Extracting and building on Judy...${NC}"
${SSH_CMD} "cd ${REMOTE_DIR} && \
    tar -xzf ${PROJECT_NAME}.tar.gz && \
    cd ${PROJECT_NAME} && \
    echo '🔨 Building release binary on Judy server...' && \
    cargo build --release --bin server 2>&1 | tail -20"

echo -e "\n${GREEN}Step 5: Copying binary and setting permissions...${NC}"
${SSH_CMD} "cd ${REMOTE_DIR} && \
    cp ${PROJECT_NAME}/target/release/server peakpoilt-server && \
    chmod +x peakpoilt-server"

echo -e "\n${GREEN}Step 6: Checking for existing processes...${NC}"
${SSH_CMD} "pkill -f peakpoilt-server || true"

echo -e "\n${GREEN}Step 7: Starting server on Judy...${NC}"
${SSH_CMD} "cd ${REMOTE_DIR} && \
    RUST_LOG=info nohup ./peakpoilt-server > server.log 2>&1 & \
    sleep 2 && \
    ps aux | grep peakpoilt-server | grep -v grep"

echo -e "\n${GREEN}Step 8: Testing server health...${NC}"
sleep 1
timeout 10 curl -X GET http://${JUDY_HOST}:8080/api/v1/health 2>&1 || echo "Health check timed out"

echo -e "\n${BLUE}========================================${NC}"
echo -e "${GREEN}Deployment completed!${NC}"
echo -e "${BLUE}========================================${NC}"
echo ""
echo -e "${YELLOW}Server URL: http://${JUDY_HOST}:8080${NC}"
echo -e "${YELLOW}Health check: curl http://${JUDY_HOST}:8080/api/v1/health${NC}"
echo ""
echo -e "${YELLOW}To view logs:${NC}"
echo -e "  ssh ${JUDY_USER}@${JUDY_HOST} 'tail -f ${REMOTE_DIR}/server.log'"
echo ""
echo -e "${YELLOW}To stop server:${NC}"
echo -e "  ssh ${JUDY_USER}@${JUDY_HOST} 'pkill -f peakpoilt-server'"
echo ""
