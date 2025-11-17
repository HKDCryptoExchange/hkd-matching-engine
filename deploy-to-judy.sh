#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}Deploy Peakpoilt to Judy Server${NC}"
echo -e "${BLUE}========================================${NC}"

# Configuration
JUDY_HOST="192.168.31.160"
JUDY_USER="judy"
JUDY_PASS="Judy"
REMOTE_DIR="/home/judy/peakpoilt"
LOCAL_BIN="./target/release/server"
SSH_CMD="sshpass -p '${JUDY_PASS}' ssh -o StrictHostKeyChecking=no ${JUDY_USER}@${JUDY_HOST}"
SCP_CMD="sshpass -p '${JUDY_PASS}' scp -o StrictHostKeyChecking=no"

echo -e "\n${GREEN}Step 1: Building release binary locally...${NC}"
cargo build --release --bin server

if [ ! -f "$LOCAL_BIN" ]; then
    echo -e "${RED}Error: Build failed - binary not found${NC}"
    exit 1
fi

echo -e "\n${GREEN}Step 2: Creating remote directory...${NC}"
${SSH_CMD} "mkdir -p ${REMOTE_DIR}"

echo -e "\n${GREEN}Step 3: Uploading binary to Judy...${NC}"
${SCP_CMD} ${LOCAL_BIN} ${JUDY_USER}@${JUDY_HOST}:${REMOTE_DIR}/peakpoilt-server

echo -e "\n${GREEN}Step 4: Setting executable permissions...${NC}"
${SSH_CMD} "chmod +x ${REMOTE_DIR}/peakpoilt-server"

echo -e "\n${GREEN}Step 5: Checking for existing processes...${NC}"
${SSH_CMD} "pkill -f peakpoilt-server || true"

echo -e "\n${GREEN}Step 6: Starting server on Judy...${NC}"
${SSH_CMD} "cd ${REMOTE_DIR} && RUST_LOG=info nohup ./peakpoilt-server > server.log 2>&1 &"

sleep 2

echo -e "\n${GREEN}Step 7: Checking server status...${NC}"
${SSH_CMD} "ps aux | grep peakpoilt-server | grep -v grep || echo 'Server not running'"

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
