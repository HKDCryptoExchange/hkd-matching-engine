//! 市场数据API接口
//! 
//! 提供市场数据的API接口

use crate::orderbook::{OrderBook, OrderBookError, OrderBookSnapshot};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// 市场数据API管理器
pub struct MarketDataApi {
    orderbook: Arc<RwLock<OrderBook>>,
}

impl MarketDataApi {
    /// 创建市场数据API
    pub fn new(symbol: &str) -> Self {
        Self {
            orderbook: Arc::new(RwLock::new(OrderBook::new(symbol))),
        }
    }
    
    /// 获取订单簿快照
    pub async fn get_orderbook_snapshot(&self, depth: usize) -> Result<OrderBookSnapshot, OrderBookError> {
        let ob = self.orderbook.read().await;
        ob.create_snapshot(depth)
    }
    
    /// 获取最佳买卖价
    pub async fn get_best_prices(&self) -> Result<BestPrices, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(BestPrices {
            best_bid: ob.get_best_bid(),
            best_ask: ob.get_best_ask(),
            spread: ob.get_spread(),
            mid_price: ob.get_mid_price(),
        })
    }
    
    /// 获取价格级别
    pub async fn get_price_levels(&self, side: OrderSide, limit: usize) -> Result<Vec<PriceLevel>, OrderBookError> {
        let ob = self.orderbook.read().await;
        let snapshot = ob.create_snapshot(limit)?;
        
        let levels = match side {
            OrderSide::Buy => snapshot.bids,
            OrderSide::Sell => snapshot.asks,
        };
        
        Ok(levels.into_iter().map(|(price, quantity)| PriceLevel {
            price,
            quantity,
            side,
        }).collect())
    }
    
    /// 获取市场深度
    pub async fn get_market_depth(&self, limit: usize) -> Result<MarketDepth, OrderBookError> {
        let ob = self.orderbook.read().await;
        let snapshot = ob.create_snapshot(limit)?;
        
        Ok(MarketDepth {
            symbol: ob.get_symbol().to_string(),
            bids: snapshot.bids,
            asks: snapshot.asks,
            timestamp: snapshot.timestamp,
        })
    }
    
    /// 获取交易统计
    pub async fn get_trading_stats(&self) -> Result<TradingStats, OrderBookError> {
        let ob = self.orderbook.read().await;
        Ok(TradingStats {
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

/// 最佳价格
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestPrices {
    pub best_bid: Option<u64>,
    pub best_ask: Option<u64>,
    pub spread: Option<u64>,
    pub mid_price: Option<f64>,
}

/// 价格级别
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: u64,
    pub quantity: u64,
    pub side: OrderSide,
}

/// 市场深度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDepth {
    pub symbol: String,
    pub bids: Vec<(u64, u64)>,
    pub asks: Vec<(u64, u64)>,
    pub timestamp: u64,
}

/// 交易统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingStats {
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
