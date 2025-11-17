# 多阶段构建 - 构建阶段
FROM rust:1.75-slim as builder

# 安装系统依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# 设置工作目录
WORKDIR /app

# 复制Cargo文件
COPY Cargo.toml Cargo.lock ./

# 创建虚拟main.rs来缓存依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs

# 构建依赖（利用Docker缓存）
RUN cargo build --release && rm -rf src

# 复制源代码
COPY src ./src
COPY benches ./benches
COPY tests ./tests

# 构建应用
RUN cargo build --release --bin matching-engine

# 运行阶段 - 最小化镜像
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# 创建非root用户
RUN groupadd -r peakpilot && useradd -r -g peakpilot peakpilot

# 设置工作目录
WORKDIR /app

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/matching-engine /app/matching-engine

# 复制配置文件
COPY --chown=peakpilot:peakpilot config/ ./config/

# 切换到非root用户
USER peakpilot

# 暴露端口
EXPOSE 8080

# 健康检查
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# 启动命令
CMD ["./matching-engine"]
