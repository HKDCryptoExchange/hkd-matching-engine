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
