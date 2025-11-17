//! 数据包处理模块
//!
//! 实现高性能数据包处理和路由

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::info;

/// 数据包处理配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketProcessingConfig {
    /// 是否启用数据包处理
    pub enable_packet_processing: bool,
    /// 处理线程数量
    pub processing_threads: usize,
    /// 批处理大小
    pub batch_size: usize,
    /// 是否启用零拷贝
    pub enable_zero_copy: bool,
    /// 是否启用预分配
    pub enable_preallocation: bool,
    /// 预分配缓冲区大小
    pub preallocation_buffer_size: usize,
    /// 是否启用内存池
    pub enable_memory_pool: bool,
    /// 内存池大小
    pub memory_pool_size: usize,
    /// 是否启用CPU亲和性
    pub enable_cpu_affinity: bool,
    /// CPU核心列表
    pub cpu_cores: Vec<u32>,
    /// 是否启用NUMA感知
    pub enable_numa_awareness: bool,
    /// NUMA节点ID
    pub numa_node_id: Option<u32>,
    /// 是否启用中断模式
    pub enable_interrupt_mode: bool,
    /// 中断超时时间（微秒）
    pub interrupt_timeout_us: u64,
    /// 是否启用轮询模式
    pub enable_polling_mode: bool,
    /// 轮询间隔（微秒）
    pub polling_interval_us: u64,
    /// 是否启用负载均衡
    pub enable_load_balancing: bool,
    /// 负载均衡算法
    pub load_balancing_algorithm: LoadBalancingAlgorithm,
    /// 是否启用流量控制
    pub enable_flow_control: bool,
    /// 流量控制阈值
    pub flow_control_threshold: u32,
    /// 是否启用拥塞控制
    pub enable_congestion_control: bool,
    /// 拥塞控制算法
    pub congestion_control_algorithm: CongestionControlAlgorithm,
    /// 是否启用QoS
    pub enable_qos: bool,
    /// QoS策略
    pub qos_policy: QosPolicy,
    /// 是否启用数据包过滤
    pub enable_packet_filtering: bool,
    /// 过滤规则
    pub filter_rules: Vec<FilterRule>,
    /// 是否启用数据包分类
    pub enable_packet_classification: bool,
    /// 分类规则
    pub classification_rules: Vec<ClassificationRule>,
    /// 是否启用数据包调度
    pub enable_packet_scheduling: bool,
    /// 调度算法
    pub scheduling_algorithm: SchedulingAlgorithm,
    /// 是否启用数据包聚合
    pub enable_packet_aggregation: bool,
    /// 聚合阈值
    pub aggregation_threshold: usize,
    /// 聚合超时时间（微秒）
    pub aggregation_timeout_us: u64,
}

impl Default for PacketProcessingConfig {
    fn default() -> Self {
        Self {
            enable_packet_processing: true,
            processing_threads: 4,
            batch_size: 32,
            enable_zero_copy: true,
            enable_preallocation: true,
            preallocation_buffer_size: 8192,
            enable_memory_pool: true,
            memory_pool_size: 1024 * 1024, // 1MB
            enable_cpu_affinity: true,
            cpu_cores: vec![0, 1, 2, 3],
            enable_numa_awareness: true,
            numa_node_id: Some(0),
            enable_interrupt_mode: false,
            interrupt_timeout_us: 1000,
            enable_polling_mode: true,
            polling_interval_us: 10,
            enable_load_balancing: true,
            load_balancing_algorithm: LoadBalancingAlgorithm::RoundRobin,
            enable_flow_control: true,
            flow_control_threshold: 80,
            enable_congestion_control: true,
            congestion_control_algorithm: CongestionControlAlgorithm::Bbr,
            enable_qos: true,
            qos_policy: QosPolicy::PriorityBased,
            enable_packet_filtering: true,
            filter_rules: Vec::new(),
            enable_packet_classification: true,
            classification_rules: Vec::new(),
            enable_packet_scheduling: true,
            scheduling_algorithm: SchedulingAlgorithm::Fifo,
            enable_packet_aggregation: true,
            aggregation_threshold: 16,
            aggregation_timeout_us: 100,
        }
    }
}

/// 负载均衡算法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LoadBalancingAlgorithm {
    RoundRobin,
    WeightedRoundRobin,
    LeastConnections,
    WeightedLeastConnections,
    LeastResponseTime,
    WeightedLeastResponseTime,
    IpHash,
    ConsistentHash,
    Random,
    WeightedRandom,
}

/// 拥塞控制算法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CongestionControlAlgorithm {
    Bbr,
    Cubic,
    Reno,
    Vegas,
    Westwood,
    Htcp,
    Highspeed,
    Hybla,
    Illinois,
    Scalable,
    Veno,
    Yeah,
}

/// QoS策略
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum QosPolicy {
    PriorityBased,
    WeightedFair,
    ClassBased,
    TrafficShaping,
    RateLimiting,
    BandwidthAllocation,
}

/// 调度算法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SchedulingAlgorithm {
    Fifo,
    Priority,
    WeightedFair,
    RoundRobin,
    WeightedRoundRobin,
    LeastConnections,
    WeightedLeastConnections,
    LeastResponseTime,
    WeightedLeastResponseTime,
    IpHash,
    ConsistentHash,
    Random,
    WeightedRandom,
}

/// 过滤规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterRule {
    pub rule_id: u64,
    pub rule_name: String,
    pub rule_type: FilterRuleType,
    pub rule_condition: String,
    pub rule_action: FilterAction,
    pub rule_priority: u32,
    pub rule_enabled: bool,
}

/// 过滤规则类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FilterRuleType {
    SourceIp,
    DestinationIp,
    SourcePort,
    DestinationPort,
    Protocol,
    PacketSize,
    PacketContent,
    Custom(String),
}

/// 过滤动作
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FilterAction {
    Allow,
    Deny,
    Redirect,
    Modify,
    Log,
    Custom(String),
}

/// 分类规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationRule {
    pub rule_id: u64,
    pub rule_name: String,
    pub rule_type: ClassificationRuleType,
    pub rule_condition: String,
    pub rule_class: String,
    pub rule_priority: u32,
    pub rule_enabled: bool,
}

/// 分类规则类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClassificationRuleType {
    SourceIp,
    DestinationIp,
    SourcePort,
    DestinationPort,
    Protocol,
    PacketSize,
    PacketContent,
    Custom(String),
}

/// 数据包
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub packet_id: u64,
    pub source_ip: String,
    pub destination_ip: String,
    pub source_port: u16,
    pub destination_port: u16,
    pub protocol: String,
    pub packet_size: usize,
    pub packet_data: Vec<u8>,
    pub timestamp: u64,
    pub priority: u32,
    pub class: String,
    pub processed: bool,
}

/// 数据包处理统计信息
#[derive(Debug, Clone, Default)]
pub struct PacketProcessingStats {
    pub total_packets_processed: u64,
    pub total_bytes_processed: u64,
    pub packets_per_second: f64,
    pub bytes_per_second: f64,
    pub avg_packet_size: f64,
    pub avg_processing_time_us: u64,
    pub min_processing_time_us: u64,
    pub max_processing_time_us: u64,
    pub p99_processing_time_us: u64,
    pub p95_processing_time_us: u64,
    pub p50_processing_time_us: u64,
    pub packets_dropped: u64,
    pub packets_errors: u64,
    pub packets_filtered: u64,
    pub packets_classified: u64,
    pub packets_scheduled: u64,
    pub packets_aggregated: u64,
    pub cpu_usage_percent: f64,
    pub memory_usage_mb: f64,
}

/// 数据包处理性能指标
#[derive(Debug, Clone, Default)]
pub struct PacketProcessingMetrics {
    pub total_processing_time_us: u64,
    pub total_packets: u64,
    pub total_bytes: u64,
    pub processing_throughput_mbps: f64,
    pub processing_latency_us: u64,
    pub processing_efficiency: f64,
    pub resource_utilization: f64,
    pub error_rate: f64,
    pub drop_rate: f64,
    pub filter_rate: f64,
    pub classification_rate: f64,
    pub scheduling_rate: f64,
    pub aggregation_rate: f64,
}

/// 数据包处理器
pub struct PacketProcessor {
    config: PacketProcessingConfig,
    stats: Arc<Mutex<PacketProcessingStats>>,
    metrics: Arc<Mutex<PacketProcessingMetrics>>,
    is_running: bool,
    is_initialized: bool,
}

impl PacketProcessor {
    /// 创建新的数据包处理器
    pub fn new(config: PacketProcessingConfig) -> Self {
        Self {
            config,
            stats: Arc::new(Mutex::new(PacketProcessingStats::default())),
            metrics: Arc::new(Mutex::new(PacketProcessingMetrics::default())),
            is_running: false,
            is_initialized: false,
        }
    }

    /// 初始化数据包处理器
    pub async fn initialize(&mut self) -> Result<(), String> {
        if self.is_initialized {
            return Err("Packet processor is already initialized".to_string());
        }

        if !self.config.enable_packet_processing {
            info!("数据包处理已禁用");
            self.is_initialized = true;
            return Ok(());
        }

        info!("初始化数据包处理器");

        // 初始化内存池
        if self.config.enable_memory_pool {
            self.initialize_memory_pool().await?;
        }

        // 初始化预分配缓冲区
        if self.config.enable_preallocation {
            self.initialize_preallocation_buffers().await?;
        }

        // 配置CPU亲和性
        if self.config.enable_cpu_affinity {
            self.configure_cpu_affinity().await?;
        }

        // 配置NUMA感知
        if self.config.enable_numa_awareness {
            self.configure_numa_awareness().await?;
        }

        // 初始化过滤规则
        if self.config.enable_packet_filtering {
            self.initialize_filter_rules().await?;
        }

        // 初始化分类规则
        if self.config.enable_packet_classification {
            self.initialize_classification_rules().await?;
        }

        self.is_initialized = true;
        info!("数据包处理器初始化完成");
        Ok(())
    }

    /// 启动数据包处理器
    pub async fn start(&mut self) -> Result<(), String> {
        if !self.is_initialized {
            self.initialize().await?;
        }

        if self.is_running {
            return Err("Packet processor is already running".to_string());
        }

        info!("启动数据包处理器");

        // 启动处理线程
        self.start_processing_threads().await?;

        // 启动数据包调度
        if self.config.enable_packet_scheduling {
            self.start_packet_scheduling().await?;
        }

        // 启动数据包聚合
        if self.config.enable_packet_aggregation {
            self.start_packet_aggregation().await?;
        }

        self.is_running = true;
        info!("数据包处理器已启动");
        Ok(())
    }

    /// 初始化内存池
    async fn initialize_memory_pool(&self) -> Result<(), String> {
        info!("初始化内存池: size={}", self.config.memory_pool_size);

        // 模拟内存池初始化
        tokio::time::sleep(Duration::from_millis(50)).await;

        info!("内存池初始化完成");
        Ok(())
    }

    /// 初始化预分配缓冲区
    async fn initialize_preallocation_buffers(&self) -> Result<(), String> {
        info!(
            "初始化预分配缓冲区: size={}",
            self.config.preallocation_buffer_size
        );

        // 模拟预分配缓冲区初始化
        tokio::time::sleep(Duration::from_millis(30)).await;

        info!("预分配缓冲区初始化完成");
        Ok(())
    }

    /// 配置CPU亲和性
    async fn configure_cpu_affinity(&self) -> Result<(), String> {
        info!("配置CPU亲和性: cores={:?}", self.config.cpu_cores);

        // 模拟CPU亲和性配置
        tokio::time::sleep(Duration::from_millis(20)).await;

        info!("CPU亲和性配置完成");
        Ok(())
    }

    /// 配置NUMA感知
    async fn configure_numa_awareness(&self) -> Result<(), String> {
        if let Some(numa_node_id) = self.config.numa_node_id {
            info!("配置NUMA感知: node_id={}", numa_node_id);

            // 模拟NUMA配置
            tokio::time::sleep(Duration::from_millis(20)).await;

            info!("NUMA感知配置完成");
        }

        Ok(())
    }

    /// 初始化过滤规则
    async fn initialize_filter_rules(&self) -> Result<(), String> {
        info!("初始化过滤规则: count={}", self.config.filter_rules.len());

        // 模拟过滤规则初始化
        tokio::time::sleep(Duration::from_millis(10)).await;

        info!("过滤规则初始化完成");
        Ok(())
    }

    /// 初始化分类规则
    async fn initialize_classification_rules(&self) -> Result<(), String> {
        info!(
            "初始化分类规则: count={}",
            self.config.classification_rules.len()
        );

        // 模拟分类规则初始化
        tokio::time::sleep(Duration::from_millis(10)).await;

        info!("分类规则初始化完成");
        Ok(())
    }

    /// 启动处理线程
    async fn start_processing_threads(&self) -> Result<(), String> {
        info!("启动处理线程: count={}", self.config.processing_threads);

        // 模拟处理线程启动
        tokio::time::sleep(Duration::from_millis(40)).await;

        info!("处理线程启动完成");
        Ok(())
    }

    /// 启动数据包调度
    async fn start_packet_scheduling(&self) -> Result<(), String> {
        info!(
            "启动数据包调度: algorithm={:?}",
            self.config.scheduling_algorithm
        );

        // 模拟数据包调度启动
        tokio::time::sleep(Duration::from_millis(20)).await;

        info!("数据包调度启动完成");
        Ok(())
    }

    /// 启动数据包聚合
    async fn start_packet_aggregation(&self) -> Result<(), String> {
        info!(
            "启动数据包聚合: threshold={}, timeout={}us",
            self.config.aggregation_threshold, self.config.aggregation_timeout_us
        );

        // 模拟数据包聚合启动
        tokio::time::sleep(Duration::from_millis(20)).await;

        info!("数据包聚合启动完成");
        Ok(())
    }

    /// 处理数据包
    pub async fn process_packet(&self, packet: &mut Packet) -> Result<(), String> {
        if !self.is_running {
            return Err("Packet processor is not running".to_string());
        }

        let start_time = Instant::now();

        // 数据包过滤
        if self.config.enable_packet_filtering {
            if !self.filter_packet(packet).await? {
                let mut stats = self.stats.lock().unwrap();
                stats.packets_filtered += 1;
                return Ok(());
            }
        }

        // 数据包分类
        if self.config.enable_packet_classification {
            self.classify_packet(packet).await?;
            let mut stats = self.stats.lock().unwrap();
            stats.packets_classified += 1;
        }

        // 数据包调度
        if self.config.enable_packet_scheduling {
            self.schedule_packet(packet).await?;
            let mut stats = self.stats.lock().unwrap();
            stats.packets_scheduled += 1;
        }

        // 数据包聚合
        if self.config.enable_packet_aggregation {
            if self.aggregate_packet(packet).await? {
                let mut stats = self.stats.lock().unwrap();
                stats.packets_aggregated += 1;
            }
        }

        // 处理数据包
        self.process_packet_data(packet).await?;

        let processing_time = start_time.elapsed().as_micros() as u64;

        // 更新统计信息
        let mut stats = self.stats.lock().unwrap();
        stats.total_packets_processed += 1;
        stats.total_bytes_processed += packet.packet_size as u64;
        stats.avg_packet_size =
            stats.total_bytes_processed as f64 / stats.total_packets_processed as f64;

        if stats.min_processing_time_us == 0 || processing_time < stats.min_processing_time_us {
            stats.min_processing_time_us = processing_time;
        }
        if processing_time > stats.max_processing_time_us {
            stats.max_processing_time_us = processing_time;
        }

        stats.avg_processing_time_us =
            (stats.avg_processing_time_us * (stats.total_packets_processed - 1) + processing_time)
                / stats.total_packets_processed;

        // 更新性能指标
        let mut metrics = self.metrics.lock().unwrap();
        metrics.total_processing_time_us += processing_time;
        metrics.total_packets += 1;
        metrics.total_bytes += packet.packet_size as u64;
        metrics.processing_throughput_mbps = (metrics.total_bytes as f64 * 8.0)
            / (metrics.total_processing_time_us as f64 / 1_000_000.0)
            / 1_000_000.0;
        metrics.processing_latency_us = metrics.total_processing_time_us / metrics.total_packets;

        packet.processed = true;

        info!(
            "数据包处理完成: packet_id={}, size={}, time={}us",
            packet.packet_id, packet.packet_size, processing_time
        );

        Ok(())
    }

    /// 过滤数据包
    async fn filter_packet(&self, packet: &Packet) -> Result<bool, String> {
        // 模拟数据包过滤
        tokio::time::sleep(Duration::from_micros(1)).await;

        // 简化实现：允许所有数据包
        Ok(true)
    }

    /// 分类数据包
    async fn classify_packet(&self, packet: &mut Packet) -> Result<(), String> {
        // 模拟数据包分类
        tokio::time::sleep(Duration::from_micros(1)).await;

        // 根据源IP分类
        if packet.source_ip.starts_with("192.168.") {
            packet.class = "internal".to_string();
        } else if packet.source_ip.starts_with("10.") {
            packet.class = "private".to_string();
        } else {
            packet.class = "external".to_string();
        }

        Ok(())
    }

    /// 调度数据包
    async fn schedule_packet(&self, packet: &mut Packet) -> Result<(), String> {
        // 模拟数据包调度
        tokio::time::sleep(Duration::from_micros(1)).await;

        // 根据优先级设置调度
        match packet.priority {
            0..=2 => packet.priority = 1, // 高优先级
            3..=5 => packet.priority = 2, // 中优先级
            _ => packet.priority = 3,     // 低优先级
        }

        Ok(())
    }

    /// 聚合数据包
    async fn aggregate_packet(&self, packet: &Packet) -> Result<bool, String> {
        // 模拟数据包聚合
        tokio::time::sleep(Duration::from_micros(1)).await;

        // 简化实现：不聚合
        Ok(false)
    }

    /// 处理数据包数据
    async fn process_packet_data(&self, packet: &mut Packet) -> Result<(), String> {
        // 模拟数据包数据处理
        tokio::time::sleep(Duration::from_micros(5)).await;

        // 处理数据包内容
        if packet.packet_data.len() > 0 {
            // 模拟数据处理
            packet.packet_data[0] = packet.packet_data[0].wrapping_add(1);
        }

        Ok(())
    }

    /// 批量处理数据包
    pub async fn process_packets_batch(&self, packets: &mut [Packet]) -> Result<(), String> {
        if !self.is_running {
            return Err("Packet processor is not running".to_string());
        }

        let start_time = Instant::now();

        for packet in packets.iter_mut() {
            self.process_packet(packet).await?;
        }

        let batch_processing_time = start_time.elapsed().as_micros() as u64;

        info!(
            "批量处理数据包完成: count={}, time={}us",
            packets.len(),
            batch_processing_time
        );

        Ok(())
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> PacketProcessingStats {
        self.stats.lock().unwrap().clone()
    }

    /// 获取性能指标
    pub fn get_metrics(&self) -> PacketProcessingMetrics {
        self.metrics.lock().unwrap().clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 检查是否已初始化
    pub fn is_initialized(&self) -> bool {
        self.is_initialized
    }

    /// 停止数据包处理器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Packet processor is not running".to_string());
        }

        info!("停止数据包处理器");

        // 停止数据包聚合
        if self.config.enable_packet_aggregation {
            self.stop_packet_aggregation().await?;
        }

        // 停止数据包调度
        if self.config.enable_packet_scheduling {
            self.stop_packet_scheduling().await?;
        }

        // 停止处理线程
        self.stop_processing_threads().await?;

        self.is_running = false;
        info!("数据包处理器已停止");
        Ok(())
    }

    /// 停止数据包聚合
    async fn stop_packet_aggregation(&self) -> Result<(), String> {
        info!("停止数据包聚合");

        // 模拟数据包聚合停止
        tokio::time::sleep(Duration::from_millis(10)).await;

        info!("数据包聚合已停止");
        Ok(())
    }

    /// 停止数据包调度
    async fn stop_packet_scheduling(&self) -> Result<(), String> {
        info!("停止数据包调度");

        // 模拟数据包调度停止
        tokio::time::sleep(Duration::from_millis(10)).await;

        info!("数据包调度已停止");
        Ok(())
    }

    /// 停止处理线程
    async fn stop_processing_threads(&self) -> Result<(), String> {
        info!("停止处理线程");

        // 模拟处理线程停止
        tokio::time::sleep(Duration::from_millis(20)).await;

        info!("处理线程已停止");
        Ok(())
    }
}

/// 数据包处理器构建器
pub struct PacketProcessorBuilder {
    config: PacketProcessingConfig,
}

impl PacketProcessorBuilder {
    pub fn new() -> Self {
        Self {
            config: PacketProcessingConfig::default(),
        }
    }

    pub fn enable_packet_processing(mut self, enabled: bool) -> Self {
        self.config.enable_packet_processing = enabled;
        self
    }

    pub fn processing_threads(mut self, threads: usize) -> Self {
        self.config.processing_threads = threads;
        self
    }

    pub fn batch_size(mut self, size: usize) -> Self {
        self.config.batch_size = size;
        self
    }

    pub fn enable_zero_copy(mut self, enabled: bool) -> Self {
        self.config.enable_zero_copy = enabled;
        self
    }

    pub fn enable_preallocation(mut self, enabled: bool) -> Self {
        self.config.enable_preallocation = enabled;
        self
    }

    pub fn preallocation_buffer_size(mut self, size: usize) -> Self {
        self.config.preallocation_buffer_size = size;
        self
    }

    pub fn enable_memory_pool(mut self, enabled: bool) -> Self {
        self.config.enable_memory_pool = enabled;
        self
    }

    pub fn memory_pool_size(mut self, size: usize) -> Self {
        self.config.memory_pool_size = size;
        self
    }

    pub fn enable_cpu_affinity(mut self, enabled: bool) -> Self {
        self.config.enable_cpu_affinity = enabled;
        self
    }

    pub fn cpu_cores(mut self, cores: Vec<u32>) -> Self {
        self.config.cpu_cores = cores;
        self
    }

    pub fn enable_numa_awareness(mut self, enabled: bool) -> Self {
        self.config.enable_numa_awareness = enabled;
        self
    }

    pub fn numa_node_id(mut self, node_id: u32) -> Self {
        self.config.numa_node_id = Some(node_id);
        self
    }

    pub fn enable_interrupt_mode(mut self, enabled: bool) -> Self {
        self.config.enable_interrupt_mode = enabled;
        self
    }

    pub fn interrupt_timeout(mut self, timeout_us: u64) -> Self {
        self.config.interrupt_timeout_us = timeout_us;
        self
    }

    pub fn enable_polling_mode(mut self, enabled: bool) -> Self {
        self.config.enable_polling_mode = enabled;
        self
    }

    pub fn polling_interval(mut self, interval_us: u64) -> Self {
        self.config.polling_interval_us = interval_us;
        self
    }

    pub fn enable_load_balancing(mut self, enabled: bool) -> Self {
        self.config.enable_load_balancing = enabled;
        self
    }

    pub fn load_balancing_algorithm(mut self, algorithm: LoadBalancingAlgorithm) -> Self {
        self.config.load_balancing_algorithm = algorithm;
        self
    }

    pub fn enable_flow_control(mut self, enabled: bool) -> Self {
        self.config.enable_flow_control = enabled;
        self
    }

    pub fn flow_control_threshold(mut self, threshold: u32) -> Self {
        self.config.flow_control_threshold = threshold;
        self
    }

    pub fn enable_congestion_control(mut self, enabled: bool) -> Self {
        self.config.enable_congestion_control = enabled;
        self
    }

    pub fn congestion_control_algorithm(mut self, algorithm: CongestionControlAlgorithm) -> Self {
        self.config.congestion_control_algorithm = algorithm;
        self
    }

    pub fn enable_qos(mut self, enabled: bool) -> Self {
        self.config.enable_qos = enabled;
        self
    }

    pub fn qos_policy(mut self, policy: QosPolicy) -> Self {
        self.config.qos_policy = policy;
        self
    }

    pub fn enable_packet_filtering(mut self, enabled: bool) -> Self {
        self.config.enable_packet_filtering = enabled;
        self
    }

    pub fn filter_rules(mut self, rules: Vec<FilterRule>) -> Self {
        self.config.filter_rules = rules;
        self
    }

    pub fn enable_packet_classification(mut self, enabled: bool) -> Self {
        self.config.enable_packet_classification = enabled;
        self
    }

    pub fn classification_rules(mut self, rules: Vec<ClassificationRule>) -> Self {
        self.config.classification_rules = rules;
        self
    }

    pub fn enable_packet_scheduling(mut self, enabled: bool) -> Self {
        self.config.enable_packet_scheduling = enabled;
        self
    }

    pub fn scheduling_algorithm(mut self, algorithm: SchedulingAlgorithm) -> Self {
        self.config.scheduling_algorithm = algorithm;
        self
    }

    pub fn enable_packet_aggregation(mut self, enabled: bool) -> Self {
        self.config.enable_packet_aggregation = enabled;
        self
    }

    pub fn aggregation_threshold(mut self, threshold: usize) -> Self {
        self.config.aggregation_threshold = threshold;
        self
    }

    pub fn aggregation_timeout(mut self, timeout_us: u64) -> Self {
        self.config.aggregation_timeout_us = timeout_us;
        self
    }

    pub fn build(self) -> PacketProcessor {
        PacketProcessor::new(self.config)
    }
}

impl Default for PacketProcessorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_packet_processor_creation() {
        let processor = PacketProcessorBuilder::new()
            .enable_packet_processing(true)
            .processing_threads(2)
            .batch_size(16)
            .enable_zero_copy(true)
            .build();

        assert!(!processor.is_running());
        assert!(!processor.is_initialized());
    }

    #[tokio::test]
    async fn test_packet_processor_initialization() {
        let mut processor = PacketProcessorBuilder::new()
            .enable_packet_processing(true)
            .processing_threads(2)
            .enable_memory_pool(true)
            .enable_preallocation(true)
            .build();

        let result = processor.initialize().await;
        assert!(result.is_ok());
        assert!(processor.is_initialized());
    }

    #[tokio::test]
    async fn test_packet_processor_start_stop() {
        let mut processor = PacketProcessorBuilder::new()
            .enable_packet_processing(true)
            .processing_threads(1)
            .build();

        processor.initialize().await.unwrap();
        processor.start().await.unwrap();
        assert!(processor.is_running());

        processor.stop().await.unwrap();
        assert!(!processor.is_running());
    }

    #[tokio::test]
    async fn test_packet_processor_operations() {
        let mut processor = PacketProcessorBuilder::new()
            .enable_packet_processing(true)
            .processing_threads(1)
            .enable_packet_filtering(true)
            .enable_packet_classification(true)
            .enable_packet_scheduling(true)
            .build();

        processor.initialize().await.unwrap();
        processor.start().await.unwrap();

        // 测试单个数据包处理
        let mut packet = Packet {
            packet_id: 1,
            source_ip: "192.168.1.1".to_string(),
            destination_ip: "192.168.1.2".to_string(),
            source_port: 8080,
            destination_port: 9090,
            protocol: "TCP".to_string(),
            packet_size: 1024,
            packet_data: vec![1, 2, 3, 4, 5],
            timestamp: 1234567890,
            priority: 1,
            class: "".to_string(),
            processed: false,
        };

        let result = processor.process_packet(&mut packet).await;
        assert!(result.is_ok());
        assert!(packet.processed);
        assert!(!packet.class.is_empty());

        // 测试批量数据包处理
        let mut packets = vec![
            Packet {
                packet_id: 2,
                source_ip: "10.0.0.1".to_string(),
                destination_ip: "10.0.0.2".to_string(),
                source_port: 80,
                destination_port: 443,
                protocol: "UDP".to_string(),
                packet_size: 512,
                packet_data: vec![6, 7, 8, 9, 10],
                timestamp: 1234567891,
                priority: 2,
                class: "".to_string(),
                processed: false,
            },
            Packet {
                packet_id: 3,
                source_ip: "8.8.8.8".to_string(),
                destination_ip: "8.8.4.4".to_string(),
                source_port: 53,
                destination_port: 53,
                protocol: "UDP".to_string(),
                packet_size: 256,
                packet_data: vec![11, 12, 13, 14, 15],
                timestamp: 1234567892,
                priority: 3,
                class: "".to_string(),
                processed: false,
            },
        ];

        let result = processor.process_packets_batch(&mut packets).await;
        assert!(result.is_ok());
        assert!(packets[0].processed);
        assert!(packets[1].processed);

        processor.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_packet_processor_stats() {
        let mut processor = PacketProcessorBuilder::new()
            .enable_packet_processing(true)
            .processing_threads(1)
            .build();

        processor.initialize().await.unwrap();
        processor.start().await.unwrap();

        // 处理一些数据包
        for i in 0..10 {
            let mut packet = Packet {
                packet_id: i,
                source_ip: "192.168.1.1".to_string(),
                destination_ip: "192.168.1.2".to_string(),
                source_port: 8080,
                destination_port: 9090,
                protocol: "TCP".to_string(),
                packet_size: 1024,
                packet_data: vec![1, 2, 3, 4, 5],
                timestamp: 1234567890,
                priority: 1,
                class: "".to_string(),
                processed: false,
            };

            processor.process_packet(&mut packet).await.unwrap();
        }

        let stats = processor.get_stats();
        assert_eq!(stats.total_packets_processed, 10);
        assert_eq!(stats.total_bytes_processed, 10240);
        assert!(stats.avg_packet_size > 0.0);
        assert!(stats.avg_processing_time_us > 0);

        let metrics = processor.get_metrics();
        assert_eq!(metrics.total_packets, 10);
        assert_eq!(metrics.total_bytes, 10240);
        assert!(metrics.processing_throughput_mbps > 0.0);
        assert!(metrics.processing_latency_us > 0);

        processor.stop().await.unwrap();
    }
}
