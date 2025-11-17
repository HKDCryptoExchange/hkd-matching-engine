# HKD Matching Engine

**高性能、低延迟的加密货币交易撮合引擎** - 适用于中心化交易所(CEX)

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Performance](https://img.shields.io/badge/TPS-302K%2B-brightgreen.svg)]()
[![Latency](https://img.shields.io/badge/latency-0.2ms-brightgreen.svg)]()

## 📊 性能指标

经过 JMeter 和 Python 严格压测验证：

| 指标 | 数值 | 测试条件 |
|------|------|----------|
| **TPS** | 302,230 req/s | 130 并发用户, 60秒 |
| **总请求** | 18,144,698 | 60秒测试 |
| **平均延迟** | 0.20 ms | P50 |
| **P95 延迟** | <1 ms | 95%请求 |
| **P99 延迟** | <2 ms | 99%请求 |
| **最大延迟** | 11 ms | 极限情况 |
| **错误率** | 0.00% | 零错误 |

## ✨ 核心特性

### 🚀 极致性能
- **超低延迟**: 亚毫秒级订单撮合
- **高吞吐量**: 30万+ TPS 持续处理能力
- **零拷贝架构**: 内存池优化，减少GC压力
- **SIMD 加速**: 批量订单并行处理

### 🔒 企业级可靠性
- **Raft 共识**: 分布式一致性保证
- **Redis 持久化**: 实时数据同步
- **故障恢复**: 自动状态恢复机制
- **完整审计**: 所有订单可追溯

### 📡 实时通信
- **WebSocket 推送**: 订单簿、成交实时更新
- **REST API**: 标准 HTTP 接口
- **gRPC 支持**: 高性能 RPC 调用
- **多播广播**: 市场数据分发

### 🔧 灵活集成
- **语言无关**: REST/WebSocket/gRPC 多协议
- **Docker 部署**: 容器化开箱即用
- **AWS 就绪**: ECR/ECS 部署配置
- **监控就绪**: Prometheus + Grafana

## 🏗️ 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                     Client Applications                      │
│          (Web, Mobile, Trading Bots, Market Makers)         │
└────────────────┬────────────────┬───────────────────────────┘
                 │                │
        ┌────────▼────────┐  ┌───▼──────────┐
        │   REST API      │  │  WebSocket   │
        │   (HTTP/JSON)   │  │  (Real-time) │
        └────────┬────────┘  └───┬──────────┘
                 │                │
        ┌────────▼────────────────▼──────────┐
        │      API Gateway & Router          │
        │  (Rate Limit, Auth, Load Balance)  │
        └────────┬───────────────────────────┘
                 │
        ┌────────▼────────────────────────────┐
        │     Order Ingestion Layer          │
        │   (MPMC Queue, Flow Control)       │
        └────────┬───────────────────────────┘
                 │
        ┌────────▼────────────────────────────┐
        │    Matching Engine Core            │
        │  ┌──────────────────────────────┐  │
        │  │   Order Book (Price-Time)    │  │
        │  │   - Buy Orders (BTreeMap)    │  │
        │  │   - Sell Orders (BTreeMap)   │  │
        │  │   - SIMD Matching            │  │
        │  └──────────────────────────────┘  │
        │  ┌──────────────────────────────┐  │
        │  │   Memory Pool Manager        │  │
        │  │   (Zero-Copy Allocation)     │  │
        │  └──────────────────────────────┘  │
        └────────┬───────────────────────────┘
                 │
        ┌────────▼────────────────────────────┐
        │     Event Broadcasting Layer       │
        │   (Multi-Queue, Backpressure)      │
        └────┬──────────┬────────────────────┘
             │          │
    ┌────────▼──┐  ┌───▼────────────┐
    │  Redis    │  │  WebSocket     │
    │  Sync     │  │  Broadcast     │
    └───────────┘  └────────────────┘
             │
        ┌────▼──────────────────────────────┐
        │     Storage & Persistence         │
        │  - ScyllaDB (Trades History)      │
        │  - ClickHouse (Analytics)         │
        │  - Redis (Order Book Snapshot)    │
        └───────────────────────────────────┘
```

### 核心模块

| 模块 | 功能 | 技术栈 |
|------|------|--------|
| **订单簿 (orderbook)** | 价格-时间优先撮合 | BTreeMap, SIMD |
| **摄取层 (ingestion)** | 高并发订单接入 | MPMC Queue, Backpressure |
| **处理层 (processing)** | 确定性撮合逻辑 | SPSC Pipeline |
| **广播层 (broadcast)** | 事件分发 | Multi-Queue |
| **存储层 (storage)** | 持久化 | Redis, ScyllaDB, ClickHouse |
| **共识层 (consensus)** | 分布式一致性 | Raft |
| **监控层 (observability)** | 可观测性 | Prometheus, OpenTelemetry |

## 🚀 快速开始

### 前置要求

- Rust 1.70+
- Redis 6.0+
- Docker (可选)

### 本地开发

```bash
# 1. 克隆仓库
git clone https://github.com/HKDCryptoExchange/hkd-matching-engine.git
cd hkd-matching-engine

# 2. 启动 Redis
docker run -d -p 6379:6379 redis:latest

# 3. 编译运行
cargo build --release
cargo run --release --bin server

# 4. 测试 API
curl http://localhost:8080/api/v1/health
```

### Docker 部署

```bash
# 构建镜像
docker build -t hkd-matching-engine .

# 运行容器
docker run -d \
  -p 8080:8080 \
  -e REDIS_URL=redis://host.docker.internal:6379 \
  hkd-matching-engine
```

## 📖 API 文档

### REST API

#### 创建订单
```http
POST /api/v1/orders
Content-Type: application/json

{
  "market_id": 1,
  "side": "buy",
  "order_type": "limit",
  "price": "50000.00",
  "quantity": "0.1",
  "user_id": "user123"
}
```

#### 取消订单
```http
DELETE /api/v1/orders/{order_id}
```

#### 获取订单簿
```http
GET /api/v1/orderbook/{market_id}
```

#### 获取性能指标
```http
GET /api/v1/metrics
```

### WebSocket

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');

// 订阅订单簿更新
ws.send(JSON.stringify({
  type: 'subscribe',
  market_id: 1,
  channels: ['orderbook', 'trades']
}));

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Order book update:', data);
};
```

## 🧪 性能测试

### Python 异步测试

```bash
python3 test_matching.py
```

### JMeter 压力测试

```bash
jmeter -n -t load-test.jmx -l results.jtl -e -o report
```

### 内置基准测试

```bash
cargo bench
```

## 🔧 配置

主要配置文件：`Cargo.toml`, `config/*.rs`

```toml
[server]
host = "0.0.0.0"
port = 8080
enable_cors = true

[redis]
url = "redis://localhost:6379"
pool_size = 10

[performance]
batch_size = 1000
worker_threads = 8
```

## 🏆 性能优化技术

1. **内存管理**
   - Bumpalo Arena 分配器
   - 对象池复用
   - 零拷贝订单处理

2. **并发控制**
   - Lock-free 数据结构
   - MPMC 无锁队列
   - SPSC 确定性管道

3. **计算优化**
   - SIMD 批量匹配
   - 价格聚合加速
   - 分支预测优化

4. **网络优化**
   - Keep-alive 连接池
   - 批量消息合并
   - 背压流控

## 🤝 集成示例

### Java/Spring Boot
```java
@Service
public class MatchingEngineClient {
    private final RestTemplate restTemplate;

    public OrderResponse createOrder(OrderRequest request) {
        return restTemplate.postForObject(
            "http://localhost:8080/api/v1/orders",
            request,
            OrderResponse.class
        );
    }
}
```

### Python
```python
import aiohttp

async def create_order(order_data):
    async with aiohttp.ClientSession() as session:
        async with session.post(
            'http://localhost:8080/api/v1/orders',
            json=order_data
        ) as response:
            return await response.json()
```

### Node.js
```javascript
const axios = require('axios');

async function createOrder(orderData) {
  const response = await axios.post(
    'http://localhost:8080/api/v1/orders',
    orderData
  );
  return response.data;
}
```

## 📊 监控

### Prometheus 指标

```prometheus
# TPS
matching_engine_orders_total

# 延迟分布
matching_engine_latency_seconds

# 订单簿深度
matching_engine_orderbook_depth
```

### Grafana 仪表盘

导入 `monitoring/grafana-dashboard.json` 查看实时性能指标。

## 🔐 安全性

- 订单签名验证
- Rate Limiting (令牌桶算法)
- 用户认证/授权
- 审计日志

## 📄 License

MIT License - 详见 [LICENSE](LICENSE) 文件

## 🙏 致谢

- Rust 生态系统
- Tokio 异步运行时
- Axum Web 框架
- Redis 团队

## 📮 联系方式

- 问题反馈: [GitHub Issues](https://github.com/HKDCryptoExchange/hkd-matching-engine/issues)
- 商业合作: contact@hkdcrypto.exchange

---

**HKD Matching Engine** - 为下一代加密货币交易所提供动力 🚀
