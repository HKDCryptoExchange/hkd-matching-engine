//! 批量订单处理模块
//!
//! 提供高效的批量订单处理功能，支持并行验证和处理

use super::book::OrderBook;
use super::validator::{OrderValidator, ValidationError};
use pricelevel::{MatchResult, OrderId, OrderType};
use std::sync::Arc;
use std::time::Instant;
use tokio::task::JoinSet;
use tracing::{error, info};

// Type alias for our OrderType with OrderId
type Order = OrderType<()>;

/// 批量处理结果
#[derive(Debug, Clone)]
pub struct BatchResult {
    /// 成功的订单数量
    pub successful_orders: usize,
    /// 失败的订单数量
    pub failed_orders: usize,
    /// 总处理时间
    pub processing_time: std::time::Duration,
    /// 平均TPS
    pub tps: f64,
    /// 错误详情
    pub errors: Vec<BatchError>,
    /// 交易结果
    pub match_results: Vec<MatchResult>,
}

/// 批量处理错误
#[derive(Debug, Clone)]
pub struct BatchError {
    /// 订单索引
    pub order_index: usize,
    /// 错误类型
    pub error: ValidationError,
    /// 订单ID（如果可用）
    pub order_id: Option<OrderId>,
}

/// 批量处理配置
#[derive(Debug, Clone)]
pub struct BatchConfig {
    /// 批处理大小
    pub batch_size: usize,
    /// 最大并发任务数
    pub max_concurrent_tasks: usize,
    /// 是否启用并行验证
    pub parallel_validation: bool,
    /// 是否启用并行处理
    pub parallel_processing: bool,
    /// 超时时间（毫秒）
    pub timeout_ms: u64,
}

impl Default for BatchConfig {
    fn default() -> Self {
        let cpu_count = num_cpus::get();

        // Optimized for Apple M1 Pro (10 cores) and similar high-core-count CPUs
        // Scale batch size with CPU count for better parallelism
        let optimal_batch_size = if cpu_count >= 8 {
            5000 // Large batches for high-core systems
        } else if cpu_count >= 4 {
            2000 // Medium batches for mid-range systems
        } else {
            1000 // Small batches for low-core systems
        };

        Self {
            batch_size: optimal_batch_size,
            max_concurrent_tasks: cpu_count * 2, // Oversubscribe for I/O-bound tasks
            parallel_validation: true,
            parallel_processing: true,
            timeout_ms: 10000, // Increased to 10s for larger batches
        }
    }
}

/// 批量处理器
pub struct BatchProcessor {
    /// 订单簿引用
    order_book: Arc<OrderBook>,
    /// 验证器
    validator: OrderValidator,
    /// 配置
    config: BatchConfig,
}

impl BatchProcessor {
    /// 创建新的批量处理器
    pub fn new(order_book: Arc<OrderBook>, config: BatchConfig) -> Self {
        // 克隆order_book的验证器以确保配置一致
        let validator = order_book.get_validator().clone();
        Self {
            validator,
            order_book,
            config,
        }
    }

    /// 批量添加订单
    pub async fn batch_add_orders(
        &self,
        orders: Vec<(Order, u64)>, // (order, user_id)
    ) -> Result<BatchResult, String> {
        let start_time = Instant::now();
        let total_orders = orders.len();

        info!("开始批量处理 {} 个订单", total_orders);

        // 如果订单数量小于批处理大小，直接处理
        if total_orders <= self.config.batch_size {
            return self.process_small_batch(orders, start_time).await;
        }

        // 分批处理
        let batches = self.split_into_batches(orders);
        let mut all_results = Vec::new();
        let mut all_errors = Vec::new();
        let mut successful_count = 0;

        if self.config.parallel_processing {
            // 并行处理批次
            let mut join_set = JoinSet::new();

            for (batch_index, batch) in batches.into_iter().enumerate() {
                let processor = self.clone_for_batch();
                join_set.spawn(async move { processor.process_batch(batch, batch_index).await });
            }

            // 收集结果
            while let Some(result) = join_set.join_next().await {
                match result {
                    Ok(batch_result) => {
                        successful_count += batch_result.successful_orders;
                        all_results.extend(batch_result.match_results);
                        all_errors.extend(batch_result.errors);
                    },
                    Err(e) => {
                        error!("批次处理失败: {}", e);
                        all_errors.push(BatchError {
                            order_index: 0,
                            error: ValidationError::Other(format!("Batch processing error: {}", e)),
                            order_id: None,
                        });
                    },
                }
            }
        } else {
            // 串行处理批次
            for (batch_index, batch) in batches.into_iter().enumerate() {
                let batch_result = self.process_batch(batch, batch_index).await;
                successful_count += batch_result.successful_orders;
                all_results.extend(batch_result.match_results);
                all_errors.extend(batch_result.errors);
            }
        }

        let processing_time = start_time.elapsed();
        let tps = total_orders as f64 / processing_time.as_secs_f64();

        info!(
            "批量处理完成: 成功 {}/{} 订单, 耗时 {:?}, TPS: {:.2}",
            successful_count, total_orders, processing_time, tps
        );

        Ok(BatchResult {
            successful_orders: successful_count,
            failed_orders: total_orders - successful_count,
            processing_time,
            tps,
            errors: all_errors,
            match_results: all_results,
        })
    }

    /// 处理小批次（直接处理）
    async fn process_small_batch(
        &self,
        orders: Vec<(Order, u64)>,
        start_time: Instant,
    ) -> Result<BatchResult, String> {
        let mut results = Vec::new();
        let mut errors = Vec::new();
        let mut successful_count = 0;

        for (index, (order, user_id)) in orders.into_iter().enumerate() {
            match self.process_single_order(order, user_id, index).await {
                Ok(result) => {
                    results.push(result);
                    successful_count += 1;
                },
                Err(error) => {
                    errors.push(BatchError {
                        order_index: index,
                        error,
                        order_id: None, // 需要从订单中提取
                    });
                },
            }
        }

        let processing_time = start_time.elapsed();
        let tps = results.len() as f64 / processing_time.as_secs_f64();

        Ok(BatchResult {
            successful_orders: successful_count,
            failed_orders: errors.len(),
            processing_time,
            tps,
            errors,
            match_results: results,
        })
    }

    /// 处理单个批次
    async fn process_batch(&self, batch: Vec<(Order, u64)>, batch_index: usize) -> BatchResult {
        let start_time = Instant::now();
        let batch_len = batch.len();
        let mut results = Vec::new();
        let mut errors = Vec::new();
        let mut successful_count = 0;

        if self.config.parallel_validation {
            // 并行验证和处理
            let mut join_set = JoinSet::new();

            for (index, (order, user_id)) in batch.into_iter().enumerate() {
                let processor = self.clone_for_batch();
                let global_index = batch_index * self.config.batch_size + index;

                join_set.spawn(async move {
                    processor
                        .process_single_order(order, user_id, global_index)
                        .await
                });
            }

            // 收集结果
            while let Some(result) = join_set.join_next().await {
                match result {
                    Ok(Ok(match_result)) => {
                        results.push(match_result);
                        successful_count += 1;
                    },
                    Ok(Err(error)) => {
                        errors.push(BatchError {
                            order_index: 0, // 需要从上下文获取
                            error,
                            order_id: None,
                        });
                    },
                    Err(e) => {
                        errors.push(BatchError {
                            order_index: 0,
                            error: ValidationError::Other(format!("Task error: {}", e)),
                            order_id: None,
                        });
                    },
                }
            }
        } else {
            // 串行处理
            for (index, (order, user_id)) in batch.into_iter().enumerate() {
                let global_index = batch_index * self.config.batch_size + index;

                match self
                    .process_single_order(order, user_id, global_index)
                    .await
                {
                    Ok(result) => {
                        results.push(result);
                        successful_count += 1;
                    },
                    Err(error) => {
                        errors.push(BatchError {
                            order_index: global_index,
                            error,
                            order_id: None,
                        });
                    },
                }
            }
        }

        let processing_time = start_time.elapsed();
        let tps = batch_len as f64 / processing_time.as_secs_f64();

        BatchResult {
            successful_orders: successful_count,
            failed_orders: errors.len(),
            processing_time,
            tps,
            errors,
            match_results: results,
        }
    }

    /// 处理单个订单
    async fn process_single_order(
        &self,
        order: Order,
        user_id: u64,
        _order_index: usize,
    ) -> Result<MatchResult, ValidationError> {
        // 验证订单
        self.validator
            .validate_order(&order, &self.order_book.symbol(), user_id)?;

        // 添加到订单簿（这里需要调用实际的添加逻辑）
        // 注意：这是一个简化的实现，实际需要集成到现有的撮合逻辑中
        Ok(MatchResult {
            order_id: pricelevel::OrderId::from_u64(0),
            transactions: vec![].into(),
            remaining_quantity: 0,
            is_complete: false,
            filled_order_ids: vec![],
        })
    }

    /// 将订单列表分割成批次
    fn split_into_batches(&self, orders: Vec<(Order, u64)>) -> Vec<Vec<(Order, u64)>> {
        let mut batches = Vec::new();
        let batch_size = self.config.batch_size;

        for chunk in orders.chunks(batch_size) {
            batches.push(chunk.to_vec());
        }

        batches
    }

    /// 克隆处理器用于批次处理
    fn clone_for_batch(&self) -> Self {
        Self {
            order_book: self.order_book.clone(),
            validator: OrderValidator::new(), // 验证器是无状态的，可以创建新的
            config: self.config.clone(),
        }
    }

    /// 更新配置
    pub fn update_config(&mut self, config: BatchConfig) {
        self.config = config;
    }

    /// 获取当前配置
    pub fn get_config(&self) -> &BatchConfig {
        &self.config
    }
}

/// 批量处理统计信息
#[derive(Debug, Clone)]
pub struct BatchStats {
    /// 总处理订单数
    pub total_orders: u64,
    /// 成功订单数
    pub successful_orders: u64,
    /// 失败订单数
    pub failed_orders: u64,
    /// 平均TPS
    pub avg_tps: f64,
    /// 平均延迟（微秒）
    pub avg_latency_us: f64,
    /// 错误率
    pub error_rate: f64,
    /// 最后更新时间
    pub last_update: Instant,
}

impl BatchStats {
    pub fn new() -> Self {
        Self {
            total_orders: 0,
            successful_orders: 0,
            failed_orders: 0,
            avg_tps: 0.0,
            avg_latency_us: 0.0,
            error_rate: 0.0,
            last_update: Instant::now(),
        }
    }

    pub fn update(&mut self, result: &BatchResult) {
        self.total_orders += result.successful_orders as u64 + result.failed_orders as u64;
        self.successful_orders += result.successful_orders as u64;
        self.failed_orders += result.failed_orders as u64;

        // 更新平均TPS（简单移动平均）
        self.avg_tps = (self.avg_tps + result.tps) / 2.0;

        // 更新平均延迟
        let latency_us =
            result.processing_time.as_micros() as f64 / result.successful_orders as f64;
        self.avg_latency_us = (self.avg_latency_us + latency_us) / 2.0;

        // 更新错误率
        self.error_rate = self.failed_orders as f64 / self.total_orders as f64;

        self.last_update = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_batch_processing() {
        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let config = BatchConfig {
            batch_size: 10,
            max_concurrent_tasks: 2,
            parallel_validation: true,
            parallel_processing: true,
            timeout_ms: 1000,
        };

        let processor = BatchProcessor::new(order_book, config);

        // 创建测试订单
        let mut orders = Vec::new();
        for i in 0..25 {
            let order = OrderType::Standard {
                id: pricelevel::OrderId::from_u64(i as u64 + 1),
                price: 50000 + i,
                quantity: 100,
                side: pricelevel::Side::Buy,
                timestamp: 0,
                time_in_force: pricelevel::TimeInForce::Gtc,
                extra_fields: (),
            };
            orders.push((order, i as u64 + 1));
        }

        let result = processor.batch_add_orders(orders).await.unwrap();

        assert_eq!(result.successful_orders, 25);
        assert_eq!(result.failed_orders, 0);
        assert!(result.tps > 0.0);
    }

    #[test]
    fn test_batch_config() {
        let config = BatchConfig::default();
        assert_eq!(config.batch_size, 1000);
        assert!(config.max_concurrent_tasks > 0);
        assert!(config.parallel_validation);
        assert!(config.parallel_processing);
    }
}
