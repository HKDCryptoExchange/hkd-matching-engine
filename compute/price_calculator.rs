//! 价格计算器
//!
//! 实现高性能的价格计算和订单簿分析功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;
use tracing::info;

use super::simd_vectorization::{SimdLevel, SimdVectorization, SimdVectorizationBuilder};
use pricelevel::Side;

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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCalculationStats {
    pub total_calculations: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub avg_calculation_time_ns: u64,
}

impl Default for PriceCalculationStats {
    fn default() -> Self {
        Self {
            total_calculations: 0,
            cache_hits: 0,
            cache_misses: 0,
            avg_calculation_time_ns: 0,
        }
    }
}

/// 价格计算器
pub struct PriceCalculator {
    config: PriceCalculatorConfig,
    pub simd_vectorization: SimdVectorization,
    cache: HashMap<String, OrderBookDepth>,
    stats: PriceCalculationStats,
}

impl PriceCalculator {
    /// 创建新的价格计算器
    pub fn new(config: PriceCalculatorConfig) -> Self {
        let simd_vectorization = SimdVectorizationBuilder::new()
            .simd_level(config.simd_config.level.clone())
            .auto_detect(config.simd_config.enable_auto_detection)
            .build();

        Self {
            config,
            simd_vectorization,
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

        // 更新统计信息
        let calculation_time = start_time.elapsed();
        self.stats.total_calculations += 1;
        self.stats.avg_calculation_time_ns = calculation_time.as_nanos() as u64;

        // 缓存结果
        if self.config.enable_cache && self.cache.len() < self.config.cache_size {
            self.cache.insert(cache_key, depth.clone());
        }

        Ok(depth)
    }

    /// 计算总数量
    pub fn calculate_total_quantity(&mut self, levels: &[PriceLevelInfo]) -> Result<f64, String> {
        if levels.is_empty() {
            return Ok(0.0);
        }

        // 使用SIMD优化计算
        if levels.len() > self.config.precomputation_threshold {
            let quantities: Vec<f64> = levels.iter().map(|level| level.quantity).collect();
            let prices: Vec<f64> = levels.iter().map(|level| level.price).collect();

            // 使用SIMD计算
            let _simd_result = self
                .simd_vectorization
                .calculate_prices_vectorized(&prices, &quantities);

            // 计算总和
            Ok(quantities.iter().sum())
        } else {
            // 使用标量计算
            Ok(levels.iter().map(|level| level.quantity).sum())
        }
    }

    /// 计算价格统计信息
    pub fn calculate_price_statistics(
        &mut self,
        symbol: &str,
        levels: &[PriceLevelInfo],
    ) -> Result<PriceStatistics, String> {
        let start_time = Instant::now();
        let cache_key = format!("{}_stats", symbol);

        // 检查缓存
        if self.config.enable_cache {
            if let Some(_cached_stats) = self.cache.get(&cache_key) {
                self.stats.cache_hits += 1;
                // 这里需要从OrderBookDepth转换为PriceStatistics
                // 暂时跳过缓存
            }
            self.stats.cache_misses += 1;
        }

        if levels.is_empty() {
            return Ok(PriceStatistics {
                symbol: symbol.to_string(),
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                vwap: 0.0,
                twap: 0.0,
                volume_weighted_price: 0.0,
                price_volatility: 0.0,
                price_momentum: 0.0,
                support_level: None,
                resistance_level: None,
            });
        }

        // 计算基本统计信息
        let total_quantity: f64 = levels.iter().map(|level| level.quantity).sum();
        let total_value: f64 = levels
            .iter()
            .map(|level| level.price * level.quantity)
            .sum();
        let prices: Vec<f64> = levels.iter().map(|level| level.price).collect();
        let min_price = prices.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_price = prices.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

        // 计算VWAP
        let vwap = if total_quantity > 0.0 {
            total_value / total_quantity
        } else {
            0.0
        };

        // 计算TWAP
        let twap = if !prices.is_empty() {
            prices.iter().sum::<f64>() / prices.len() as f64
        } else {
            0.0
        };

        // 计算价格波动率
        let price_volatility = if min_price != f64::INFINITY && max_price != f64::NEG_INFINITY {
            (max_price - min_price) / min_price
        } else {
            0.0
        };

        let stats = PriceStatistics {
            symbol: symbol.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            vwap,
            twap,
            volume_weighted_price: vwap,
            price_volatility,
            price_momentum: 0.0,
            support_level: if min_price != f64::INFINITY {
                Some(min_price)
            } else {
                None
            },
            resistance_level: if max_price != f64::NEG_INFINITY {
                Some(max_price)
            } else {
                None
            },
        };

        // 更新统计信息
        let calculation_time = start_time.elapsed();
        self.stats.total_calculations += 1;
        self.stats.avg_calculation_time_ns = calculation_time.as_nanos() as u64;

        Ok(stats)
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

impl Default for PriceCalculatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}
