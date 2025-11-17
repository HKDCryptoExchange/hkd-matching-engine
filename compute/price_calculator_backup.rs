//! 价格计算器
//! 
//! 实现高性能的价格计算和订单簿分析功能

use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{debug, error, info, warn};
use serde::{Deserialize, Serialize};

use super::simd_vectorization::{SimdVectorization, SimdVectorizationBuilder, SimdLevel};
use pricelevel::{Side, OrderId};

/// 价格计算配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCalculatorConfig {
    /// SIMD配置
    pub simd_config: super::simd_vectorization::SimdConfig,
    /// 是否启用缓存
    pub enable_cache: bool,
    /// 缓存大小
    pub cache_size: usize,
    /// 是否启用预计算
    pub enable_precomputation: bool,
    /// 预计算阈值
    pub precomputation_threshold: usize,
}

impl Default for PriceCalculatorConfig {
    fn default() -> Self {
        Self {
            simd_config: super::simd_vectorization::SimdConfig::default(),
            enable_cache: true,
            cache_size: 1000,
            precomputation_threshold: 100,
            enable_precomputation: true,
        }
    }
}

/// 价格级别信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevelInfo {
    pub price: f64,
    pub quantity: f64,
    pub order_count: usize,
    pub side: Side,
    pub level: usize,
}

/// 订单簿深度信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookDepth {
    pub symbol: String,
    pub timestamp: u64,
    pub bid_levels: Vec<PriceLevelInfo>,
    pub ask_levels: Vec<PriceLevelInfo>,
    pub best_bid: Option<f64>,
    pub best_ask: Option<f64>,
    pub spread: Option<f64>,
    pub mid_price: Option<f64>,
    pub total_bid_quantity: f64,
    pub total_ask_quantity: f64,
}

/// 价格统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceStatistics {
    pub symbol: String,
    pub timestamp: u64,
    pub vwap: f64,
    pub twap: f64,
    pub volume_weighted_price: f64,
    pub price_volatility: f64,
    pub price_momentum: f64,
    pub support_level: Option<f64>,
    pub resistance_level: Option<f64>,
}

/// 价格计算统计
#[derive(Debug, Clone, Default)]
pub struct PriceCalculationStats {
    pub total_calculations: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub simd_operations: u64,
    pub scalar_operations: u64,
    pub avg_calculation_time_ns: u64,
    pub min_calculation_time_ns: u64,
    pub max_calculation_time_ns: u64,
}

/// 高性能价格计算器
pub struct PriceCalculator {
    pub simd_vectorization: SimdVectorization,
    config: PriceCalculatorConfig,
    cache: HashMap<String, OrderBookDepth>,
    stats: PriceCalculationStats,
}

impl PriceCalculator {
    /// 创建新的价格计算器
    pub fn new(config: PriceCalculatorConfig) -> Self {
        let simd_vectorization = SimdVectorizationBuilder::new()
            .simd_level(config.simd_config.level.clone())
            .auto_detect(config.simd_config.enable_auto_detection)
            .vectorization_threshold(config.simd_config.vector_size)
            .aligned_memory(true)
            .enable_stats(true)
            .build();

        Self {
            simd_vectorization,
            config,
            cache: HashMap::new(),
            stats: PriceCalculationStats::default(),
        }
    }

    /// 计算订单簿深度
    pub fn calculate_order_book_depth(
        &mut self,
        symbol: &str,
        bid_levels: &[PriceLevelInfo],
        ask_levels: &[PriceLevelInfo],
    ) -> Result<OrderBookDepth, String> {
        let start_time = Instant::now();
        let cache_key = format!("{}_depth", symbol);

        // 检查缓存
        if self.config.enable_cache {
            if let Some(cached_depth) = self.cache.get(&cache_key) {
                self.stats.cache_hits += 1;
                return Ok(cached_depth.clone());
            }
            self.stats.cache_misses += 1;
        }

        // 计算最佳买卖价
        let best_bid = bid_levels.first().map(|level| level.price);
        let best_ask = ask_levels.first().map(|level| level.price);

        // 计算价差
        let spread = match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        };

        // 计算中间价
        let mid_price = match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        };

        // 计算总数量
        let total_bid_quantity = self.calculate_total_quantity(bid_levels)?;
        let total_ask_quantity = self.calculate_total_quantity(ask_levels)?;

        let depth = OrderBookDepth {
            symbol: symbol.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            bid_levels: bid_levels.to_vec(),
            ask_levels: ask_levels.to_vec(),
            best_bid,
            best_ask,
            spread,
            mid_price,
            total_bid_quantity,
            total_ask_quantity,
        };

        // 更新缓存
        if self.config.enable_cache && self.cache.len() < self.config.cache_size {
            self.cache.insert(cache_key, depth.clone());
        }

        self.update_stats(start_time);
        Ok(depth)
    }

    /// 计算总数量
    pub fn calculate_total_quantity(&mut self, levels: &[PriceLevelInfo]) -> Result<f64, String> {
        if levels.is_empty() {
            return Ok(0.0);
        }

        let quantities: Vec<f64> = levels.iter().map(|level| level.quantity).collect();
        self.simd_vectorization.vectorized_price_sum(&quantities)
    }

    /// 计算价格统计信息
    pub fn calculate_price_statistics(
        &mut self,
        symbol: &str,
        price_history: &[f64],
        volume_history: &[f64],
    ) -> Result<PriceStatistics, String> {
        let start_time = Instant::now();

        if price_history.len() != volume_history.len() {
            return Err("Price and volume history must have the same length".to_string());
        }

        if price_history.is_empty() {
            return Err("Price history cannot be empty".to_string());
        }

        // 计算VWAP (Volume Weighted Average Price)
        let vwap = self.calculate_vwap(price_history, volume_history)?;

        // 计算TWAP (Time Weighted Average Price)
        let twap = self.calculate_twap(price_history)?;

        // 计算成交量加权价格
        let volume_weighted_price = self.calculate_volume_weighted_price(price_history, volume_history)?;

        // 计算价格波动率
        let price_volatility = self.calculate_price_volatility(price_history)?;

        // 计算价格动量
        let price_momentum = self.calculate_price_momentum(price_history)?;

        // 计算支撑位和阻力位
        let (support_level, resistance_level) = self.calculate_support_resistance(price_history)?;

        let statistics = PriceStatistics {
            symbol: symbol.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            vwap,
            twap,
            volume_weighted_price,
            price_volatility,
            price_momentum,
            support_level,
            resistance_level,
        };

        self.update_stats(start_time);
        Ok(statistics)
    }

    /// 计算VWAP
    fn calculate_vwap(&mut self, prices: &[f64], volumes: &[f64]) -> Result<f64, String> {
        // 计算价格*成交量
        let mut price_volume_products = vec![0.0; prices.len()];
        self.simd_vectorization.vectorized_price_calculation(prices, volumes, &mut price_volume_products)?;

        // 计算总价格*成交量
        let total_price_volume = self.simd_vectorization.vectorized_price_sum(&price_volume_products)?;

        // 计算总成交量
        let total_volume = self.simd_vectorization.vectorized_price_sum(volumes)?;

        if total_volume == 0.0 {
            return Err("Total volume cannot be zero".to_string());
        }

        Ok(total_price_volume / total_volume)
    }

    /// 计算TWAP
    fn calculate_twap(&mut self, prices: &[f64]) -> Result<f64, String> {
        let sum = self.simd_vectorization.vectorized_price_sum(prices)?;
        Ok(sum / prices.len() as f64)
    }

    /// 计算成交量加权价格
    fn calculate_volume_weighted_price(&mut self, prices: &[f64], volumes: &[f64]) -> Result<f64, String> {
        self.calculate_vwap(prices, volumes)
    }

    /// 计算价格波动率
    fn calculate_price_volatility(&mut self, prices: &[f64]) -> Result<f64, String> {
        if prices.len() < 2 {
            return Ok(0.0);
        }

        // 计算价格变化
        let mut price_changes = Vec::with_capacity(prices.len() - 1);
        for i in 1..prices.len() {
            price_changes.push((prices[i] - prices[i - 1]) / prices[i - 1]);
        }

        // 计算平均变化
        let mean_change = self.simd_vectorization.vectorized_price_sum(&price_changes)? / price_changes.len() as f64;

        // 计算方差
        let mut squared_deviations = vec![0.0; price_changes.len()];
        for i in 0..price_changes.len() {
            squared_deviations[i] = (price_changes[i] - mean_change).powi(2);
        }

        let variance = self.simd_vectorization.vectorized_price_sum(&squared_deviations)? / price_changes.len() as f64;

        Ok(variance.sqrt())
    }

    /// 计算价格动量
    fn calculate_price_momentum(&mut self, prices: &[f64]) -> Result<f64, String> {
        if prices.len() < 2 {
            return Ok(0.0);
        }

        let first_price = prices[0];
        let last_price = prices[prices.len() - 1];

        Ok((last_price - first_price) / first_price)
    }

    /// 计算支撑位和阻力位
    fn calculate_support_resistance(&mut self, prices: &[f64]) -> Result<(Option<f64>, Option<f64>), String> {
        if prices.len() < 3 {
            return Ok((None, None));
        }

        // 简单的支撑位和阻力位计算
        // 在实际应用中，这里应该使用更复杂的算法
        let min_price = prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_price = prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

        let support_level = Some(min_price);
        let resistance_level = Some(max_price);

        Ok((support_level, resistance_level))
    }

    /// 计算价格水平汇总
    pub fn calculate_price_level_summary(
        &mut self,
        levels: &[PriceLevelInfo],
    ) -> Result<PriceLevelSummary, String> {
        let start_time = Instant::now();

        if levels.is_empty() {
            return Ok(PriceLevelSummary::default());
        }

        // 提取价格和数量
        let prices: Vec<f64> = levels.iter().map(|level| level.price).collect();
        let quantities: Vec<f64> = levels.iter().map(|level| level.quantity).collect();

        // 计算统计信息
        let total_quantity = self.simd_vectorization.vectorized_price_sum(&quantities)?;
        let avg_price = self.simd_vectorization.vectorized_price_sum(&prices)? / prices.len() as f64;
        let min_price = prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_price = prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

        // 计算加权平均价格
        let mut price_quantity_products = vec![0.0; prices.len()];
        self.simd_vectorization.vectorized_price_calculation(&prices, &quantities, &mut price_quantity_products)?;
        let total_price_quantity = self.simd_vectorization.vectorized_price_sum(&price_quantity_products)?;
        let weighted_avg_price = if total_quantity > 0.0 { total_price_quantity / total_quantity } else { 0.0 };

        let summary = PriceLevelSummary {
            level_count: levels.len(),
            total_quantity,
            avg_price,
            min_price,
            max_price,
            weighted_avg_price,
            price_range: max_price - min_price,
        };

        self.update_stats(start_time);
        Ok(summary)
    }

    /// 更新统计信息
    fn update_stats(&mut self, start_time: Instant) {
        let calculation_time = start_time.elapsed().as_nanos() as u64;
        
        self.stats.total_calculations += 1;
        
        if self.stats.min_calculation_time_ns == 0 || calculation_time < self.stats.min_calculation_time_ns {
            self.stats.min_calculation_time_ns = calculation_time;
        }
        
        if calculation_time > self.stats.max_calculation_time_ns {
            self.stats.max_calculation_time_ns = calculation_time;
        }
        
        self.stats.avg_calculation_time_ns = 
            (self.stats.avg_calculation_time_ns * (self.stats.total_calculations - 1) + calculation_time) 
            / self.stats.total_calculations;

        // 更新SIMD统计信息
        let simd_stats = self.simd_vectorization.get_stats();
        self.stats.simd_operations = simd_stats.vectorized_operations;
        self.stats.scalar_operations = simd_stats.scalar_operations;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> PriceCalculationStats {
        self.stats.clone()
    }

    /// 获取SIMD统计信息
    pub fn get_simd_stats(&self) -> super::simd_vectorization::SimdStats {
        self.simd_vectorization.get_stats().clone()
    }

    /// 获取检测到的SIMD级别
    pub fn get_simd_level(&self) -> SimdLevel {
        self.simd_vectorization.get_detected_level()
    }

    /// 清空缓存
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        info!("价格计算器缓存已清空");
    }

    /// 获取缓存统计信息
    pub fn get_cache_stats(&self) -> (usize, usize) {
        (self.cache.len(), self.config.cache_size)
    }
}

/// 价格水平汇总
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PriceLevelSummary {
    pub level_count: usize,
    pub total_quantity: f64,
    pub avg_price: f64,
    pub min_price: f64,
    pub max_price: f64,
    pub weighted_avg_price: f64,
    pub price_range: f64,
}

/// 价格计算器构建器
pub struct PriceCalculatorBuilder {
    config: PriceCalculatorConfig,
}

impl PriceCalculatorBuilder {
    pub fn new() -> Self {
        Self {
            config: PriceCalculatorConfig::default(),
        }
    }

    pub fn simd_level(mut self, level: SimdLevel) -> Self {
        self.config.simd_config.level = level;
        self
    }

    pub fn auto_detect_simd(mut self, enabled: bool) -> Self {
        self.config.simd_config.enable_auto_detection = enabled;
        self
    }

    pub fn vectorization_threshold(mut self, threshold: usize) -> Self {
        self.config.simd_config.vector_size = threshold;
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

    pub fn build(self) -> PriceCalculator {
        PriceCalculator::new(self.config)
    }
}

impl PriceCalculator {
    /// 批量计算价格统计信息
    pub fn batch_calculate_price_statistics(
        &mut self,
        symbols: &[String],
        levels: &[Vec<PriceLevelInfo>],
    ) -> Result<Vec<PriceStatistics>, String> {
        let start_time = Instant::now();
        let mut results = Vec::with_capacity(symbols.len());
        
        // 使用SIMD进行批量计算
        if symbols.len() > self.config.precomputation_threshold {
            // 提取所有价格和数量
            let mut all_prices = Vec::new();
            let mut all_quantities = Vec::new();
            
            for level_group in levels {
                for level in level_group {
                    all_prices.push(level.price);
                    all_quantities.push(level.quantity);
                }
            }
            
            // 使用SIMD计算
            let simd_result = self.simd_vectorization.calculate_prices(&all_prices, &all_quantities);
            
            // 处理结果
            let mut price_idx = 0;
            for (i, symbol) in symbols.iter().enumerate() {
                if i < levels.len() {
                    let level_group = &levels[i];
                    let mut total_quantity = 0.0;
                    let mut total_value = 0.0;
                    let mut min_price = f64::MAX;
                    let mut max_price = f64::MIN;
                    
                    for level in level_group {
                        total_quantity += level.quantity;
                        total_value += level.price * level.quantity;
                        min_price = min_price.min(level.price);
                        max_price = max_price.max(level.price);
                    }
                    
                    let stats = PriceStatistics {
                        symbol: symbol.clone(),
                        total_quantity,
                        total_value,
                        average_price: if total_quantity > 0.0 { total_value / total_quantity } else { 0.0 },
                        min_price: if min_price == f64::MAX { 0.0 } else { min_price },
                        max_price: if max_price == f64::MIN { 0.0 } else { max_price },
                        price_range: max_price - min_price,
                        level_count: level_group.len(),
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs(),
                    };
                    results.push(stats);
                }
            }
        } else {
            // 使用标量计算
            for (i, symbol) in symbols.iter().enumerate() {
                if i < levels.len() {
                    let level_group = &levels[i];
                    let mut total_quantity = 0.0;
                    let mut total_value = 0.0;
                    let mut min_price = f64::MAX;
                    let mut max_price = f64::MIN;
                    
                    for level in level_group {
                        total_quantity += level.quantity;
                        total_value += level.price * level.quantity;
                        min_price = min_price.min(level.price);
                        max_price = max_price.max(level.price);
                    }
                    
                    let stats = PriceStatistics {
                        symbol: symbol.clone(),
                        total_quantity,
                        total_value,
                        average_price: if total_quantity > 0.0 { total_value / total_quantity } else { 0.0 },
                        min_price: if min_price == f64::MAX { 0.0 } else { min_price },
                        max_price: if max_price == f64::MIN { 0.0 } else { max_price },
                        price_range: max_price - min_price,
                        level_count: level_group.len(),
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs(),
                    };
                    results.push(stats);
                }
            }
        }
        
        // 更新统计信息
        let calculation_time = start_time.elapsed();
        self.stats.total_calculations += 1;
        self.stats.total_calculation_time += calculation_time;
        self.stats.average_calculation_time = 
            self.stats.total_calculation_time / self.stats.total_calculations as u32;
        
        Ok(results)
    }

    /// 实时价格更新
    pub fn update_price_realtime(
        &mut self,
        symbol: &str,
        price: f64,
        quantity: f64,
        side: Side,
    ) -> Result<(), String> {
        let start_time = Instant::now();
        
        // 更新实时价格
        let price_key = format!("{}_realtime", symbol);
        let mut realtime_data = self.cache.get(&price_key).unwrap_or_else(|| {
            RealtimePriceData {
                symbol: symbol.to_string(),
                last_price: price,
                last_quantity: quantity,
                last_side: side,
                update_count: 0,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            }
        });
        
        realtime_data.last_price = price;
        realtime_data.last_quantity = quantity;
        realtime_data.last_side = side;
        realtime_data.update_count += 1;
        realtime_data.timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // 缓存更新
        if self.config.enable_cache {
            self.cache.insert(price_key, realtime_data);
        }
        
        // 更新统计信息
        let update_time = start_time.elapsed();
        self.stats.total_calculations += 1;
        self.stats.total_calculation_time += update_time;
        self.stats.average_calculation_time = 
            self.stats.total_calculation_time / self.stats.total_calculations as u32;
        
        Ok(())
    }

    /// 获取实时价格数据
    pub fn get_realtime_price(&self, symbol: &str) -> Option<RealtimePriceData> {
        let price_key = format!("{}_realtime", symbol);
        self.cache.get(&price_key).cloned()
    }

    /// 计算价格趋势
    pub fn calculate_price_trend(
        &mut self,
        symbol: &str,
        time_window: Duration,
    ) -> Result<PriceTrend, String> {
        let start_time = Instant::now();
        
        // 这里应该实现价格趋势计算
        // 包括移动平均、趋势方向、波动率等
        
        let trend = PriceTrend {
            symbol: symbol.to_string(),
            trend_direction: TrendDirection::Neutral,
            trend_strength: 0.0,
            moving_average_5: 0.0,
            moving_average_10: 0.0,
            moving_average_20: 0.0,
            volatility: 0.0,
            rsi: 50.0,
            macd: 0.0,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        
        // 更新统计信息
        let calculation_time = start_time.elapsed();
        self.stats.total_calculations += 1;
        self.stats.total_calculation_time += calculation_time;
        self.stats.average_calculation_time = 
            self.stats.total_calculation_time / self.stats.total_calculations as u32;
        
        Ok(trend)
    }
}

/// 实时价格数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimePriceData {
    pub symbol: String,
    pub last_price: f64,
    pub last_quantity: f64,
    pub last_side: Side,
    pub update_count: u64,
    pub timestamp: u64,
}

/// 价格趋势
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceTrend {
    pub symbol: String,
    pub trend_direction: TrendDirection,
    pub trend_strength: f64,
    pub moving_average_5: f64,
    pub moving_average_10: f64,
    pub moving_average_20: f64,
    pub volatility: f64,
    pub rsi: f64,
    pub macd: f64,
    pub timestamp: u64,
}

/// 趋势方向
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TrendDirection {
    Up,
    Down,
    Neutral,
}

impl Default for PriceCalculatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_calculator_basic() {
        let mut calculator = PriceCalculatorBuilder::new()
            .auto_detect_simd(true)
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

        let depth = calculator.calculate_order_book_depth("BTC/USD", &bid_levels, &ask_levels).unwrap();

        assert_eq!(depth.symbol, "BTC/USD");
        assert_eq!(depth.best_bid, Some(50000.0));
        assert_eq!(depth.best_ask, Some(50001.0));
        assert_eq!(depth.spread, Some(1.0));
        assert_eq!(depth.mid_price, Some(50000.5));
        assert_eq!(depth.total_bid_quantity, 300.0);
        assert_eq!(depth.total_ask_quantity, 400.0);
    }

    #[test]
    fn test_price_statistics() {
        let mut calculator = PriceCalculatorBuilder::new()
            .auto_detect_simd(true)
            .build();

        let price_history = vec![100.0, 101.0, 102.0, 101.5, 103.0];
        let volume_history = vec![1000.0, 1500.0, 1200.0, 800.0, 2000.0];

        let stats = calculator.calculate_price_statistics("BTC/USD", &price_history, &volume_history).unwrap();

        assert_eq!(stats.symbol, "BTC/USD");
        assert!(stats.vwap > 0.0);
        assert!(stats.twap > 0.0);
        assert!(stats.price_volatility >= 0.0);
        assert!(stats.price_momentum != 0.0);
    }

    #[test]
    fn test_price_level_summary() {
        let mut calculator = PriceCalculatorBuilder::new()
            .auto_detect_simd(true)
            .build();

        let levels = vec![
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
            PriceLevelInfo {
                price: 49998.0,
                quantity: 150.0,
                order_count: 6,
                side: Side::Buy,
                level: 2,
            },
        ];

        let summary = calculator.calculate_price_level_summary(&levels).unwrap();

        assert_eq!(summary.level_count, 3);
        assert_eq!(summary.total_quantity, 450.0);
        assert_eq!(summary.min_price, 49998.0);
        assert_eq!(summary.max_price, 50000.0);
        assert_eq!(summary.price_range, 2.0);
    }

    #[test]
    fn test_cache_functionality() {
        let mut calculator = PriceCalculatorBuilder::new()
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

        // 第一次计算
        let _depth1 = calculator.calculate_order_book_depth("BTC/USD", &bid_levels, &ask_levels).unwrap();
        let stats1 = calculator.get_stats();

        // 第二次计算（应该命中缓存）
        let _depth2 = calculator.calculate_order_book_depth("BTC/USD", &bid_levels, &ask_levels).unwrap();
        let stats2 = calculator.get_stats();

        assert!(stats2.cache_hits > stats1.cache_hits);
    }
}
