use serde::{Deserialize, Serialize};

/// 单笔交易记录（用于API响应）
#[derive(Debug, Serialize, Clone)]
pub struct TradeRecord {
    /// 唯一交易ID
    pub trade_id: String,
    /// 市场ID
    pub market_id: u64,
    /// 交易对符号
    pub symbol: String,
    /// Taker方向 ("buy" 或 "sell")
    pub side: String,
    /// 成交价格（格式化为字符串，2位小数）
    pub price: String,
    /// 成交数量（格式化为字符串，8位小数）
    pub size: String,
    /// 成交时间戳（微秒级Unix时间）
    pub timestamp: u64,
    /// Maker订单ID
    pub maker_order_id: String,
    /// Taker订单ID
    pub taker_order_id: String,
}

/// 交易历史查询响应
#[derive(Debug, Serialize, Clone)]
pub struct TradeHistoryResponse {
    /// 交易记录列表
    pub trades: Vec<TradeRecord>,
    /// 总记录数
    pub total_count: usize,
    /// 是否还有更多记录
    pub has_more: bool,
}

/// 交易历史查询请求参数
#[derive(Debug, Deserialize, Clone)]
pub struct TradeHistoryQuery {
    /// 返回记录数限制（默认50，最大100）
    pub limit: Option<usize>,
    /// 获取此时间戳之前的记录（微秒）
    pub before: Option<u64>,
    /// 获取此时间戳之后的记录（微秒）
    pub after: Option<u64>,
}

impl Default for TradeHistoryQuery {
    fn default() -> Self {
        Self {
            limit: Some(50),
            before: None,
            after: None,
        }
    }
}

impl TradeHistoryQuery {
    /// 获取有效的limit值（应用默认值和最大值限制）
    pub fn get_limit(&self) -> usize {
        self.limit.unwrap_or(50).min(100).max(1)
    }
}
