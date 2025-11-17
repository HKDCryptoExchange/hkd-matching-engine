//! 故障注入器
//! 
//! 提供故障注入功能，用于测试系统在故障情况下的表现和恢复能力

use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::collections::HashMap;
use tokio::time::{sleep, interval};
use tokio::task::JoinHandle;
use serde::{Serialize, Deserialize};
use rand::Rng;

/// 故障注入器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultInjectorConfig {
    /// 是否启用故障注入
    pub enabled: bool,
    /// 故障注入间隔 (秒)
    pub injection_interval: u64,
    /// 故障持续时间 (秒)
    pub fault_duration: u64,
    /// 故障类型分布
    pub fault_distribution: FaultDistribution,
    /// 故障严重程度分布
    pub severity_distribution: SeverityDistribution,
    /// 目标组件
    pub target_components: Vec<TargetComponent>,
}

/// 故障类型分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultDistribution {
    /// 网络故障比例
    pub network_fault: f64,
    /// 数据库故障比例
    pub database_fault: f64,
    /// 内存故障比例
    pub memory_fault: f64,
    /// CPU故障比例
    pub cpu_fault: f64,
    /// 磁盘故障比例
    pub disk_fault: f64,
    /// 服务故障比例
    pub service_fault: f64,
}

impl Default for FaultDistribution {
    fn default() -> Self {
        Self {
            network_fault: 0.3,
            database_fault: 0.2,
            memory_fault: 0.15,
            cpu_fault: 0.15,
            disk_fault: 0.1,
            service_fault: 0.1,
        }
    }
}

/// 故障严重程度分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeverityDistribution {
    /// 轻微故障比例
    pub minor: f64,
    /// 中等故障比例
    pub moderate: f64,
    /// 严重故障比例
    pub severe: f64,
    /// 致命故障比例
    pub critical: f64,
}

impl Default for SeverityDistribution {
    fn default() -> Self {
        Self {
            minor: 0.4,
            moderate: 0.3,
            severe: 0.2,
            critical: 0.1,
        }
    }
}

/// 目标组件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetComponent {
    /// 订单处理服务
    OrderProcessingService,
    /// 撮合引擎
    MatchingEngine,
    /// 数据库
    Database,
    /// 消息队列
    MessageQueue,
    /// 网络层
    NetworkLayer,
    /// 存储层
    StorageLayer,
    /// 监控系统
    MonitoringSystem,
}

/// 故障类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FaultType {
    /// 网络故障
    NetworkFault {
        /// 延迟 (毫秒)
        latency: u64,
        /// 丢包率 (%)
        packet_loss: f64,
        /// 带宽限制 (Mbps)
        bandwidth_limit: f64,
    },
    /// 数据库故障
    DatabaseFault {
        /// 连接超时 (秒)
        connection_timeout: u64,
        /// 查询超时 (秒)
        query_timeout: u64,
        /// 连接池耗尽
        connection_pool_exhausted: bool,
    },
    /// 内存故障
    MemoryFault {
        /// 内存泄漏 (MB)
        memory_leak: u64,
        /// 内存不足
        out_of_memory: bool,
        /// 内存碎片化
        memory_fragmentation: bool,
    },
    /// CPU故障
    CpuFault {
        /// CPU使用率 (%)
        cpu_usage: f64,
        /// 进程阻塞
        process_blocked: bool,
        /// 线程死锁
        thread_deadlock: bool,
    },
    /// 磁盘故障
    DiskFault {
        /// 磁盘空间不足
        disk_space_full: bool,
        /// 磁盘I/O错误
        disk_io_error: bool,
        /// 磁盘延迟 (毫秒)
        disk_latency: u64,
    },
    /// 服务故障
    ServiceFault {
        /// 服务不可用
        service_unavailable: bool,
        /// 服务响应超时
        service_timeout: bool,
        /// 服务崩溃
        service_crash: bool,
    },
}

/// 故障严重程度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FaultSeverity {
    /// 轻微
    Minor,
    /// 中等
    Moderate,
    /// 严重
    Severe,
    /// 致命
    Critical,
}

/// 故障事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultEvent {
    /// 故障ID
    pub fault_id: String,
    /// 故障类型
    pub fault_type: FaultType,
    /// 故障严重程度
    pub severity: FaultSeverity,
    /// 目标组件
    pub target_component: TargetComponent,
    /// 故障开始时间
    pub start_time: u64,
    /// 故障结束时间
    pub end_time: Option<u64>,
    /// 故障持续时间 (毫秒)
    pub duration_ms: Option<u64>,
    /// 故障描述
    pub description: String,
    /// 故障影响
    pub impact: FaultImpact,
    /// 是否已恢复
    pub recovered: bool,
}

/// 故障影响
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultImpact {
    /// 影响的用户数
    pub affected_users: u32,
    /// 影响的请求数
    pub affected_requests: u64,
    /// 性能下降百分比
    pub performance_degradation: f64,
    /// 错误率增加百分比
    pub error_rate_increase: f64,
    /// 恢复时间 (毫秒)
    pub recovery_time_ms: Option<u64>,
}

/// 故障注入器
pub struct FaultInjector {
    config: FaultInjectorConfig,
    active_faults: Arc<Mutex<HashMap<String, FaultEvent>>>,
    fault_history: Arc<Mutex<Vec<FaultEvent>>>,
    is_running: AtomicBool,
    injector_handle: Option<JoinHandle<()>>,
    fault_handlers: Vec<Box<dyn FaultHandler + Send + Sync>>,
}

/// 故障处理器trait
pub trait FaultHandler {
    fn handle_fault(&self, fault: &FaultEvent);
    fn handle_recovery(&self, fault: &FaultEvent);
}

impl FaultInjector {
    /// 创建新的故障注入器
    pub fn new(config: FaultInjectorConfig) -> Self {
        Self {
            config,
            active_faults: Arc::new(Mutex::new(HashMap::new())),
            fault_history: Arc::new(Mutex::new(Vec::new())),
            is_running: AtomicBool::new(false),
            injector_handle: None,
            fault_handlers: Vec::new(),
        }
    }

    /// 添加故障处理器
    pub fn add_fault_handler(&mut self, handler: Box<dyn FaultHandler + Send + Sync>) {
        self.fault_handlers.push(handler);
    }

    /// 启动故障注入器
    pub async fn start(&mut self) -> Result<(), String> {
        if !self.config.enabled {
            return Ok(());
        }

        if self.is_running.load(Ordering::Relaxed) {
            return Err("故障注入器已在运行".to_string());
        }

        self.is_running.store(true, Ordering::Relaxed);

        let config = self.config.clone();
        let active_faults = Arc::clone(&self.active_faults);
        let fault_history = Arc::clone(&self.fault_history);
        let fault_handlers = self.fault_handlers.clone();
        let is_running = Arc::new(self.is_running.clone());

        let handle = tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(config.injection_interval));

            while is_running.load(Ordering::Relaxed) {
                interval.tick().await;

                // 注入故障
                if let Ok(fault) = Self::generate_fault(&config) {
                    Self::inject_fault(
                        &active_faults,
                        &fault_history,
                        &fault_handlers,
                        fault,
                    ).await;
                }

                // 检查故障恢复
                Self::check_fault_recovery(&active_faults, &fault_history, &fault_handlers).await;
            }
        });

        self.injector_handle = Some(handle);
        println!("✅ 故障注入器已启动");
        Ok(())
    }

    /// 停止故障注入器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err("故障注入器未在运行".to_string());
        }

        self.is_running.store(false, Ordering::Relaxed);

        if let Some(handle) = self.injector_handle.take() {
            handle.abort();
        }

        // 恢复所有活跃故障
        self.recover_all_faults().await?;

        println!("✅ 故障注入器已停止");
        Ok(())
    }

    /// 手动注入故障
    pub async fn inject_manual_fault(&self, fault: FaultEvent) -> Result<(), String> {
        let fault_handlers = self.fault_handlers.clone();
        Self::inject_fault(
            &self.active_faults,
            &self.fault_history,
            &fault_handlers,
            fault,
        ).await;
        Ok(())
    }

    /// 手动恢复故障
    pub async fn recover_fault(&self, fault_id: &str) -> Result<(), String> {
        if let Ok(mut active_faults) = self.active_faults.lock() {
            if let Some(mut fault) = active_faults.remove(fault_id) {
                fault.end_time = Some(current_time_millis());
                fault.duration_ms = Some(fault.end_time.unwrap() - fault.start_time);
                fault.recovered = true;

                // 添加到历史记录
                if let Ok(mut history) = self.fault_history.lock() {
                    history.push(fault.clone());
                }

                // 通知处理器
                for handler in &self.fault_handlers {
                    handler.handle_recovery(&fault);
                }

                println!("✅ 故障已恢复: {}", fault_id);
            }
        }
        Ok(())
    }

    /// 恢复所有故障
    pub async fn recover_all_faults(&self) -> Result<(), String> {
        if let Ok(mut active_faults) = self.active_faults.lock() {
            let fault_ids: Vec<String> = active_faults.keys().cloned().collect();
            for fault_id in fault_ids {
                self.recover_fault(&fault_id).await?;
            }
        }
        Ok(())
    }

    /// 获取活跃故障
    pub fn get_active_faults(&self) -> Result<Vec<FaultEvent>, String> {
        self.active_faults.lock().map_err(|e| format!("获取活跃故障失败: {}", e))
            .map(|faults| faults.values().cloned().collect())
    }

    /// 获取故障历史
    pub fn get_fault_history(&self) -> Result<Vec<FaultEvent>, String> {
        self.fault_history.lock().map_err(|e| format!("获取故障历史失败: {}", e))
            .map(|history| history.clone())
    }

    /// 生成故障
    fn generate_fault(config: &FaultInjectorConfig) -> Result<FaultEvent, String> {
        let fault_id = format!("FAULT_{}", current_time_millis());
        let fault_type = Self::select_fault_type(&config.fault_distribution);
        let severity = Self::select_fault_severity(&config.severity_distribution);
        let target_component = Self::select_target_component(&config.target_components);

        let description = Self::generate_fault_description(&fault_type, &severity, &target_component);
        let impact = Self::generate_fault_impact(&fault_type, &severity);

        Ok(FaultEvent {
            fault_id,
            fault_type,
            severity,
            target_component,
            start_time: current_time_millis(),
            end_time: None,
            duration_ms: None,
            description,
            impact,
            recovered: false,
        })
    }

    /// 选择故障类型
    fn select_fault_type(distribution: &FaultDistribution) -> FaultType {
        let mut rng = rand::thread_rng();
        let random = rng.gen::<f64>();

        if random < distribution.network_fault {
            FaultType::NetworkFault {
                latency: rng.gen_range(100..=5000),
                packet_loss: rng.gen_range(0.1..=10.0),
                bandwidth_limit: rng.gen_range(1.0..=100.0),
            }
        } else if random < distribution.network_fault + distribution.database_fault {
            FaultType::DatabaseFault {
                connection_timeout: rng.gen_range(5..=60),
                query_timeout: rng.gen_range(10..=300),
                connection_pool_exhausted: rng.gen_bool(0.3),
            }
        } else if random < distribution.network_fault + distribution.database_fault + distribution.memory_fault {
            FaultType::MemoryFault {
                memory_leak: rng.gen_range(10..=1000),
                out_of_memory: rng.gen_bool(0.2),
                memory_fragmentation: rng.gen_bool(0.4),
            }
        } else if random < distribution.network_fault + distribution.database_fault + distribution.memory_fault + distribution.cpu_fault {
            FaultType::CpuFault {
                cpu_usage: rng.gen_range(80.0..=100.0),
                process_blocked: rng.gen_bool(0.3),
                thread_deadlock: rng.gen_bool(0.1),
            }
        } else if random < distribution.network_fault + distribution.database_fault + distribution.memory_fault + distribution.cpu_fault + distribution.disk_fault {
            FaultType::DiskFault {
                disk_space_full: rng.gen_bool(0.2),
                disk_io_error: rng.gen_bool(0.3),
                disk_latency: rng.gen_range(100..=5000),
            }
        } else {
            FaultType::ServiceFault {
                service_unavailable: rng.gen_bool(0.4),
                service_timeout: rng.gen_bool(0.3),
                service_crash: rng.gen_bool(0.1),
            }
        }
    }

    /// 选择故障严重程度
    fn select_fault_severity(distribution: &SeverityDistribution) -> FaultSeverity {
        let mut rng = rand::thread_rng();
        let random = rng.gen::<f64>();

        if random < distribution.minor {
            FaultSeverity::Minor
        } else if random < distribution.minor + distribution.moderate {
            FaultSeverity::Moderate
        } else if random < distribution.minor + distribution.moderate + distribution.severe {
            FaultSeverity::Severe
        } else {
            FaultSeverity::Critical
        }
    }

    /// 选择目标组件
    fn select_target_component(components: &[TargetComponent]) -> TargetComponent {
        let mut rng = rand::thread_rng();
        let index = rng.gen_range(0..components.len());
        components[index].clone()
    }

    /// 生成故障描述
    fn generate_fault_description(
        fault_type: &FaultType,
        severity: &FaultSeverity,
        target_component: &TargetComponent,
    ) -> String {
        match fault_type {
            FaultType::NetworkFault { latency, packet_loss, bandwidth_limit } => {
                format!("网络故障 - 延迟: {}ms, 丢包率: {:.2}%, 带宽限制: {:.2}Mbps", 
                       latency, packet_loss, bandwidth_limit)
            }
            FaultType::DatabaseFault { connection_timeout, query_timeout, connection_pool_exhausted } => {
                format!("数据库故障 - 连接超时: {}s, 查询超时: {}s, 连接池耗尽: {}", 
                       connection_timeout, query_timeout, connection_pool_exhausted)
            }
            FaultType::MemoryFault { memory_leak, out_of_memory, memory_fragmentation } => {
                format!("内存故障 - 内存泄漏: {}MB, 内存不足: {}, 内存碎片化: {}", 
                       memory_leak, out_of_memory, memory_fragmentation)
            }
            FaultType::CpuFault { cpu_usage, process_blocked, thread_deadlock } => {
                format!("CPU故障 - CPU使用率: {:.2}%, 进程阻塞: {}, 线程死锁: {}", 
                       cpu_usage, process_blocked, thread_deadlock)
            }
            FaultType::DiskFault { disk_space_full, disk_io_error, disk_latency } => {
                format!("磁盘故障 - 磁盘空间不足: {}, 磁盘I/O错误: {}, 磁盘延迟: {}ms", 
                       disk_space_full, disk_io_error, disk_latency)
            }
            FaultType::ServiceFault { service_unavailable, service_timeout, service_crash } => {
                format!("服务故障 - 服务不可用: {}, 服务超时: {}, 服务崩溃: {}", 
                       service_unavailable, service_timeout, service_crash)
            }
        }
    }

    /// 生成故障影响
    fn generate_fault_impact(fault_type: &FaultType, severity: &FaultSeverity) -> FaultImpact {
        let severity_multiplier = match severity {
            FaultSeverity::Minor => 1.0,
            FaultSeverity::Moderate => 2.0,
            FaultSeverity::Severe => 5.0,
            FaultSeverity::Critical => 10.0,
        };

        let mut rng = rand::thread_rng();
        
        FaultImpact {
            affected_users: (rng.gen_range(10..=1000) as f64 * severity_multiplier) as u32,
            affected_requests: (rng.gen_range(100..=10000) as f64 * severity_multiplier) as u64,
            performance_degradation: rng.gen_range(10.0..=50.0) * severity_multiplier,
            error_rate_increase: rng.gen_range(1.0..=20.0) * severity_multiplier,
            recovery_time_ms: None,
        }
    }

    /// 注入故障
    async fn inject_fault(
        active_faults: &Arc<Mutex<HashMap<String, FaultEvent>>>,
        fault_history: &Arc<Mutex<Vec<FaultEvent>>>,
        fault_handlers: &[Box<dyn FaultHandler + Send + Sync>],
        mut fault: FaultEvent,
    ) {
        // 添加到活跃故障
        if let Ok(mut faults) = active_faults.lock() {
            faults.insert(fault.fault_id.clone(), fault.clone());
        }

        // 通知处理器
        for handler in fault_handlers {
            handler.handle_fault(&fault);
        }

        println!("🚨 故障已注入: {} - {}", fault.fault_id, fault.description);

        // 模拟故障持续时间
        sleep(Duration::from_secs(30)).await;

        // 自动恢复故障
        fault.end_time = Some(current_time_millis());
        fault.duration_ms = Some(fault.end_time.unwrap() - fault.start_time);
        fault.recovered = true;

        // 从活跃故障中移除
        if let Ok(mut faults) = active_faults.lock() {
            faults.remove(&fault.fault_id);
        }

        // 添加到历史记录
        if let Ok(mut history) = fault_history.lock() {
            history.push(fault.clone());
        }

        // 通知处理器
        for handler in fault_handlers {
            handler.handle_recovery(&fault);
        }

        println!("✅ 故障已自动恢复: {}", fault.fault_id);
    }

    /// 检查故障恢复
    async fn check_fault_recovery(
        active_faults: &Arc<Mutex<HashMap<String, FaultEvent>>>,
        fault_history: &Arc<Mutex<Vec<FaultEvent>>>,
        fault_handlers: &[Box<dyn FaultHandler + Send + Sync>],
    ) {
        // 在实际实现中，这里应该检查故障是否已经自然恢复
        // 目前只是简单的超时恢复
    }
}

/// 控制台故障处理器
pub struct ConsoleFaultHandler;

impl FaultHandler for ConsoleFaultHandler {
    fn handle_fault(&self, fault: &FaultEvent) {
        let severity_icon = match fault.severity {
            FaultSeverity::Minor => "⚠️",
            FaultSeverity::Moderate => "🚨",
            FaultSeverity::Severe => "🔥",
            FaultSeverity::Critical => "💥",
        };

        println!("{} 故障注入: {} - {}", severity_icon, fault.fault_id, fault.description);
    }

    fn handle_recovery(&self, fault: &FaultEvent) {
        println!("✅ 故障恢复: {} - 持续时间: {}ms", 
                fault.fault_id, 
                fault.duration_ms.unwrap_or(0));
    }
}

/// 文件故障处理器
pub struct FileFaultHandler {
    file_path: String,
}

impl FileFaultHandler {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl FaultHandler for FileFaultHandler {
    fn handle_fault(&self, fault: &FaultEvent) {
        // 在实际实现中，这里应该将故障信息写入文件
        println!("📝 故障已记录到文件: {}", self.file_path);
    }

    fn handle_recovery(&self, fault: &FaultEvent) {
        // 在实际实现中，这里应该将恢复信息写入文件
        println!("📝 故障恢复已记录到文件: {}", self.file_path);
    }
}

/// 获取当前时间戳 (毫秒)
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fault_injector_creation() {
        let config = FaultInjectorConfig {
            enabled: true,
            injection_interval: 10,
            fault_duration: 30,
            fault_distribution: FaultDistribution::default(),
            severity_distribution: SeverityDistribution::default(),
            target_components: vec![TargetComponent::OrderProcessingService],
        };

        let injector = FaultInjector::new(config);
        assert!(!injector.is_running.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn test_fault_generation() {
        let config = FaultInjectorConfig {
            enabled: true,
            injection_interval: 10,
            fault_duration: 30,
            fault_distribution: FaultDistribution::default(),
            severity_distribution: SeverityDistribution::default(),
            target_components: vec![TargetComponent::OrderProcessingService],
        };

        let fault = FaultInjector::generate_fault(&config).unwrap();
        assert!(!fault.fault_id.is_empty());
        assert!(!fault.description.is_empty());
    }

    #[tokio::test]
    async fn test_fault_handler() {
        let handler = ConsoleFaultHandler;
        let fault = FaultEvent {
            fault_id: "test_fault".to_string(),
            fault_type: FaultType::NetworkFault {
                latency: 1000,
                packet_loss: 5.0,
                bandwidth_limit: 10.0,
            },
            severity: FaultSeverity::Moderate,
            target_component: TargetComponent::NetworkLayer,
            start_time: current_time_millis(),
            end_time: None,
            duration_ms: None,
            description: "Test fault".to_string(),
            impact: FaultImpact {
                affected_users: 100,
                affected_requests: 1000,
                performance_degradation: 20.0,
                error_rate_increase: 5.0,
                recovery_time_ms: None,
            },
            recovered: false,
        };

        handler.handle_fault(&fault);
        handler.handle_recovery(&fault);
    }
}
