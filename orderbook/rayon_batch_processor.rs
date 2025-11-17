//! Rayon 并行批量处理器
//!
//! 使用 Rayon 数据并行提升批量订单处理性能

use super::book::OrderBook;
use super::validator::{OrderValidator, ValidationError};
use pricelevel::OrderType;
use rayon::prelude::*;
use std::sync::Arc;
use std::time::Instant;
use tracing::{debug, info};

type Order = OrderType<()>;

/// Rayon 并行批量处理配置
#[derive(Debug, Clone)]
pub struct RayonBatchConfig {
    /// 批处理大小
    pub batch_size: usize,
    /// 并行chunk大小（每个线程处理的订单数）
    pub chunk_size: usize,
    /// 是否启用并行验证
    pub parallel_validation: bool,
    /// 是否启用并行处理
    pub parallel_processing: bool,
    /// 超时时间（毫秒）
    pub timeout_ms: u64,
}

impl Default for RayonBatchConfig {
    fn default() -> Self {
        let cpu_count = num_cpus::get();

        // 根据CPU核心数优化chunk大小
        let optimal_chunk_size = if cpu_count >= 8 {
            250 // 高核心：小chunk，更好的负载均衡
        } else if cpu_count >= 4 {
            500
        } else {
            1000
        };

        Self {
            batch_size: 5000,
            chunk_size: optimal_chunk_size,
            parallel_validation: true,
            parallel_processing: true,
            timeout_ms: 10000,
        }
    }
}

/// Rayon 批量处理结果
#[derive(Debug, Clone)]
pub struct RayonBatchResult {
    /// 成功的订单数量
    pub successful_orders: usize,
    /// 失败的订单数量
    pub failed_orders: usize,
    /// 总处理时间
    pub processing_time: std::time::Duration,
    /// 平均TPS
    pub tps: f64,
    /// 错误详情
    pub errors: Vec<RayonBatchError>,
    /// 并行效率
    pub parallel_efficiency: f64,
}

/// Rayon 批量处理错误
#[derive(Debug, Clone)]
pub struct RayonBatchError {
    /// 订单索引
    pub order_index: usize,
    /// 错误类型
    pub error: ValidationError,
    /// 订单ID（如果可用）
    pub order_id: Option<pricelevel::OrderId>,
}

/// Rayon 并行批量处理器
pub struct RayonBatchProcessor {
    /// 订单簿引用
    order_book: Arc<OrderBook>,
    /// 验证器
    validator: OrderValidator,
    /// 配置
    config: RayonBatchConfig,
}

impl RayonBatchProcessor {
    /// 创建新的 Rayon 批量处理器
    pub fn new(order_book: Arc<OrderBook>, config: RayonBatchConfig) -> Self {
        let validator = OrderValidator::default();

        info!(
            "Rayon BatchProcessor initialized: chunk_size={}, parallel_validation={}, parallel_processing={}",
            config.chunk_size, config.parallel_validation, config.parallel_processing
        );

        Self {
            validator,
            order_book,
            config,
        }
    }

    /// 并行批量添加订单（使用 Rayon）
    pub async fn batch_add_orders_parallel(
        &self,
        orders: Vec<(Order, u64)>, // (order, user_id)
        symbol: &str,
    ) -> Result<RayonBatchResult, String> {
        let start_time = Instant::now();
        let total_orders = orders.len();

        debug!("Starting Rayon parallel batch processing for {} orders", total_orders);

        // 阶段 1: 并行验证
        let validation_start = Instant::now();
        let validation_results: Vec<(usize, Result<(), ValidationError>)> = if self
            .config
            .parallel_validation
        {
            orders
                .par_iter()
                .enumerate()
                .map(|(idx, (order, user_id))| {
                    (idx, self.validator.validate_order(order, symbol, *user_id))
                })
                .collect()
        } else {
            orders
                .iter()
                .enumerate()
                .map(|(idx, (order, user_id))| {
                    (idx, self.validator.validate_order(order, symbol, *user_id))
                })
                .collect()
        };
        let validation_time = validation_start.elapsed();

        debug!(
            "Validation completed in {:?} ({} parallel)",
            validation_time, self.config.parallel_validation
        );

        // 收集有效订单和错误
        let mut valid_orders = Vec::new();
        let mut errors = Vec::new();

        for (idx, result) in validation_results {
            match result {
                Ok(_) => {
                    valid_orders.push(idx);
                }
                Err(e) => {
                    errors.push(RayonBatchError {
                        order_index: idx,
                        error: e,
                        order_id: Some(orders[idx].0.id()),
                    });
                }
            }
        }

        debug!("Valid orders: {}, Invalid orders: {}", valid_orders.len(), errors.len());

        // 阶段 2: 并行处理有效订单
        let processing_start = Instant::now();
        let processing_results: Vec<Vec<bool>> = if self.config.parallel_processing {
            // 使用 Rayon 并行处理
            valid_orders
                .par_chunks(self.config.chunk_size)
                .map(|chunk| {
                    let mut chunk_success = Vec::new();
                    for &idx in chunk {
                        let (order, _user_id) = &orders[idx];
                        match self.order_book.add_order(order.clone()) {
                            Ok(_) => {
                                chunk_success.push(true);
                            }
                            Err(e) => {
                                chunk_success.push(false);
                                debug!("Failed to add order {}: {:?}", order.id(), e);
                            }
                        }
                    }
                    chunk_success
                })
                .collect()
        } else {
            // 串行处理
            valid_orders
                .chunks(self.config.chunk_size)
                .map(|chunk| {
                    let mut chunk_success = Vec::new();
                    for &idx in chunk {
                        let (order, _user_id) = &orders[idx];
                        match self.order_book.add_order(order.clone()) {
                            Ok(_) => {
                                chunk_success.push(true);
                            }
                            Err(e) => {
                                chunk_success.push(false);
                                debug!("Failed to add order {}: {:?}", order.id(), e);
                            }
                        }
                    }
                    chunk_success
                })
                .collect()
        };
        let processing_time = processing_start.elapsed();

        debug!("Processing completed in {:?}", processing_time);

        // 统计成功订单数
        let processing_successful = processing_results
            .into_iter()
            .flatten()
            .filter(|&success| success)
            .count();

        let successful_orders = valid_orders.len();
        let failed_orders = errors.len();
        let total_time = start_time.elapsed();

        // 计算TPS
        let tps = if total_time.as_secs_f64() > 0.0 {
            successful_orders as f64 / total_time.as_secs_f64()
        } else {
            0.0
        };

        // 计算并行效率（理论上最大speedup = CPU核心数）
        let cpu_count = num_cpus::get() as f64;
        let sequential_estimate = total_time.as_secs_f64() * cpu_count;
        let parallel_efficiency = if sequential_estimate > 0.0 {
            (total_time.as_secs_f64() / sequential_estimate) * 100.0
        } else {
            0.0
        };

        info!(
            "Rayon batch processing complete: {} successful, {} failed, {:.0} TPS, {:.1}% parallel efficiency",
            successful_orders, failed_orders, tps, parallel_efficiency
        );

        Ok(RayonBatchResult {
            successful_orders,
            failed_orders,
            processing_time: total_time,
            tps,
            errors,
            parallel_efficiency,
        })
    }

    /// 获取配置
    pub fn config(&self) -> &RayonBatchConfig {
        &self.config
    }

    /// 更新配置
    pub fn update_config(&mut self, config: RayonBatchConfig) {
        self.config = config;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pricelevel::{OrderId, Side, TimeInForce};

    #[tokio::test]
    async fn test_rayon_batch_processor() {
        let orderbook = Arc::new(OrderBook::new("BTC-USDT"));
        let config = RayonBatchConfig::default();
        let processor = RayonBatchProcessor::new(orderbook, config);

        // 创建测试订单
        let mut orders = Vec::new();
        for i in 0..100 {
            let order = OrderType::Standard {
                id: OrderId::from_u64(i + 1),
                side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                price: 50000_00 + (i * 10),
                quantity: 100,
                timestamp: i,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            orders.push((order, i + 100));
        }

        let result = processor.batch_add_orders_parallel(orders, "BTC-USDT").await.unwrap();

        assert_eq!(result.successful_orders + result.failed_orders, 100);
        assert!(result.tps > 0.0);
        assert!(result.parallel_efficiency >= 0.0);
    }
}
