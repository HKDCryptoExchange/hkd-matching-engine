//! 性能API接口
//! 
//! 提供性能监控的API接口

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::{Duration, Instant};

/// 性能API管理器
pub struct PerformanceApi {
    stats: Arc<RwLock<PerformanceStats>>,
}

impl PerformanceApi {
    /// 创建性能API
    pub fn new() -> Self {
        Self {
            stats: Arc::new(RwLock::new(PerformanceStats::new())),
        }
    }
    
    /// 记录操作
    pub async fn record_operation(&self, operation_type: OperationType, duration: Duration) {
        let mut stats = self.stats.write().await;
        stats.record_operation(operation_type, duration);
    }
    
    /// 获取性能统计
    pub async fn get_performance_stats(&self) -> PerformanceStats {
        let stats = self.stats.read().await;
        stats.clone()
    }
    
    /// 重置统计
    pub async fn reset_stats(&self) {
        let mut stats = self.stats.write().await;
        stats.reset();
    }
}

/// 操作类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OperationType {
    AddOrder,
    CancelOrder,
    MatchOrder,
    CreateSnapshot,
    GetOrder,
    GetBestPrices,
}

/// 性能统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceStats {
    pub total_operations: u64,
    pub operations_per_second: f64,
    pub average_latency: Duration,
    pub min_latency: Duration,
    pub max_latency: Duration,
    pub operation_counts: std::collections::HashMap<OperationType, u64>,
    pub operation_latencies: std::collections::HashMap<OperationType, Vec<Duration>>,
    pub start_time: Instant,
    pub last_update: Instant,
}

impl PerformanceStats {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            total_operations: 0,
            operations_per_second: 0.0,
            average_latency: Duration::ZERO,
            min_latency: Duration::MAX,
            max_latency: Duration::ZERO,
            operation_counts: std::collections::HashMap::new(),
            operation_latencies: std::collections::HashMap::new(),
            start_time: now,
            last_update: now,
        }
    }
    
    pub fn record_operation(&mut self, operation_type: OperationType, duration: Duration) {
        self.total_operations += 1;
        self.last_update = Instant::now();
        
        // 更新延迟统计
        if duration < self.min_latency {
            self.min_latency = duration;
        }
        if duration > self.max_latency {
            self.max_latency = duration;
        }
        
        // 更新操作计数
        *self.operation_counts.entry(operation_type).or_insert(0) += 1;
        
        // 更新操作延迟
        self.operation_latencies.entry(operation_type).or_insert_with(Vec::new).push(duration);
        
        // 计算平均延迟
        let total_duration: Duration = self.operation_latencies.values()
            .flatten()
            .sum();
        self.average_latency = total_duration / self.total_operations as u32;
        
        // 计算每秒操作数
        let elapsed = self.last_update.duration_since(self.start_time);
        if elapsed.as_secs() > 0 {
            self.operations_per_second = self.total_operations as f64 / elapsed.as_secs() as f64;
        }
    }
    
    pub fn reset(&mut self) {
        self.total_operations = 0;
        self.operations_per_second = 0.0;
        self.average_latency = Duration::ZERO;
        self.min_latency = Duration::MAX;
        self.max_latency = Duration::ZERO;
        self.operation_counts.clear();
        self.operation_latencies.clear();
        self.start_time = Instant::now();
        self.last_update = self.start_time;
    }
}
