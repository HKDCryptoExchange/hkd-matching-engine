use serde::{Deserialize, Serialize};

/// WebSocket连接统计响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketMetricsResponse {
    /// 当前活跃连接数
    pub active_connections: usize,

    /// 总订阅数（所有市场）
    pub total_subscriptions: usize,

    /// 总消息数
    pub total_messages: u64,

    /// 平均连接存活时间（毫秒）
    pub avg_connection_age_ms: u64,

    /// 每个市场的订阅数
    pub subscriptions_by_market: Vec<MarketSubscription>,

    /// 采集时间戳
    pub timestamp: u64,
}

/// 单个市场的订阅信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSubscription {
    pub market_id: u64,
    pub subscriber_count: usize,
}

/// 系统整体指标响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetricsResponse {
    /// 服务器运行时间（秒）
    pub uptime_seconds: u64,

    /// WebSocket指标
    pub websocket: WebSocketMetricsResponse,

    /// 健康状态
    pub status: String,

    /// 采集时间戳
    pub timestamp: u64,
}
