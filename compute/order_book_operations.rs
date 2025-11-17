//! 订单簿操作
//!
//! 实现高性能的订单簿分析和操作功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;
use tracing::info;

use super::price_calculator::{PriceCalculator, PriceCalculatorBuilder, PriceLevelInfo};
use super::simd_vectorization::SimdLevel;
use pricelevel::Side;

/// 订单簿操作配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookOperationsConfig {
    /// 是否启用SIMD优化
    pub enable_simd: bool,
    /// SIMD级别
    pub simd_level: SimdLevel,
    /// 是否启用缓存
    pub enable_cache: bool,
    /// 缓存大小
    pub cache_size: usize,
    /// 是否启用预计算
    pub enable_precomputation: bool,
    /// 预计算阈值
    pub precomputation_threshold: usize,
}

impl Default for OrderBookOperationsConfig {
    fn default() -> Self {
        Self {
            enable_simd: true,
            simd_level: SimdLevel::None,
            enable_cache: true,
            cache_size: 1000,
            enable_precomputation: true,
            precomputation_threshold: 100,
        }
    }
}

/// 订单簿分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookAnalysis {
    pub symbol: String,
    pub timestamp: u64,
    pub imbalance_ratio: f64,
    pub liquidity_ratio: f64,
    pub price_impact: f64,
    pub market_depth: f64,
    pub order_flow_imbalance: f64,
    pub volatility_estimate: f64,
    pub support_resistance_levels: Vec<f64>,
}

/// 订单簿操作统计
#[derive(Debug, Clone, Default)]
pub struct OrderBookOperationsStats {
    pub total_operations: u64,
    pub analysis_operations: u64,
    pub matching_operations: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub simd_operations: u64,
    pub scalar_operations: u64,
    pub avg_operation_time_ns: u64,
    pub min_operation_time_ns: u64,
    pub max_operation_time_ns: u64,
}

/// 高性能订单簿操作器
pub struct OrderBookOperations {
    price_calculator: PriceCalculator,
    config: OrderBookOperationsConfig,
    cache: HashMap<String, OrderBookAnalysis>,
    stats: OrderBookOperationsStats,
}

impl OrderBookOperations {
    /// 创建新的订单簿操作器
    pub fn new(config: OrderBookOperationsConfig) -> Self {
        let price_calculator = PriceCalculatorBuilder::new()
            .simd_level(config.simd_level.clone())
            .auto_detect_simd(config.enable_simd)
            .enable_cache(config.enable_cache)
            .cache_size(config.cache_size)
            .enable_precomputation(config.enable_precomputation)
            .precomputation_threshold(config.precomputation_threshold)
            .build();

        Self {
            price_calculator,
            config,
            cache: HashMap::new(),
            stats: OrderBookOperationsStats::default(),
        }
    }

    /// 分析订单簿
    pub fn analyze_order_book(
        &mut self,
        symbol: &str,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<OrderBookAnalysis, String> {
        let start_time = Instant::now();
        let cache_key = format!("{}_analysis", symbol);

        // 检查缓存
        if self.config.enable_cache {
            if let Some(cached_analysis) = self.cache.get(&cache_key) {
                self.stats.cache_hits += 1;
                return Ok(cached_analysis.clone());
            }
            self.stats.cache_misses += 1;
        }

        // 计算订单簿不平衡比率
        let imbalance_ratio = self.calculate_imbalance_ratio(bid_levels, ask_levels)?;

        // 计算流动性比率
        let liquidity_ratio = self.calculate_liquidity_ratio(bid_levels, ask_levels)?;

        // 计算价格影响
        let price_impact = self.calculate_price_impact(bid_levels, ask_levels)?;

        // 计算市场深度
        let market_depth = self.calculate_market_depth(bid_levels, ask_levels)?;

        // 计算订单流不平衡
        let order_flow_imbalance = self.calculate_order_flow_imbalance(bid_levels, ask_levels)?;

        // 计算波动率估计
        let volatility_estimate = self.calculate_volatility_estimate(bid_levels, ask_levels)?;

        // 计算支撑阻力位
        let support_resistance_levels =
            self.calculate_support_resistance_levels(bid_levels, ask_levels)?;

        let analysis = OrderBookAnalysis {
            symbol: symbol.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            imbalance_ratio,
            liquidity_ratio,
            price_impact,
            market_depth,
            order_flow_imbalance,
            volatility_estimate,
            support_resistance_levels,
        };

        // 更新缓存
        if self.config.enable_cache && self.cache.len() < self.config.cache_size {
            self.cache.insert(cache_key, analysis.clone());
        }

        self.update_stats(start_time, true);
        Ok(analysis)
    }

    /// 计算订单簿不平衡比率
    fn calculate_imbalance_ratio(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let bid_quantity = self.price_calculator.calculate_total_quantity(bid_levels)?;
        let ask_quantity = self.price_calculator.calculate_total_quantity(ask_levels)?;

        let total_quantity = bid_quantity + ask_quantity;
        if total_quantity == 0.0 {
            return Ok(0.0);
        }

        Ok((bid_quantity - ask_quantity) / total_quantity)
    }

    /// 计算流动性比率
    fn calculate_liquidity_ratio(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let bid_quantity = self.price_calculator.calculate_total_quantity(bid_levels)?;
        let ask_quantity = self.price_calculator.calculate_total_quantity(ask_levels)?;

        let total_quantity = bid_quantity + ask_quantity;
        if total_quantity == 0.0 {
            return Ok(0.0);
        }

        // 计算加权平均价格
        let bid_prices: Vec<f64> = bid_levels.iter().map(|level| level.price).collect();
        let bid_quantities: Vec<f64> = bid_levels.iter().map(|level| level.quantity).collect();
        let ask_prices: Vec<f64> = ask_levels.iter().map(|level| level.price).collect();
        let ask_quantities: Vec<f64> = ask_levels.iter().map(|level| level.quantity).collect();

        let bid_weighted_price = if !bid_prices.is_empty() {
            let mut price_quantity_products = vec![0.0; bid_prices.len()];
            self.price_calculator
                .simd_vectorization
                .vectorized_price_calculation(
                    &bid_prices,
                    &bid_quantities,
                    &mut price_quantity_products,
                )?;
            let total_price_quantity = self
                .price_calculator
                .simd_vectorization
                .vectorized_price_sum(&price_quantity_products)?;
            if bid_quantity > 0.0 {
                total_price_quantity / bid_quantity
            } else {
                0.0
            }
        } else {
            0.0
        };

        let ask_weighted_price = if !ask_prices.is_empty() {
            let mut price_quantity_products = vec![0.0; ask_prices.len()];
            self.price_calculator
                .simd_vectorization
                .vectorized_price_calculation(
                    &ask_prices,
                    &ask_quantities,
                    &mut price_quantity_products,
                )?;
            let total_price_quantity = self
                .price_calculator
                .simd_vectorization
                .vectorized_price_sum(&price_quantity_products)?;
            if ask_quantity > 0.0 {
                total_price_quantity / ask_quantity
            } else {
                0.0
            }
        } else {
            0.0
        };

        if ask_weighted_price == 0.0 {
            return Ok(0.0);
        }

        Ok(bid_weighted_price / ask_weighted_price)
    }

    /// 计算价格影响
    fn calculate_price_impact(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        if bid_levels.is_empty() || ask_levels.is_empty() {
            return Ok(0.0);
        }

        let best_bid = bid_levels[0].price;
        let best_ask = ask_levels[0].price;
        let mid_price = (best_bid + best_ask) / 2.0;

        // 计算前5个价格级别的平均价格影响
        let mut total_impact = 0.0;
        let mut level_count = 0;

        for i in 0..5.min(bid_levels.len()) {
            let level_price = bid_levels[i].price;
            let impact = (mid_price - level_price).abs() / mid_price;
            total_impact += impact;
            level_count += 1;
        }

        for i in 0..5.min(ask_levels.len()) {
            let level_price = ask_levels[i].price;
            let impact = (level_price - mid_price).abs() / mid_price;
            total_impact += impact;
            level_count += 1;
        }

        if level_count == 0 {
            return Ok(0.0);
        }

        Ok(total_impact / level_count as f64)
    }

    /// 计算市场深度
    fn calculate_market_depth(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let bid_quantity = self.price_calculator.calculate_total_quantity(bid_levels)?;
        let ask_quantity = self.price_calculator.calculate_total_quantity(ask_levels)?;

        // 市场深度 = 总流动性 / 价格范围
        let total_quantity = bid_quantity + ask_quantity;

        if bid_levels.is_empty() || ask_levels.is_empty() {
            return Ok(0.0);
        }

        let best_bid = bid_levels[0].price;
        let best_ask = ask_levels[0].price;
        let price_range = best_ask - best_bid;

        if price_range == 0.0 {
            return Ok(0.0);
        }

        Ok(total_quantity / price_range)
    }

    /// 计算订单流不平衡
    fn calculate_order_flow_imbalance(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let bid_order_count: usize = bid_levels.iter().map(|level| level.order_count).sum();
        let ask_order_count: usize = ask_levels.iter().map(|level| level.order_count).sum();

        let total_order_count = bid_order_count + ask_order_count;
        if total_order_count == 0 {
            return Ok(0.0);
        }

        Ok((bid_order_count as f64 - ask_order_count as f64) / total_order_count as f64)
    }

    /// 计算波动率估计
    fn calculate_volatility_estimate(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        if bid_levels.len() < 2 && ask_levels.len() < 2 {
            return Ok(0.0);
        }

        let mut all_prices = Vec::new();
        all_prices.extend(bid_levels.iter().map(|level| level.price));
        all_prices.extend(ask_levels.iter().map(|level| level.price));

        if all_prices.len() < 2 {
            return Ok(0.0);
        }

        // 计算价格变化
        let mut price_changes = Vec::with_capacity(all_prices.len() - 1);
        for i in 1..all_prices.len() {
            price_changes.push((all_prices[i] - all_prices[i - 1]) / all_prices[i - 1]);
        }

        // 计算平均变化
        let mean_change = self
            .price_calculator
            .simd_vectorization
            .vectorized_price_sum(&price_changes)?
            / price_changes.len() as f64;

        // 计算方差
        let mut squared_deviations = vec![0.0; price_changes.len()];
        for i in 0..price_changes.len() {
            squared_deviations[i] = (price_changes[i] - mean_change).powi(2);
        }

        let variance = self
            .price_calculator
            .simd_vectorization
            .vectorized_price_sum(&squared_deviations)?
            / price_changes.len() as f64;

        Ok(variance.sqrt())
    }

    /// 计算支撑阻力位
    fn calculate_support_resistance_levels(
        &mut self,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<Vec<f64>, String> {
        let mut all_prices = Vec::new();
        all_prices.extend(bid_levels.iter().map(|level| level.price));
        all_prices.extend(ask_levels.iter().map(|level| level.price));

        if all_prices.is_empty() {
            return Ok(Vec::new());
        }

        // 简单的支撑阻力位计算
        // 在实际应用中，这里应该使用更复杂的算法
        let min_price = all_prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_price = all_prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let mid_price = (min_price + max_price) / 2.0;

        Ok(vec![min_price, mid_price, max_price])
    }

    /// 计算订单匹配概率
    pub fn calculate_matching_probability(
        &mut self,
        _symbol: &str,
        side: Side,
        price: f64,
        _quantity: f64,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let start_time = Instant::now();

        let target_levels = match side {
            Side::Buy => ask_levels,
            Side::Sell => bid_levels,
        };

        if target_levels.is_empty() {
            self.update_stats(start_time, false);
            return Ok(0.0);
        }

        let mut total_quantity = 0.0;
        let mut matching_quantity = 0.0;

        for level in target_levels {
            total_quantity += level.quantity;

            let is_match = match side {
                Side::Buy => price >= level.price,
                Side::Sell => price <= level.price,
            };

            if is_match {
                matching_quantity += level.quantity;
            }
        }

        let probability = if total_quantity > 0.0 {
            matching_quantity / total_quantity
        } else {
            0.0
        };

        self.update_stats(start_time, false);
        Ok(probability)
    }

    /// 计算最优执行价格
    pub fn calculate_optimal_execution_price(
        &mut self,
        _symbol: &str,
        side: Side,
        quantity: f64,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<f64, String> {
        let start_time = Instant::now();

        let target_levels = match side {
            Side::Buy => ask_levels,
            Side::Sell => bid_levels,
        };

        if target_levels.is_empty() {
            self.update_stats(start_time, false);
            return Err("No target levels available".to_string());
        }

        let mut remaining_quantity = quantity;
        let mut total_cost = 0.0;

        for level in target_levels {
            if remaining_quantity <= 0.0 {
                break;
            }

            let level_quantity = level.quantity.min(remaining_quantity);
            total_cost += level_quantity * level.price;
            remaining_quantity -= level_quantity;
        }

        if remaining_quantity > 0.0 {
            self.update_stats(start_time, false);
            return Err("Insufficient liquidity".to_string());
        }

        let optimal_price = total_cost / quantity;

        self.update_stats(start_time, false);
        Ok(optimal_price)
    }

    /// 更新统计信息
    fn update_stats(&mut self, start_time: Instant, is_analysis: bool) {
        let operation_time = start_time.elapsed().as_nanos() as u64;

        self.stats.total_operations += 1;

        if is_analysis {
            self.stats.analysis_operations += 1;
        } else {
            self.stats.matching_operations += 1;
        }

        if self.stats.min_operation_time_ns == 0
            || operation_time < self.stats.min_operation_time_ns
        {
            self.stats.min_operation_time_ns = operation_time;
        }

        if operation_time > self.stats.max_operation_time_ns {
            self.stats.max_operation_time_ns = operation_time;
        }

        self.stats.avg_operation_time_ns =
            (self.stats.avg_operation_time_ns * (self.stats.total_operations - 1) + operation_time)
                / self.stats.total_operations;

        // 更新SIMD统计信息
        let simd_stats = self.price_calculator.get_simd_stats();
        self.stats.simd_operations = simd_stats.vectorized_operations;
        self.stats.scalar_operations = simd_stats.scalar_operations;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> OrderBookOperationsStats {
        self.stats.clone()
    }

    /// 获取价格计算器统计信息
    pub fn get_price_calculator_stats(&self) -> super::price_calculator::PriceCalculationStats {
        self.price_calculator.get_stats()
    }

    /// 获取SIMD统计信息
    pub fn get_simd_stats(&self) -> super::simd_vectorization::SimdStats {
        self.price_calculator.get_simd_stats()
    }

    /// 获取检测到的SIMD级别
    pub fn get_simd_level(&self) -> SimdLevel {
        self.price_calculator.get_simd_level()
    }

    /// 清空缓存
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.price_calculator.clear_cache();
        info!("订单簿操作器缓存已清空");
    }

    /// 获取缓存统计信息
    pub fn get_cache_stats(&self) -> (usize, usize) {
        (self.cache.len(), self.config.cache_size)
    }
}

/// 订单簿操作器构建器
pub struct OrderBookOperationsBuilder {
    config: OrderBookOperationsConfig,
}

impl OrderBookOperationsBuilder {
    pub fn new() -> Self {
        Self {
            config: OrderBookOperationsConfig::default(),
        }
    }

    pub fn enable_simd(mut self, enabled: bool) -> Self {
        self.config.enable_simd = enabled;
        self
    }

    pub fn simd_level(mut self, level: SimdLevel) -> Self {
        self.config.simd_level = level;
        self
    }

    pub fn enable_cache(mut self, enabled: bool) -> Self {
        self.config.enable_cache = enabled;
        self
    }

    pub fn cache_size(mut self, size: usize) -> Self {
        self.config.cache_size = size;
        self
    }

    pub fn enable_precomputation(mut self, enabled: bool) -> Self {
        self.config.enable_precomputation = enabled;
        self
    }

    pub fn precomputation_threshold(mut self, threshold: usize) -> Self {
        self.config.precomputation_threshold = threshold;
        self
    }

    pub fn build(self) -> OrderBookOperations {
        OrderBookOperations::new(self.config)
    }
}

impl Default for OrderBookOperationsBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_book_analysis() {
        let mut operations = OrderBookOperationsBuilder::new()
            .enable_simd(true)
            .enable_cache(true)
            .build();

        let bid_levels = vec![
            PriceLevelInfo {
                price: 50000.0,
                quantity: 100.0,
                order_count: 5,
                side: Side::Buy,
                level: 0,
            },
            PriceLevelInfo {
                price: 49999.0,
                quantity: 200.0,
                order_count: 8,
                side: Side::Buy,
                level: 1,
            },
        ];

        let ask_levels = vec![
            PriceLevelInfo {
                price: 50001.0,
                quantity: 150.0,
                order_count: 6,
                side: Side::Sell,
                level: 0,
            },
            PriceLevelInfo {
                price: 50002.0,
                quantity: 250.0,
                order_count: 10,
                side: Side::Sell,
                level: 1,
            },
        ];

        let analysis = operations
            .analyze_order_book("BTC/USD", &bid_levels, &ask_levels)
            .unwrap();

        assert_eq!(analysis.symbol, "BTC/USD");
        assert!(analysis.imbalance_ratio >= -1.0 && analysis.imbalance_ratio <= 1.0);
        assert!(analysis.liquidity_ratio > 0.0);
        assert!(analysis.price_impact >= 0.0);
        assert!(analysis.market_depth > 0.0);
        assert!(analysis.order_flow_imbalance >= -1.0 && analysis.order_flow_imbalance <= 1.0);
        assert!(analysis.volatility_estimate >= 0.0);
        assert!(!analysis.support_resistance_levels.is_empty());
    }

    #[test]
    fn test_matching_probability() {
        let mut operations = OrderBookOperationsBuilder::new().enable_simd(true).build();

        let bid_levels = vec![PriceLevelInfo {
            price: 50000.0,
            quantity: 100.0,
            order_count: 5,
            side: Side::Buy,
            level: 0,
        }];

        let ask_levels = vec![PriceLevelInfo {
            price: 50001.0,
            quantity: 150.0,
            order_count: 6,
            side: Side::Sell,
            level: 0,
        }];

        let probability = operations
            .calculate_matching_probability(
                "BTC/USD",
                Side::Buy,
                50001.0,
                100.0,
                &bid_levels,
                &ask_levels,
            )
            .unwrap();

        assert!(probability >= 0.0 && probability <= 1.0);
    }

    #[test]
    fn test_optimal_execution_price() {
        let mut operations = OrderBookOperationsBuilder::new().enable_simd(true).build();

        let bid_levels = vec![PriceLevelInfo {
            price: 50000.0,
            quantity: 100.0,
            order_count: 5,
            side: Side::Buy,
            level: 0,
        }];

        let ask_levels = vec![PriceLevelInfo {
            price: 50001.0,
            quantity: 150.0,
            order_count: 6,
            side: Side::Sell,
            level: 0,
        }];

        let optimal_price = operations
            .calculate_optimal_execution_price(
                "BTC/USD",
                Side::Buy,
                100.0,
                &bid_levels,
                &ask_levels,
            )
            .unwrap();

        assert!(optimal_price > 0.0);
        assert_eq!(optimal_price, 50001.0);
    }

    #[test]
    fn test_cache_functionality() {
        let mut operations = OrderBookOperationsBuilder::new()
            .enable_cache(true)
            .cache_size(10)
            .build();

        let bid_levels = vec![PriceLevelInfo {
            price: 50000.0,
            quantity: 100.0,
            order_count: 5,
            side: Side::Buy,
            level: 0,
        }];

        let ask_levels = vec![PriceLevelInfo {
            price: 50001.0,
            quantity: 150.0,
            order_count: 6,
            side: Side::Sell,
            level: 0,
        }];

        // 第一次分析
        let _analysis1 = operations
            .analyze_order_book("BTC/USD", &bid_levels, &ask_levels)
            .unwrap();
        let stats1 = operations.get_stats();

        // 第二次分析（应该命中缓存）
        let _analysis2 = operations
            .analyze_order_book("BTC/USD", &bid_levels, &ask_levels)
            .unwrap();
        let stats2 = operations.get_stats();

        assert!(stats2.cache_hits > stats1.cache_hits);
    }
}
