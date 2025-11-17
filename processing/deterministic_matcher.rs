//! 确定性匹配器
//!
//! 实现确定性的订单匹配算法

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// 匹配结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub order_id: String,
    pub matched_orders: Vec<String>,
    pub total_quantity: u64,
    pub average_price: f64,
    pub timestamp: u64,
}

/// 确定性匹配器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterministicMatcherConfig {
    pub max_order_queue_size: usize,
    pub matching_timeout: Duration,
    pub price_precision: u32,
    pub enabled: bool,
}

/// 确定性匹配器
pub struct DeterministicMatcher {
    config: DeterministicMatcherConfig,
    buy_orders: VecDeque<String>,
    sell_orders: VecDeque<String>,
    is_running: bool,
    match_count: u64,
}

impl DeterministicMatcher {
    pub fn new(config: DeterministicMatcherConfig) -> Self {
        Self {
            buy_orders: VecDeque::new(),
            sell_orders: VecDeque::new(),
            is_running: false,
            match_count: 0,
            config,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Deterministic matcher is already running".to_string());
        }

        self.is_running = true;
        info!("确定性匹配器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Deterministic matcher is not running".to_string());
        }

        self.is_running = false;
        info!("确定性匹配器已停止");
        Ok(())
    }

    pub fn add_buy_order(&mut self, order_data: String) -> Result<(), String> {
        if !self.is_running {
            return Err("Deterministic matcher is not running".to_string());
        }

        if self.buy_orders.len() >= self.config.max_order_queue_size {
            return Err("Buy order queue is full".to_string());
        }

        self.buy_orders.push_back(order_data);
        info!("添加买单");
        Ok(())
    }

    pub fn add_sell_order(&mut self, order_data: String) -> Result<(), String> {
        if !self.is_running {
            return Err("Deterministic matcher is not running".to_string());
        }

        if self.sell_orders.len() >= self.config.max_order_queue_size {
            return Err("Sell order queue is full".to_string());
        }

        self.sell_orders.push_back(order_data);
        info!("添加卖单");
        Ok(())
    }

    pub async fn execute_matching(&mut self) -> Result<Vec<MatchResult>, String> {
        if !self.is_running {
            return Err("Deterministic matcher is not running".to_string());
        }

        let mut results = Vec::new();
        let start_time = Instant::now();

        while let (Some(buy_order), Some(sell_order)) =
            (self.buy_orders.pop_front(), self.sell_orders.pop_front())
        {
            if start_time.elapsed() > self.config.matching_timeout {
                warn!("匹配超时，停止处理");
                break;
            }

            let match_result = self.create_match_result(&buy_order, &sell_order);
            results.push(match_result);
            self.match_count += 1;
        }

        info!("执行匹配完成: 匹配数量={}", results.len());
        Ok(results)
    }

    fn create_match_result(&self, buy_order: &str, sell_order: &str) -> MatchResult {
        MatchResult {
            order_id: format!("match_{}", self.match_count),
            matched_orders: vec![buy_order.to_string(), sell_order.to_string()],
            total_quantity: 100,  // 模拟数量
            average_price: 100.0, // 模拟价格
            timestamp: Instant::now().elapsed().as_millis() as u64,
        }
    }

    pub fn get_queue_sizes(&self) -> (usize, usize) {
        (self.buy_orders.len(), self.sell_orders.len())
    }

    pub fn get_match_count(&self) -> u64 {
        self.match_count
    }
}

impl Default for DeterministicMatcher {
    fn default() -> Self {
        Self::new(DeterministicMatcherConfig {
            max_order_queue_size: 10000,
            matching_timeout: Duration::from_secs(1),
            price_precision: 2,
            enabled: true,
        })
    }
}
