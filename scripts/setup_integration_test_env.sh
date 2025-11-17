#!/bin/bash

# Peak Pilot Core Engine 集成测试环境设置脚本

set -e

echo "🚀 设置 Peak Pilot Core Engine 集成测试环境..."

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 日志函数
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# 检查依赖
check_dependencies() {
    log_info "检查依赖..."
    
    # 检查Docker
    if ! command -v docker &> /dev/null; then
        log_error "Docker 未安装，请先安装 Docker"
        exit 1
    fi
    
    # 检查Docker Compose
    if ! command -v docker-compose &> /dev/null; then
        log_error "Docker Compose 未安装，请先安装 Docker Compose"
        exit 1
    fi
    
    # 检查Rust
    if ! command -v cargo &> /dev/null; then
        log_error "Rust 未安装，请先安装 Rust"
        exit 1
    fi
    
    log_success "依赖检查完成"
}

# 创建测试环境目录
create_test_directories() {
    log_info "创建测试环境目录..."
    
    mkdir -p tests/data
    mkdir -p tests/logs
    mkdir -p tests/configs
    mkdir -p tests/scripts
    
    log_success "测试环境目录创建完成"
}

# 创建Docker Compose文件
create_docker_compose() {
    log_info "创建 Docker Compose 配置文件..."
    
    cat > tests/docker-compose.test.yml << 'EOF'
version: '3.8'

services:
  # PostgreSQL 测试数据库
  postgres-test:
    image: postgres:15
    container_name: peakpilot-postgres-test
    environment:
      POSTGRES_DB: test_db
      POSTGRES_USER: test_user
      POSTGRES_PASSWORD: test_pass
    ports:
      - "5432:5432"
    volumes:
      - postgres_test_data:/var/lib/postgresql/data
      - ./tests/scripts/init_db.sql:/docker-entrypoint-initdb.d/init_db.sql
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U test_user -d test_db"]
      interval: 10s
      timeout: 5s
      retries: 5

  # Redis 测试实例
  redis-test:
    image: redis:7-alpine
    container_name: peakpilot-redis-test
    ports:
      - "6379:6379"
    volumes:
      - redis_test_data:/data
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # Prometheus 监控
  prometheus-test:
    image: prom/prometheus:latest
    container_name: peakpilot-prometheus-test
    ports:
      - "9090:9090"
    volumes:
      - ./tests/configs/prometheus.yml:/etc/prometheus/prometheus.yml
      - prometheus_test_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--web.console.libraries=/etc/prometheus/console_libraries'
      - '--web.console.templates=/etc/prometheus/consoles'
      - '--web.enable-lifecycle'

  # Grafana 监控面板
  grafana-test:
    image: grafana/grafana:latest
    container_name: peakpilot-grafana-test
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    volumes:
      - grafana_test_data:/var/lib/grafana
      - ./tests/configs/grafana:/etc/grafana/provisioning

  # Jaeger 链路追踪
  jaeger-test:
    image: jaegertracing/all-in-one:latest
    container_name: peakpilot-jaeger-test
    ports:
      - "16686:16686"
      - "14268:14268"
    environment:
      - COLLECTOR_OTLP_ENABLED=true

volumes:
  postgres_test_data:
  redis_test_data:
  prometheus_test_data:
  grafana_test_data:
EOF

    log_success "Docker Compose 配置文件创建完成"
}

# 创建数据库初始化脚本
create_db_init_script() {
    log_info "创建数据库初始化脚本..."
    
    cat > tests/scripts/init_db.sql << 'EOF'
-- Peak Pilot Core Engine 测试数据库初始化脚本

-- 创建测试表
CREATE TABLE IF NOT EXISTS test_orders (
    id VARCHAR(255) PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    side VARCHAR(10) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    status VARCHAR(20) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_trades (
    id VARCHAR(255) PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    buyer_id VARCHAR(255) NOT NULL,
    seller_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_users (
    id VARCHAR(255) PRIMARY KEY,
    username VARCHAR(100) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    balance DECIMAL(20, 8) DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS test_market_data (
    id SERIAL PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    volume DECIMAL(20, 8) NOT NULL,
    timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_orders_symbol ON test_orders(symbol);
CREATE INDEX IF NOT EXISTS idx_orders_status ON test_orders(status);
CREATE INDEX IF NOT EXISTS idx_trades_symbol ON test_trades(symbol);
CREATE INDEX IF NOT EXISTS idx_market_data_symbol ON test_market_data(symbol);
CREATE INDEX IF NOT EXISTS idx_market_data_timestamp ON test_market_data(timestamp);

-- 插入测试数据
INSERT INTO test_users (id, username, email, balance) VALUES
('user_1', 'test_user_1', 'user1@test.com', 10000.0),
('user_2', 'test_user_2', 'user2@test.com', 5000.0),
('user_3', 'test_user_3', 'user3@test.com', 15000.0)
ON CONFLICT (id) DO NOTHING;

-- 插入测试市场数据
INSERT INTO test_market_data (symbol, price, volume) VALUES
('BTCUSDT', 50000.0, 100.0),
('ETHUSDT', 3000.0, 200.0),
('ADAUSDT', 0.5, 1000.0),
('DOTUSDT', 20.0, 500.0)
ON CONFLICT DO NOTHING;
EOF

    log_success "数据库初始化脚本创建完成"
}

# 创建Prometheus配置
create_prometheus_config() {
    log_info "创建 Prometheus 配置文件..."
    
    cat > tests/configs/prometheus.yml << 'EOF'
global:
  scrape_interval: 15s
  evaluation_interval: 15s

rule_files:
  # - "first_rules.yml"
  # - "second_rules.yml"

scrape_configs:
  - job_name: 'prometheus'
    static_configs:
      - targets: ['localhost:9090']

  - job_name: 'core-engine'
    static_configs:
      - targets: ['host.docker.internal:8080']
    metrics_path: '/metrics'
    scrape_interval: 5s

  - job_name: 'postgres'
    static_configs:
      - targets: ['postgres-test:5432']

  - job_name: 'redis'
    static_configs:
      - targets: ['redis-test:6379']
EOF

    log_success "Prometheus 配置文件创建完成"
}

# 创建Grafana配置
create_grafana_config() {
    log_info "创建 Grafana 配置文件..."
    
    mkdir -p tests/configs/grafana/datasources
    mkdir -p tests/configs/grafana/dashboards
    
    cat > tests/configs/grafana/datasources/prometheus.yml << 'EOF'
apiVersion: 1

datasources:
  - name: Prometheus
    type: prometheus
    access: proxy
    url: http://prometheus-test:9090
    isDefault: true
    editable: true
EOF

    log_success "Grafana 配置文件创建完成"
}

# 创建测试脚本
create_test_scripts() {
    log_info "创建测试脚本..."
    
    cat > tests/scripts/run_integration_tests.sh << 'EOF'
#!/bin/bash

# 运行集成测试脚本

set -e

echo "🧪 运行集成测试..."

# 启动测试环境
docker-compose -f tests/docker-compose.test.yml up -d

# 等待服务启动
echo "⏳ 等待服务启动..."
sleep 30

# 运行测试
echo "🚀 运行测试..."
cargo test --test integration_test_env

# 停止测试环境
echo "🛑 停止测试环境..."
docker-compose -f tests/docker-compose.test.yml down

echo "✅ 集成测试完成"
EOF

    chmod +x tests/scripts/run_integration_tests.sh
    
    cat > tests/scripts/cleanup_test_env.sh << 'EOF'
#!/bin/bash

# 清理测试环境脚本

set -e

echo "🧹 清理测试环境..."

# 停止并删除容器
docker-compose -f tests/docker-compose.test.yml down -v

# 删除测试数据
rm -rf tests/data/*
rm -rf tests/logs/*

# 清理Docker镜像（可选）
# docker system prune -f

echo "✅ 测试环境清理完成"
EOF

    chmod +x tests/scripts/cleanup_test_env.sh
    
    log_success "测试脚本创建完成"
}

# 创建测试数据生成器
create_test_data_generator() {
    log_info "创建测试数据生成器..."
    
    cat > tests/scripts/generate_test_data.py << 'EOF'
#!/usr/bin/env python3

import json
import random
import time
from datetime import datetime, timedelta

def generate_test_orders(count=1000):
    """生成测试订单数据"""
    orders = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    sides = ['BUY', 'SELL']
    statuses = ['NEW', 'PARTIALLY_FILLED', 'FILLED', 'CANCELLED']
    
    for i in range(count):
        order = {
            'id': f'ORDER_{i:06d}',
            'symbol': random.choice(symbols),
            'side': random.choice(sides),
            'price': round(random.uniform(0.1, 100000), 8),
            'quantity': round(random.uniform(0.001, 1000), 8),
            'status': random.choice(statuses),
            'created_at': datetime.now().isoformat(),
            'updated_at': datetime.now().isoformat()
        }
        orders.append(order)
    
    return orders

def generate_test_trades(count=500):
    """生成测试交易数据"""
    trades = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    
    for i in range(count):
        trade = {
            'id': f'TRADE_{i:06d}',
            'symbol': random.choice(symbols),
            'price': round(random.uniform(0.1, 100000), 8),
            'quantity': round(random.uniform(0.001, 1000), 8),
            'buyer_id': f'USER_{random.randint(1, 100):03d}',
            'seller_id': f'USER_{random.randint(1, 100):03d}',
            'created_at': datetime.now().isoformat()
        }
        trades.append(trade)
    
    return trades

def generate_test_market_data(count=10000):
    """生成测试市场数据"""
    market_data = []
    symbols = ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT']
    
    base_prices = {
        'BTCUSDT': 50000,
        'ETHUSDT': 3000,
        'ADAUSDT': 0.5,
        'DOTUSDT': 20
    }
    
    for i in range(count):
        symbol = random.choice(symbols)
        base_price = base_prices[symbol]
        price = base_price * (1 + random.uniform(-0.1, 0.1))
        
        data_point = {
            'symbol': symbol,
            'price': round(price, 8),
            'volume': round(random.uniform(1, 1000), 8),
            'timestamp': datetime.now().isoformat()
        }
        market_data.append(data_point)
    
    return market_data

def main():
    print("📊 生成测试数据...")
    
    # 生成各种测试数据
    orders = generate_test_orders(1000)
    trades = generate_test_trades(500)
    market_data = generate_test_market_data(10000)
    
    # 保存到文件
    with open('tests/data/test_orders.json', 'w') as f:
        json.dump(orders, f, indent=2)
    
    with open('tests/data/test_trades.json', 'w') as f:
        json.dump(trades, f, indent=2)
    
    with open('tests/data/test_market_data.json', 'w') as f:
        json.dump(market_data, f, indent=2)
    
    print(f"✅ 测试数据生成完成:")
    print(f"  - 订单: {len(orders)} 条")
    print(f"  - 交易: {len(trades)} 条")
    print(f"  - 市场数据: {len(market_data)} 条")

if __name__ == '__main__':
    main()
EOF

    chmod +x tests/scripts/generate_test_data.py
    
    log_success "测试数据生成器创建完成"
}

# 主函数
main() {
    log_info "开始设置集成测试环境..."
    
    check_dependencies
    create_test_directories
    create_docker_compose
    create_db_init_script
    create_prometheus_config
    create_grafana_config
    create_test_scripts
    create_test_data_generator
    
    log_success "集成测试环境设置完成！"
    
    echo ""
    echo "📋 下一步操作："
    echo "1. 运行测试环境: ./tests/scripts/run_integration_tests.sh"
    echo "2. 生成测试数据: python3 tests/scripts/generate_test_data.py"
    echo "3. 清理测试环境: ./tests/scripts/cleanup_test_env.sh"
    echo ""
    echo "🌐 服务地址："
    echo "  - PostgreSQL: localhost:5432"
    echo "  - Redis: localhost:6379"
    echo "  - Prometheus: http://localhost:9090"
    echo "  - Grafana: http://localhost:3000 (admin/admin)"
    echo "  - Jaeger: http://localhost:16686"
}

# 运行主函数
main "$@"
