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
