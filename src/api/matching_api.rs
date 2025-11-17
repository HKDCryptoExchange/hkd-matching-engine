//! 撮合引擎API接口
//! 
//! 提供订单撮合的API接口

use crate::orderbook::{OrderBook, OrderBookError};
use crate::pricelevel::{Order, OrderId, OrderSide, OrderType, TimeInForce};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// 撮合结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingResult {
    pub matched_orders: Vec<MatchedOrder>,
    pub remaining_order: Option<Order>,
    pub total_quantity: u64,
    pub total_price: u64,
}

/// 撮合订单
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedOrder {
    pub order_id: OrderId,
    pub quantity: u64,
    pub price: u64,
    pub side: OrderSide,
}

/// 撮合引擎API管理器
pub struct MatchingApi {
    orderbook: Arc<RwLock<OrderBook>>,
}

impl MatchingApi {
    /// 创建撮合引擎API
    pub fn new(symbol: &str) -> Self {
        Self {
            orderbook: Arc::new(RwLock::new(OrderBook::new(symbol))),
        }
    }
    
    /// 撮合订单
    pub async fn match_order(&self, order: Order) -> Result<MatchingResult, OrderBookError> {
        let mut ob = self.orderbook.write().await;
        let mut result = MatchingResult {
            matched_orders: Vec::new(),
            remaining_order: None,
            total_quantity: 0,
            total_price: 0,
        };
        
        // 执行撮合逻辑
        let matches = ob.match_order(order.clone())?;
        
        for (matched_order, quantity, price) in matches {
            result.matched_orders.push(MatchedOrder {
                order_id: matched_order.id,
                quantity,
                price,
                side: matched_order.side,
            });
            result.total_quantity += quantity;
            result.total_price += price * quantity;
        }
        
        // 如果订单未完全成交，添加到订单簿
        if order.remaining_quantity > 0 {
            result.remaining_order = Some(order);
        }
        
        Ok(result)
    }
    
    /// 批量撮合订单
    pub async fn match_orders_batch(&self, orders: Vec<Order>) -> Result<Vec<MatchingResult>, OrderBookError> {
        let mut results = Vec::new();
        
        for order in orders {
            let result = self.match_order(order).await?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// 获取撮合统计
    pub async fn get_matching_stats(&self) -> Result<MatchingStats, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(MatchingStats {
            total_orders: ob.get_order_count(),
            bid_levels: ob.get_bid_level_count(),
            ask_levels: ob.get_ask_level_count(),
            total_bid_quantity: ob.get_total_bid_quantity(),
            total_ask_quantity: ob.get_total_ask_quantity(),
            best_bid: ob.get_best_bid(),
            best_ask: ob.get_best_ask(),
            spread: ob.get_spread(),
            mid_price: ob.get_mid_price(),
        })
    }
}

/// 撮合统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingStats {
    pub total_orders: usize,
    pub bid_levels: usize,
    pub ask_levels: usize,
    pub total_bid_quantity: u64,
    pub total_ask_quantity: u64,
    pub best_bid: Option<u64>,
    pub best_ask: Option<u64>,
    pub spread: Option<u64>,
    pub mid_price: Option<f64>,
}
