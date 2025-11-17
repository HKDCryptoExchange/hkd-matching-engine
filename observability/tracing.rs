//! 分布式追踪
//!
//! 实现高性能的分布式追踪系统

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, warn};

/// 追踪配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingConfig {
    /// 服务名称
    pub service_name: String,
    /// 服务版本
    pub service_version: String,
    /// 是否启用追踪
    pub enable_tracing: bool,
    /// 采样率 (0.0 - 1.0)
    pub sampling_rate: f64,
    /// 最大追踪深度
    pub max_trace_depth: usize,
    /// 追踪超时时间（秒）
    pub trace_timeout_seconds: u64,
    /// 是否启用自动追踪
    pub enable_auto_tracing: bool,
    /// 是否启用性能追踪
    pub enable_performance_tracing: bool,
    /// 是否启用错误追踪
    pub enable_error_tracing: bool,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            service_name: "trading-engine".to_string(),
            service_version: "1.0.0".to_string(),
            enable_tracing: true,
            sampling_rate: 1.0,
            max_trace_depth: 10,
            trace_timeout_seconds: 30,
            enable_auto_tracing: true,
            enable_performance_tracing: true,
            enable_error_tracing: true,
        }
    }
}

/// 追踪上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceContext {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub operation_name: String,
    pub start_time: u64,
    pub end_time: Option<u64>,
    pub duration_ns: Option<u64>,
    pub status: TraceStatus,
    pub tags: HashMap<String, String>,
    pub logs: Vec<TraceLog>,
    pub baggage: HashMap<String, String>,
}

/// 追踪状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TraceStatus {
    Started,
    InProgress,
    Completed,
    Failed,
    Timeout,
}

/// 追踪日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceLog {
    pub timestamp: u64,
    pub level: String,
    pub message: String,
    pub fields: HashMap<String, String>,
}

/// 追踪统计信息
#[derive(Debug, Clone, Default)]
pub struct TracingStats {
    pub total_traces: u64,
    pub completed_traces: u64,
    pub failed_traces: u64,
    pub timeout_traces: u64,
    pub total_spans: u64,
    pub avg_trace_duration_ns: u64,
    pub min_trace_duration_ns: u64,
    pub max_trace_duration_ns: u64,
    pub avg_span_duration_ns: u64,
    pub min_span_duration_ns: u64,
    pub max_span_duration_ns: u64,
}

/// 分布式追踪器
pub struct DistributedTracer {
    config: TracingConfig,
    stats: TracingStats,
    active_traces: HashMap<String, TraceContext>,
    is_running: bool,
}

impl DistributedTracer {
    /// 创建新的分布式追踪器
    pub fn new(config: TracingConfig) -> Self {
        Self {
            config,
            stats: TracingStats::default(),
            active_traces: HashMap::new(),
            is_running: false,
        }
    }

    /// 启动追踪器
    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Tracer is already running".to_string());
        }

        if !self.config.enable_tracing {
            return Err("Tracing is disabled".to_string());
        }

        self.is_running = true;
        info!("分布式追踪器已启动");
        Ok(())
    }

    /// 开始新的追踪
    pub fn start_trace(
        &mut self,
        operation_name: &str,
        tags: HashMap<String, String>,
    ) -> Result<String, String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        // 检查采样率
        if !self.should_sample() {
            return Err("Trace not sampled".to_string());
        }

        let trace_id = uuid::Uuid::new_v4().to_string();
        let span_id = uuid::Uuid::new_v4().to_string();
        let start_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        let trace_context = TraceContext {
            trace_id: trace_id.clone(),
            span_id: span_id.clone(),
            parent_span_id: None,
            operation_name: operation_name.to_string(),
            start_time,
            end_time: None,
            duration_ns: None,
            status: TraceStatus::Started,
            tags,
            logs: Vec::new(),
            baggage: HashMap::new(),
        };

        self.active_traces.insert(trace_id.clone(), trace_context);
        self.stats.total_traces += 1;
        self.stats.total_spans += 1;

        info!("开始追踪: {} (trace_id: {})", operation_name, trace_id);
        Ok(trace_id)
    }

    /// 开始新的span
    pub fn start_span(
        &mut self,
        trace_id: &str,
        operation_name: &str,
        tags: HashMap<String, String>,
    ) -> Result<String, String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(parent_trace) = self.active_traces.get(trace_id) {
            // 检查追踪深度
            if self.get_trace_depth(trace_id) >= self.config.max_trace_depth {
                return Err("Maximum trace depth exceeded".to_string());
            }

            let span_id = uuid::Uuid::new_v4().to_string();
            let start_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;

            let span_context = TraceContext {
                trace_id: trace_id.to_string(),
                span_id: span_id.clone(),
                parent_span_id: Some(parent_trace.span_id.clone()),
                operation_name: operation_name.to_string(),
                start_time,
                end_time: None,
                duration_ns: None,
                status: TraceStatus::Started,
                tags,
                logs: Vec::new(),
                baggage: HashMap::new(),
            };

            self.active_traces.insert(span_id.clone(), span_context);
            self.stats.total_spans += 1;

            info!(
                "开始span: {} (trace_id: {}, span_id: {})",
                operation_name, trace_id, span_id
            );
            Ok(span_id)
        } else {
            Err(format!("Trace {} not found", trace_id))
        }
    }

    /// 结束追踪
    pub fn finish_trace(
        &mut self,
        trace_id: &str,
        status: TraceStatus,
        tags: HashMap<String, String>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(trace) = self.active_traces.get_mut(trace_id) {
            let end_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;
            let duration = end_time - trace.start_time;

            trace.end_time = Some(end_time);
            trace.duration_ns = Some(duration);
            trace.status = status.clone();
            trace.tags.extend(tags);

            // 更新统计信息
            match status {
                TraceStatus::Completed => self.stats.completed_traces += 1,
                TraceStatus::Failed => self.stats.failed_traces += 1,
                TraceStatus::Timeout => self.stats.timeout_traces += 1,
                _ => {},
            }

            // 更新持续时间统计
            if self.stats.min_trace_duration_ns == 0 || duration < self.stats.min_trace_duration_ns
            {
                self.stats.min_trace_duration_ns = duration;
            }
            if duration > self.stats.max_trace_duration_ns {
                self.stats.max_trace_duration_ns = duration;
            }

            self.stats.avg_trace_duration_ns =
                (self.stats.avg_trace_duration_ns * (self.stats.completed_traces - 1) + duration)
                    / self.stats.completed_traces;

            info!(
                "结束追踪: {} (duration: {}ns, status: {:?})",
                trace_id, duration, status
            );
        } else {
            return Err(format!("Trace {} not found", trace_id));
        }

        Ok(())
    }

    /// 结束span
    pub fn finish_span(
        &mut self,
        span_id: &str,
        status: TraceStatus,
        tags: HashMap<String, String>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(span) = self.active_traces.get_mut(span_id) {
            let end_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64;
            let duration = end_time - span.start_time;

            span.end_time = Some(end_time);
            span.duration_ns = Some(duration);
            span.status = status.clone();
            span.tags.extend(tags);

            // 更新span持续时间统计
            if self.stats.min_span_duration_ns == 0 || duration < self.stats.min_span_duration_ns {
                self.stats.min_span_duration_ns = duration;
            }
            if duration > self.stats.max_span_duration_ns {
                self.stats.max_span_duration_ns = duration;
            }

            self.stats.avg_span_duration_ns =
                (self.stats.avg_span_duration_ns * (self.stats.total_spans - 1) + duration)
                    / self.stats.total_spans;

            info!(
                "结束span: {} (duration: {}ns, status: {:?})",
                span_id, duration, status
            );
        } else {
            return Err(format!("Span {} not found", span_id));
        }

        Ok(())
    }

    /// 添加追踪日志
    pub fn add_trace_log(
        &mut self,
        trace_id: &str,
        level: &str,
        message: &str,
        fields: HashMap<String, String>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(trace) = self.active_traces.get_mut(trace_id) {
            let log = TraceLog {
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() as u64,
                level: level.to_string(),
                message: message.to_string(),
                fields,
            };

            trace.logs.push(log);
        } else {
            return Err(format!("Trace {} not found", trace_id));
        }

        Ok(())
    }

    /// 添加追踪标签
    pub fn add_trace_tags(
        &mut self,
        trace_id: &str,
        tags: HashMap<String, String>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(trace) = self.active_traces.get_mut(trace_id) {
            trace.tags.extend(tags);
        } else {
            return Err(format!("Trace {} not found", trace_id));
        }

        Ok(())
    }

    /// 添加追踪行李
    pub fn add_trace_baggage(
        &mut self,
        trace_id: &str,
        baggage: HashMap<String, String>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        if let Some(trace) = self.active_traces.get_mut(trace_id) {
            trace.baggage.extend(baggage);
        } else {
            return Err(format!("Trace {} not found", trace_id));
        }

        Ok(())
    }

    /// 获取追踪上下文
    pub fn get_trace_context(&self, trace_id: &str) -> Option<TraceContext> {
        self.active_traces.get(trace_id).cloned()
    }

    /// 获取活跃追踪列表
    pub fn get_active_traces(&self) -> Vec<TraceContext> {
        self.active_traces.values().cloned().collect()
    }

    /// 检查是否应该采样
    fn should_sample(&self) -> bool {
        if self.config.sampling_rate >= 1.0 {
            return true;
        }
        if self.config.sampling_rate <= 0.0 {
            return false;
        }

        // 简单的随机采样
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .hash(&mut hasher);
        let hash = hasher.finish();

        (hash as f64 / u64::MAX as f64) < self.config.sampling_rate
    }

    /// 获取追踪深度
    fn get_trace_depth(&self, trace_id: &str) -> usize {
        let mut depth = 0;
        let mut current_trace_id = trace_id.to_string();

        while let Some(trace) = self.active_traces.get(&current_trace_id) {
            depth += 1;
            if let Some(parent_span_id) = &trace.parent_span_id {
                current_trace_id = parent_span_id.clone();
            } else {
                break;
            }
        }

        depth
    }

    /// 清理超时的追踪
    pub fn cleanup_timeout_traces(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let timeout_threshold = current_time - self.config.trace_timeout_seconds;

        let mut timeout_traces = Vec::new();
        for (trace_id, trace) in &self.active_traces {
            if trace.start_time / 1_000_000_000 < timeout_threshold {
                timeout_traces.push(trace_id.clone());
            }
        }

        for trace_id in timeout_traces {
            if let Some(trace) = self.active_traces.remove(&trace_id) {
                self.stats.timeout_traces += 1;
                warn!(
                    "追踪超时: {} (operation: {})",
                    trace_id, trace.operation_name
                );
            }
        }

        Ok(())
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> TracingStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止追踪器
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Tracer is not running".to_string());
        }

        // 清理所有活跃追踪
        self.active_traces.clear();
        self.is_running = false;
        info!("分布式追踪器已停止");
        Ok(())
    }
}

/// 分布式追踪器构建器
pub struct DistributedTracerBuilder {
    config: TracingConfig,
}

impl DistributedTracerBuilder {
    pub fn new() -> Self {
        Self {
            config: TracingConfig::default(),
        }
    }

    pub fn service_name(mut self, name: String) -> Self {
        self.config.service_name = name;
        self
    }

    pub fn service_version(mut self, version: String) -> Self {
        self.config.service_version = version;
        self
    }

    pub fn enable_tracing(mut self, enabled: bool) -> Self {
        self.config.enable_tracing = enabled;
        self
    }

    pub fn sampling_rate(mut self, rate: f64) -> Self {
        self.config.sampling_rate = rate;
        self
    }

    pub fn max_trace_depth(mut self, depth: usize) -> Self {
        self.config.max_trace_depth = depth;
        self
    }

    pub fn trace_timeout(mut self, timeout: u64) -> Self {
        self.config.trace_timeout_seconds = timeout;
        self
    }

    pub fn enable_auto_tracing(mut self, enabled: bool) -> Self {
        self.config.enable_auto_tracing = enabled;
        self
    }

    pub fn enable_performance_tracing(mut self, enabled: bool) -> Self {
        self.config.enable_performance_tracing = enabled;
        self
    }

    pub fn enable_error_tracing(mut self, enabled: bool) -> Self {
        self.config.enable_error_tracing = enabled;
        self
    }

    pub fn build(self) -> DistributedTracer {
        DistributedTracer::new(self.config)
    }
}

impl Default for DistributedTracerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracer_creation() {
        let tracer = DistributedTracerBuilder::new()
            .service_name("test-service".to_string())
            .service_version("1.0.0".to_string())
            .enable_tracing(true)
            .sampling_rate(1.0)
            .build();

        assert!(!tracer.is_running());
        assert_eq!(tracer.get_stats().total_traces, 0);
    }

    #[test]
    fn test_trace_operations() {
        let mut tracer = DistributedTracerBuilder::new()
            .enable_tracing(true)
            .sampling_rate(1.0)
            .build();

        tracer.start().unwrap();

        let mut tags = HashMap::new();
        tags.insert("component".to_string(), "test".to_string());

        let trace_id = tracer.start_trace("test_operation", tags).unwrap();
        assert!(!trace_id.is_empty());

        let mut end_tags = HashMap::new();
        end_tags.insert("status".to_string(), "success".to_string());

        let result = tracer.finish_trace(&trace_id, TraceStatus::Completed, end_tags);
        assert!(result.is_ok());

        let stats = tracer.get_stats();
        assert_eq!(stats.total_traces, 1);
        assert_eq!(stats.completed_traces, 1);
    }

    #[test]
    fn test_span_operations() {
        let mut tracer = DistributedTracerBuilder::new()
            .enable_tracing(true)
            .sampling_rate(1.0)
            .build();

        tracer.start().unwrap();

        let mut tags = HashMap::new();
        tags.insert("component".to_string(), "test".to_string());

        let trace_id = tracer.start_trace("test_operation", tags).unwrap();

        let mut span_tags = HashMap::new();
        span_tags.insert("span_type".to_string(), "child".to_string());

        let span_id = tracer
            .start_span(&trace_id, "test_span", span_tags)
            .unwrap();
        assert!(!span_id.is_empty());

        let mut end_tags = HashMap::new();
        end_tags.insert("status".to_string(), "success".to_string());

        let result = tracer.finish_span(&span_id, TraceStatus::Completed, end_tags);
        assert!(result.is_ok());

        let stats = tracer.get_stats();
        assert_eq!(stats.total_spans, 2);
    }

    #[test]
    fn test_trace_logging() {
        let mut tracer = DistributedTracerBuilder::new()
            .enable_tracing(true)
            .sampling_rate(1.0)
            .build();

        tracer.start().unwrap();

        let mut tags = HashMap::new();
        tags.insert("component".to_string(), "test".to_string());

        let trace_id = tracer.start_trace("test_operation", tags).unwrap();

        let mut log_fields = HashMap::new();
        log_fields.insert("field1".to_string(), "value1".to_string());

        let result = tracer.add_trace_log(&trace_id, "info", "Test log message", log_fields);
        assert!(result.is_ok());

        let trace_context = tracer.get_trace_context(&trace_id).unwrap();
        assert_eq!(trace_context.logs.len(), 1);
        assert_eq!(trace_context.logs[0].message, "Test log message");
    }

    #[test]
    fn test_sampling() {
        let mut tracer = DistributedTracerBuilder::new()
            .enable_tracing(true)
            .sampling_rate(0.0) // 不采样
            .build();

        tracer.start().unwrap();

        let mut tags = HashMap::new();
        tags.insert("component".to_string(), "test".to_string());

        let result = tracer.start_trace("test_operation", tags);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Trace not sampled");
    }
}
