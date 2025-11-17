//! WebSocket API接口

use serde::{Deserialize, Serialize};

/// WebSocket消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebSocketMessage {
    /// 订单簿更新
    OrderBookUpdate {
        symbol: String,
        bids: Vec<(u64, u64)>,
        asks: Vec<(u64, u64)>,
    },
    /// 交易执行
    TradeExecution {
        symbol: String,
        price: u64,
        quantity: u64,
        timestamp: u64,
    },
    /// 错误消息
    Error { message: String },
}
