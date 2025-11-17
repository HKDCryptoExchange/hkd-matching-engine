#!/bin/bash

# ZES-39 Phase 1 Automated Verification Script
# This script verifies that all Phase 1 code compiles and tests pass

set -e  # Exit on error

# Add Rust to PATH
export PATH="$HOME/.cargo/bin:$PATH"

echo "========================================"
echo "🚀 ZES-39 Phase 1 Verification"
echo "========================================"
echo ""

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Track results
ERRORS=0

# Step 1: Check environment
echo "📋 Step 1: Checking Rust environment..."
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo -e "${GREEN}✅ Rust installed: $RUST_VERSION${NC}"
else
    echo -e "${RED}❌ Rust not found. Please install from https://rustup.rs/${NC}"
    exit 1
fi

if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    echo -e "${GREEN}✅ Cargo installed: $CARGO_VERSION${NC}"
else
    echo -e "${RED}❌ Cargo not found${NC}"
    exit 1
fi

echo ""

# Step 2: Check file structure
echo "📁 Step 2: Verifying file structure..."
FILES=(
    "src/dto/mod.rs"
    "src/dto/order_request.rs"
    "src/dto/orderbook_response.rs"
    "src/middleware/mod.rs"
    "src/middleware/auth.rs"
    "src/middleware/rate_limit.rs"
    "src/middleware/logging.rs"
    "src/middleware/error_handler.rs"
    "src/config/mod.rs"
    "src/config/server.rs"
    "src/routes.rs"
    "src/bin/server.rs"
)

for file in "${FILES[@]}"; do
    if [ -f "$file" ]; then
        echo -e "${GREEN}✅ $file${NC}"
    else
        echo -e "${RED}❌ Missing: $file${NC}"
        ERRORS=$((ERRORS + 1))
    fi
done

if [ $ERRORS -gt 0 ]; then
    echo -e "${RED}❌ $ERRORS files missing${NC}"
    exit 1
fi

echo ""

# Step 3: Cargo check
echo "🔍 Step 3: Running cargo check..."
if cargo check 2>&1 | tee /tmp/cargo_check.log; then
    echo -e "${GREEN}✅ cargo check passed${NC}"
else
    echo -e "${RED}❌ cargo check failed${NC}"
    echo "Error details:"
    tail -20 /tmp/cargo_check.log
    ERRORS=$((ERRORS + 1))
fi

echo ""

# Step 4: Cargo test
echo "🧪 Step 4: Running cargo test..."
if cargo test --lib 2>&1 | tee /tmp/cargo_test.log; then
    echo -e "${GREEN}✅ cargo test passed${NC}"

    # Extract test count
    TEST_COUNT=$(grep -oP '\d+ passed' /tmp/cargo_test.log | head -1 || echo "unknown")
    echo -e "${GREEN}   Tests: $TEST_COUNT${NC}"
else
    echo -e "${RED}❌ cargo test failed${NC}"
    echo "Error details:"
    tail -30 /tmp/cargo_test.log
    ERRORS=$((ERRORS + 1))
fi

echo ""

# Step 5: Cargo build
echo "🔨 Step 5: Running cargo build..."
if cargo build --bin server 2>&1 | tee /tmp/cargo_build.log; then
    echo -e "${GREEN}✅ cargo build passed${NC}"

    # Check if binary exists
    if [ -f "target/debug/server" ]; then
        SIZE=$(ls -lh target/debug/server | awk '{print $5}')
        echo -e "${GREEN}   Binary size: $SIZE${NC}"
    fi
else
    echo -e "${RED}❌ cargo build failed${NC}"
    echo "Error details:"
    tail -30 /tmp/cargo_build.log
    ERRORS=$((ERRORS + 1))
fi

echo ""

# Step 6: Check for warnings
echo "⚠️  Step 6: Checking for warnings..."
WARNING_COUNT=$(grep -c "warning:" /tmp/cargo_check.log || echo "0")
if [ "$WARNING_COUNT" -eq "0" ]; then
    echo -e "${GREEN}✅ No warnings${NC}"
else
    echo -e "${YELLOW}⚠️  $WARNING_COUNT warnings found${NC}"
    echo "   (Warnings are okay for development)"
fi

echo ""

# Summary
echo "========================================"
echo "📊 Verification Summary"
echo "========================================"
echo ""

if [ $ERRORS -eq 0 ]; then
    echo -e "${GREEN}✅ All checks passed!${NC}"
    echo ""
    echo "Phase 1 Status: READY ✅"
    echo ""
    echo "You can now:"
    echo "  1. Run the server: cargo run --bin server"
    echo "  2. Test health endpoint: curl http://localhost:3000/api/v1/health"
    echo "  3. Continue to Phase 2 (WebSocket)"
    echo ""
    exit 0
else
    echo -e "${RED}❌ $ERRORS checks failed${NC}"
    echo ""
    echo "Please review the errors above and fix them."
    echo ""
    exit 1
fi
