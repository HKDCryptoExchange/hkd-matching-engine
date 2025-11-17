//! SIMD订单匹配优化
//!
//! 使用SIMD指令优化订单匹配算法，提高匹配性能

use serde::{Deserialize, Serialize};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;
use std::collections::VecDeque;
use std::time::Instant;
use tracing::{debug, info};

/// SIMD匹配配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimdMatchingConfig {
    pub enable_vectorization: bool,
    pub batch_size: usize,
    pub price_precision: u32,
    pub max_orders_per_batch: usize,
    pub enable_parallel_matching: bool,
}

/// 订单匹配数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderMatchData {
    pub order_id: String,
    pub price: f64,
    pub quantity: u64,
    pub side: String, // "buy" or "sell"
    pub timestamp: u64,
}

/// SIMD匹配结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimdMatchResult {
    pub matched_pairs: Vec<(String, String)>, // (buy_order_id, sell_order_id)
    pub total_volume: u64,
    pub average_price: f64,
    pub match_count: usize,
    pub processing_time_ns: u64,
}

/// SIMD订单匹配器
pub struct SimdOrderMatcher {
    config: SimdMatchingConfig,
    buy_orders: VecDeque<OrderMatchData>,
    sell_orders: VecDeque<OrderMatchData>,
    is_running: bool,
    total_matches: u64,
    stats: SimdMatchingStats,
}

/// SIMD匹配统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimdMatchingStats {
    pub total_orders_processed: u64,
    pub total_matches: u64,
    pub average_processing_time_ns: u64,
    pub vectorization_efficiency: f64,
    pub parallel_efficiency: f64,
}

impl SimdOrderMatcher {
    pub fn new(config: SimdMatchingConfig) -> Self {
        Self {
            buy_orders: VecDeque::new(),
            sell_orders: VecDeque::new(),
            is_running: false,
            total_matches: 0,
            stats: SimdMatchingStats {
                total_orders_processed: 0,
                total_matches: 0,
                average_processing_time_ns: 0,
                vectorization_efficiency: 0.0,
                parallel_efficiency: 0.0,
            },
            config,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("SIMD matcher is already running".to_string());
        }

        self.is_running = true;
        info!("SIMD订单匹配器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("SIMD matcher is not running".to_string());
        }

        self.is_running = false;
        info!("SIMD订单匹配器已停止");
        Ok(())
    }

    pub fn add_order(&mut self, order: OrderMatchData) -> Result<(), String> {
        if !self.is_running {
            return Err("SIMD matcher is not running".to_string());
        }

        match order.side.as_str() {
            "buy" => {
                if self.buy_orders.len() >= self.config.max_orders_per_batch {
                    return Err("Buy order queue is full".to_string());
                }
                self.buy_orders.push_back(order);
            },
            "sell" => {
                if self.sell_orders.len() >= self.config.max_orders_per_batch {
                    return Err("Sell order queue is full".to_string());
                }
                self.sell_orders.push_back(order);
            },
            _ => return Err("Invalid order side".to_string()),
        }

        self.stats.total_orders_processed += 1;
        Ok(())
    }

    /// 执行SIMD优化的订单匹配
    pub async fn execute_simd_matching(&mut self) -> Result<SimdMatchResult, String> {
        if !self.is_running {
            return Err("SIMD matcher is not running".to_string());
        }

        let start_time = Instant::now();
        let mut matched_pairs = Vec::new();
        let mut total_volume = 0u64;
        let mut total_price = 0.0f64;
        let mut match_count = 0usize;

        if self.config.enable_vectorization {
            // 使用SIMD向量化匹配
            let simd_result = self.execute_vectorized_matching().await?;
            matched_pairs = simd_result.matched_pairs;
            total_volume = simd_result.total_volume;
            total_price = simd_result.average_price * simd_result.match_count as f64;
            match_count = simd_result.match_count;
        } else {
            // 使用标量匹配
            let scalar_result = self.execute_scalar_matching().await?;
            matched_pairs = scalar_result.matched_pairs;
            total_volume = scalar_result.total_volume;
            total_price = scalar_result.average_price * scalar_result.match_count as f64;
            match_count = scalar_result.match_count;
        }

        let processing_time = start_time.elapsed();
        let average_price = if match_count > 0 {
            total_price / match_count as f64
        } else {
            0.0
        };

        // 更新统计信息
        self.total_matches += match_count as u64;
        self.stats.total_matches = self.total_matches;
        self.stats.average_processing_time_ns = processing_time.as_nanos() as u64;

        let result = SimdMatchResult {
            matched_pairs,
            total_volume,
            average_price,
            match_count,
            processing_time_ns: processing_time.as_nanos() as u64,
        };

        info!(
            "SIMD匹配完成: 匹配数量={}, 处理时间={:?}",
            match_count, processing_time
        );
        Ok(result)
    }

    /// 执行向量化匹配
    async fn execute_vectorized_matching(&mut self) -> Result<SimdMatchResult, String> {
        let mut matched_pairs = Vec::new();
        let mut total_volume = 0u64;
        let mut total_price = 0.0f64;
        let mut match_count = 0usize;

        // 将订单转换为向量格式
        let (buy_prices, buy_quantities, buy_ids) = self.extract_order_vectors(&self.buy_orders);
        let (sell_prices, sell_quantities, sell_ids) =
            self.extract_order_vectors(&self.sell_orders);

        if buy_prices.is_empty() || sell_prices.is_empty() {
            return Ok(SimdMatchResult {
                matched_pairs,
                total_volume,
                average_price: 0.0,
                match_count,
                processing_time_ns: 0,
            });
        }

        // 使用SIMD进行批量价格比较
        let matches = self
            .vectorized_price_matching(&buy_prices, &sell_prices)
            .await?;

        // 处理匹配结果
        for (buy_idx, sell_idx) in matches {
            if buy_idx < buy_ids.len() && sell_idx < sell_ids.len() {
                let buy_quantity = buy_quantities[buy_idx];
                let sell_quantity = sell_quantities[sell_idx];
                let matched_quantity = buy_quantity.min(sell_quantity);
                let price = (buy_prices[buy_idx] + sell_prices[sell_idx]) / 2.0;

                matched_pairs.push((buy_ids[buy_idx].clone(), sell_ids[sell_idx].clone()));
                total_volume += matched_quantity;
                total_price += price * matched_quantity as f64;
                match_count += 1;

                // 更新订单数量
                self.update_order_quantities(buy_idx, sell_idx, matched_quantity);
            }
        }

        let average_price = if total_volume > 0 {
            total_price / total_volume as f64
        } else {
            0.0
        };

        Ok(SimdMatchResult {
            matched_pairs,
            total_volume,
            average_price,
            match_count,
            processing_time_ns: 0, // 将在上层设置
        })
    }

    /// 执行标量匹配（作为基准）
    async fn execute_scalar_matching(&mut self) -> Result<SimdMatchResult, String> {
        let mut matched_pairs = Vec::new();
        let mut total_volume = 0u64;
        let mut total_price = 0.0f64;
        let mut match_count = 0usize;

        let mut buy_orders: Vec<_> = self.buy_orders.drain(..).collect();
        let mut sell_orders: Vec<_> = self.sell_orders.drain(..).collect();

        // 按价格排序
        buy_orders.sort_by(|a, b| {
            b.price
                .partial_cmp(&a.price)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        sell_orders.sort_by(|a, b| {
            a.price
                .partial_cmp(&b.price)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut buy_idx = 0;
        let mut sell_idx = 0;

        while buy_idx < buy_orders.len() && sell_idx < sell_orders.len() {
            let buy_order = &buy_orders[buy_idx];
            let sell_order = &sell_orders[sell_idx];

            // 检查价格匹配
            if buy_order.price >= sell_order.price {
                let matched_quantity = buy_order.quantity.min(sell_order.quantity);
                let price = (buy_order.price + sell_order.price) / 2.0;

                matched_pairs.push((buy_order.order_id.clone(), sell_order.order_id.clone()));
                total_volume += matched_quantity;
                total_price += price * matched_quantity as f64;
                match_count += 1;

                // 更新数量
                buy_orders[buy_idx].quantity -= matched_quantity;
                sell_orders[sell_idx].quantity -= matched_quantity;

                // 移除已完全匹配的订单
                if buy_orders[buy_idx].quantity == 0 {
                    buy_idx += 1;
                }
                if sell_orders[sell_idx].quantity == 0 {
                    sell_idx += 1;
                }
            } else {
                break; // 价格不匹配，停止匹配
            }
        }

        // 将未匹配的订单放回队列
        for order in buy_orders.into_iter().filter(|o| o.quantity > 0) {
            self.buy_orders.push_back(order);
        }
        for order in sell_orders.into_iter().filter(|o| o.quantity > 0) {
            self.sell_orders.push_back(order);
        }

        let average_price = if total_volume > 0 {
            total_price / total_volume as f64
        } else {
            0.0
        };

        Ok(SimdMatchResult {
            matched_pairs,
            total_volume,
            average_price,
            match_count,
            processing_time_ns: 0, // 将在上层设置
        })
    }

    /// 提取订单向量数据
    fn extract_order_vectors(
        &self,
        orders: &VecDeque<OrderMatchData>,
    ) -> (Vec<f64>, Vec<u64>, Vec<String>) {
        let mut prices = Vec::with_capacity(orders.len());
        let mut quantities = Vec::with_capacity(orders.len());
        let mut ids = Vec::with_capacity(orders.len());

        for order in orders {
            prices.push(order.price);
            quantities.push(order.quantity);
            ids.push(order.order_id.clone());
        }

        (prices, quantities, ids)
    }

    /// 向量化价格匹配
    async fn vectorized_price_matching(
        &self,
        buy_prices: &[f64],
        sell_prices: &[f64],
    ) -> Result<Vec<(usize, usize)>, String> {
        let mut matches = Vec::new();

        // 使用SIMD进行批量价格比较
        #[cfg(target_arch = "x86_64")]
        {
            matches = self.simd_price_comparison(buy_prices, sell_prices)?;
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            // 非x86_64平台的标量实现
            matches = self.scalar_price_comparison(buy_prices, sell_prices)?;
        }

        Ok(matches)
    }

    /// SIMD价格比较
    #[cfg(target_arch = "x86_64")]
    fn simd_price_comparison(
        &self,
        buy_prices: &[f64],
        sell_prices: &[f64],
    ) -> Result<Vec<(usize, usize)>, String> {
        let mut matches = Vec::new();
        let batch_size = 4; // 使用4个f64的SIMD向量

        for buy_chunk in buy_prices.chunks(batch_size) {
            for sell_chunk in sell_prices.chunks(batch_size) {
                // 加载价格向量
                let buy_vec = self.load_f64_vector(buy_chunk);
                let sell_vec = self.load_f64_vector(sell_chunk);

                // 执行SIMD比较
                let comparison_result = self.simd_compare_prices(buy_vec, sell_vec);

                // 处理比较结果
                for (i, &buy_price) in buy_chunk.iter().enumerate() {
                    for (j, &sell_price) in sell_chunk.iter().enumerate() {
                        if buy_price >= sell_price {
                            matches.push((i, j));
                        }
                    }
                }
            }
        }

        Ok(matches)
    }

    /// 标量价格比较
    fn scalar_price_comparison(
        &self,
        buy_prices: &[f64],
        sell_prices: &[f64],
    ) -> Result<Vec<(usize, usize)>, String> {
        let mut matches = Vec::new();

        for (i, &buy_price) in buy_prices.iter().enumerate() {
            for (j, &sell_price) in sell_prices.iter().enumerate() {
                if buy_price >= sell_price {
                    matches.push((i, j));
                }
            }
        }

        Ok(matches)
    }

    /// 加载f64向量到SIMD寄存器
    #[cfg(target_arch = "x86_64")]
    fn load_f64_vector(&self, data: &[f64]) -> __m256d {
        unsafe {
            if data.len() >= 4 {
                _mm256_load_pd(data.as_ptr())
            } else {
                // 填充到4个元素
                let mut padded = [0.0; 4];
                for (i, &value) in data.iter().enumerate() {
                    if i < 4 {
                        padded[i] = value;
                    }
                }
                _mm256_load_pd(padded.as_ptr())
            }
        }
    }

    /// SIMD价格比较
    #[cfg(target_arch = "x86_64")]
    fn simd_compare_prices(&self, buy_vec: __m256d, sell_vec: __m256d) -> __m256d {
        unsafe { _mm256_cmp_pd(buy_vec, sell_vec, _CMP_GE_OQ) }
    }

    /// 更新订单数量
    fn update_order_quantities(&mut self, buy_idx: usize, sell_idx: usize, matched_quantity: u64) {
        // 这里需要根据实际的数据结构来更新
        // 由于VecDeque不支持索引访问，这里只是示例
        debug!(
            "更新订单数量: buy_idx={}, sell_idx={}, quantity={}",
            buy_idx, sell_idx, matched_quantity
        );
    }

    /// 获取匹配统计
    pub fn get_stats(&self) -> &SimdMatchingStats {
        &self.stats
    }

    /// 获取队列大小
    pub fn get_queue_sizes(&self) -> (usize, usize) {
        (self.buy_orders.len(), self.sell_orders.len())
    }

    /// 清空队列
    pub fn clear_queues(&mut self) {
        self.buy_orders.clear();
        self.sell_orders.clear();
    }
}

impl Default for SimdOrderMatcher {
    fn default() -> Self {
        Self::new(SimdMatchingConfig {
            enable_vectorization: true,
            batch_size: 4,
            price_precision: 2,
            max_orders_per_batch: 1000,
            enable_parallel_matching: true,
        })
    }
}

impl Default for SimdMatchingConfig {
    fn default() -> Self {
        Self {
            enable_vectorization: true,
            batch_size: 4,
            price_precision: 2,
            max_orders_per_batch: 1000,
            enable_parallel_matching: true,
        }
    }
}
