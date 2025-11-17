//! 订单簿API接口
//! 
//! 提供订单簿操作的API接口

use crate::orderbook::{OrderBook, OrderBookError, OrderBookSnapshot};
use crate::pricelevel::{Order, OrderId, OrderSide, OrderType, TimeInForce};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// 订单簿API管理器
pub struct OrderBookApi {
    orderbook: Arc<RwLock<OrderBook>>,
}

impl OrderBookApi {
    /// 创建订单簿API
    pub fn new(symbol: &str) -> Self {
        Self {
            orderbook: Arc::new(RwLock::new(OrderBook::new(symbol))),
        }
    }
    
    /// 添加订单
    pub async fn add_order(&self, order: Order) -> Result<(), OrderBookError> {
        let mut ob = self.orderbook.write().await;
        ob.add_order(order)
    }
    
    /// 取消订单
    pub async fn cancel_order(&self, order_id: OrderId) -> Result<(), OrderBookError> {
        let mut ob = self.orderbook.write().await;
        ob.cancel_order(order_id)
    }
    
    /// 获取订单
    pub async fn get_order(&self, order_id: OrderId) -> Result<Option<Order>, OrderBookError> {
        let ob = self.orderbook.read().await;
        ob.get_order(order_id)
    }
    
    /// 创建快照
    pub async fn create_snapshot(&self, depth: usize) -> Result<OrderBookSnapshot, OrderBookError> {
        let ob = self.orderbook.read().await;
        ob.create_snapshot(depth)
    }
    
    /// 获取最佳买卖价
    pub async fn get_best_prices(&self) -> Result<(Option<u64>, Option<u64>), OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok((ob.get_best_bid(), ob.get_best_ask()))
    }
    
    /// 获取价差
    pub async fn get_spread(&self) -> Result<Option<u64>, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(ob.get_spread())
    }
    
    /// 获取中间价
    pub async fn get_mid_price(&self) -> Result<Option<f64>, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(ob.get_mid_price())
    }
    
    /// 获取订单数量
    pub async fn get_order_count(&self) -> Result<usize, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(ob.get_order_count())
    }
    
    /// 获取价格级别数量
    pub async fn get_price_level_count(&self) -> Result<(usize, usize), OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok((ob.get_bid_level_count(), ob.get_ask_level_count()))
    }
    
    /// 获取总数量
    pub async fn get_total_quantity(&self) -> Result<(u64, u64), OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok((ob.get_total_bid_quantity(), ob.get_total_ask_quantity()))
    }
}
