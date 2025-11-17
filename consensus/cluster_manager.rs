//! 集群管理器
//!
//! 实现Raft集群的管理和协调

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{debug, error, info, warn};

use super::raft_consensus::{ClusterMember, RaftConfig, RaftNode, RaftState};

/// 集群配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterConfig {
    /// 集群ID
    pub cluster_id: u64,
    /// 集群名称
    pub cluster_name: String,
    /// 最小节点数
    pub min_nodes: usize,
    /// 最大节点数
    pub max_nodes: usize,
    /// 是否启用自动扩展
    pub enable_auto_scaling: bool,
    /// 扩展阈值（CPU使用率）
    pub scale_up_threshold: f64,
    /// 收缩阈值（CPU使用率）
    pub scale_down_threshold: f64,
    /// 是否启用故障转移
    pub enable_failover: bool,
    /// 故障检测间隔（秒）
    pub failure_detection_interval: u64,
    /// 故障恢复超时（秒）
    pub failure_recovery_timeout: u64,
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self {
            cluster_id: 1,
            cluster_name: "trading-engine-cluster".to_string(),
            min_nodes: 3,
            max_nodes: 10,
            enable_auto_scaling: true,
            scale_up_threshold: 80.0,
            scale_down_threshold: 20.0,
            enable_failover: true,
            failure_detection_interval: 30,
            failure_recovery_timeout: 300,
        }
    }
}

/// 集群状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClusterStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Recovering,
    Scaling,
}

/// 集群统计信息
#[derive(Debug, Clone, Default)]
pub struct ClusterStats {
    pub total_nodes: u64,
    pub active_nodes: u64,
    pub failed_nodes: u64,
    pub leader_node: Option<u64>,
    pub current_term: u64,
    pub total_operations: u64,
    pub successful_operations: u64,
    pub failed_operations: u64,
    pub avg_operation_latency_ms: u64,
    pub min_operation_latency_ms: u64,
    pub max_operation_latency_ms: u64,
    pub cluster_uptime_seconds: u64,
}

/// 集群管理器
pub struct ClusterManager {
    config: ClusterConfig,
    stats: ClusterStats,
    nodes: HashMap<u64, Arc<Mutex<RaftNode>>>,
    cluster_status: ClusterStatus,
    is_running: bool,
    start_time: Instant,
    failure_detection_handle: Option<tokio::task::JoinHandle<()>>,
    auto_scaling_handle: Option<tokio::task::JoinHandle<()>>,
}

impl ClusterManager {
    /// 创建新的集群管理器
    pub fn new(config: ClusterConfig) -> Self {
        Self {
            config,
            stats: ClusterStats::default(),
            nodes: HashMap::new(),
            cluster_status: ClusterStatus::Healthy,
            is_running: false,
            start_time: Instant::now(),
            failure_detection_handle: None,
            auto_scaling_handle: None,
        }
    }

    /// 启动集群管理器
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Cluster manager is already running".to_string());
        }

        info!("启动集群管理器: {}", self.config.cluster_name);

        // 初始化集群节点
        self.initialize_cluster_nodes().await?;

        // 启动故障检测
        if self.config.enable_failover {
            self.start_failure_detection().await?;
        }

        // 启动自动扩展
        if self.config.enable_auto_scaling {
            self.start_auto_scaling().await?;
        }

        self.is_running = true;
        info!("集群管理器已启动");
        Ok(())
    }

    /// 初始化集群节点
    async fn initialize_cluster_nodes(&mut self) -> Result<(), String> {
        // 创建初始节点
        for node_id in 1..=self.config.min_nodes {
            let raft_config = RaftConfig {
                node_id: node_id as u64,
                cluster_id: self.config.cluster_id,
                ..Default::default()
            };

            let mut node = RaftNode::new(raft_config);
            node.start().await?;

            self.nodes
                .insert(node_id as u64, Arc::new(Mutex::new(node)));
            self.stats.total_nodes += 1;
            self.stats.active_nodes += 1;
        }

        info!("初始化了 {} 个集群节点", self.config.min_nodes);
        Ok(())
    }

    /// 启动故障检测
    async fn start_failure_detection(&mut self) -> Result<(), String> {
        let nodes = self.nodes.clone();
        let config = self.config.clone();
        let _stats = Arc::new(Mutex::new(self.stats.clone()));

        let handle = tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_secs(config.failure_detection_interval));

            loop {
                interval.tick().await;

                // 检查每个节点的健康状态
                for (node_id, node) in &nodes {
                    if let Ok(node_guard) = node.lock() {
                        if !node_guard.is_running() {
                            warn!("节点 {} 未运行", node_id);
                            // 这里应该实现故障恢复逻辑
                        }
                    }
                }
            }
        });

        self.failure_detection_handle = Some(handle);
        Ok(())
    }

    /// 启动自动扩展
    async fn start_auto_scaling(&mut self) -> Result<(), String> {
        let _nodes = self.nodes.clone();
        let _config = self.config.clone();
        let _stats = Arc::new(Mutex::new(self.stats.clone()));

        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60)); // 每分钟检查一次

            loop {
                interval.tick().await;

                // 这里应该实现实际的自动扩展逻辑
                // 检查CPU使用率、内存使用率等指标
                // 根据阈值决定是否扩展或收缩集群

                debug!("检查自动扩展条件...");
            }
        });

        self.auto_scaling_handle = Some(handle);
        Ok(())
    }

    /// 添加节点
    pub async fn add_node(
        &mut self,
        node_id: u64,
        address: String,
        port: u16,
    ) -> Result<(), String> {
        if self.nodes.contains_key(&node_id) {
            return Err(format!("Node {} already exists", node_id));
        }

        if self.nodes.len() >= self.config.max_nodes {
            return Err(format!(
                "Maximum number of nodes ({}) reached",
                self.config.max_nodes
            ));
        }

        let raft_config = RaftConfig {
            node_id,
            cluster_id: self.config.cluster_id,
            ..Default::default()
        };

        let mut node = RaftNode::new(raft_config);
        node.start().await?;

        self.nodes.insert(node_id, Arc::new(Mutex::new(node)));
        self.stats.total_nodes += 1;
        self.stats.active_nodes += 1;

        info!("添加节点: {} ({}:{})", node_id, address, port);
        Ok(())
    }

    /// 移除节点
    pub async fn remove_node(&mut self, node_id: u64) -> Result<(), String> {
        if !self.nodes.contains_key(&node_id) {
            return Err(format!("Node {} not found", node_id));
        }

        if self.nodes.len() <= self.config.min_nodes {
            return Err(format!(
                "Cannot remove node: minimum number of nodes ({}) required",
                self.config.min_nodes
            ));
        }

        if let Some(node) = self.nodes.remove(&node_id) {
            if let Ok(mut node_guard) = node.lock() {
                node_guard.stop().await?;
            }
        }

        self.stats.total_nodes -= 1;
        self.stats.active_nodes -= 1;

        info!("移除节点: {}", node_id);
        Ok(())
    }

    /// 获取集群状态
    pub async fn get_cluster_status(&mut self) -> Result<ClusterStatus, String> {
        if !self.is_running {
            return Err("Cluster manager is not running".to_string());
        }

        let mut healthy_nodes = 0;
        let mut total_nodes = 0;
        let mut leader_count = 0;

        for (node_id, node) in &self.nodes {
            if let Ok(node_guard) = node.lock() {
                total_nodes += 1;

                if node_guard.is_running() {
                    healthy_nodes += 1;

                    if node_guard.get_state() == RaftState::Leader {
                        leader_count += 1;
                        self.stats.leader_node = Some(*node_id);
                    }
                }
            }
        }

        // 确定集群状态
        let health_ratio = healthy_nodes as f64 / total_nodes as f64;

        if health_ratio >= 0.8 && leader_count == 1 {
            self.cluster_status = ClusterStatus::Healthy;
        } else if health_ratio >= 0.5 && leader_count <= 1 {
            self.cluster_status = ClusterStatus::Degraded;
        } else {
            self.cluster_status = ClusterStatus::Unhealthy;
        }

        Ok(self.cluster_status.clone())
    }

    /// 执行集群操作
    pub async fn execute_operation(&mut self, operation: Vec<u8>) -> Result<u64, String> {
        if !self.is_running {
            return Err("Cluster manager is not running".to_string());
        }

        let start_time = Instant::now();

        // 找到领导者节点
        let leader_node = self.find_leader_node().await?;

        if let Some(node) = self.nodes.get(&leader_node) {
            if let Ok(mut node_guard) = node.lock() {
                let result = node_guard.append_log_entry(operation);

                let operation_time = start_time.elapsed().as_millis() as u64;

                match result {
                    Ok(index) => {
                        self.stats.total_operations += 1;
                        self.stats.successful_operations += 1;

                        // 更新延迟统计
                        if self.stats.min_operation_latency_ms == 0
                            || operation_time < self.stats.min_operation_latency_ms
                        {
                            self.stats.min_operation_latency_ms = operation_time;
                        }
                        if operation_time > self.stats.max_operation_latency_ms {
                            self.stats.max_operation_latency_ms = operation_time;
                        }

                        self.stats.avg_operation_latency_ms = (self.stats.avg_operation_latency_ms
                            * (self.stats.successful_operations - 1)
                            + operation_time)
                            / self.stats.successful_operations;

                        info!(
                            "操作执行成功: index={}, latency={}ms",
                            index, operation_time
                        );
                        Ok(index)
                    },
                    Err(e) => {
                        self.stats.total_operations += 1;
                        self.stats.failed_operations += 1;
                        error!("操作执行失败: {}", e);
                        Err(e)
                    },
                }
            } else {
                Err("Failed to lock node".to_string())
            }
        } else {
            Err("Leader node not found".to_string())
        }
    }

    /// 查找领导者节点
    async fn find_leader_node(&self) -> Result<u64, String> {
        for (node_id, node) in &self.nodes {
            if let Ok(node_guard) = node.lock() {
                if node_guard.get_state() == RaftState::Leader {
                    return Ok(*node_id);
                }
            }
        }
        Err("No leader node found".to_string())
    }

    /// 获取集群统计信息
    pub fn get_cluster_stats(&self) -> ClusterStats {
        let mut stats = self.stats.clone();
        stats.cluster_uptime_seconds = self.start_time.elapsed().as_secs();
        stats
    }

    /// 获取集群成员
    pub fn get_cluster_members(&self) -> Vec<ClusterMember> {
        let mut members = Vec::new();

        for (_node_id, node) in &self.nodes {
            if let Ok(node_guard) = node.lock() {
                let node_members = node_guard.get_cluster_members();
                members.extend(node_members);
            }
        }

        members
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止集群管理器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Cluster manager is not running".to_string());
        }

        // 停止故障检测
        if let Some(handle) = self.failure_detection_handle.take() {
            handle.abort();
        }

        // 停止自动扩展
        if let Some(handle) = self.auto_scaling_handle.take() {
            handle.abort();
        }

        // 停止所有节点
        for (node_id, node) in &self.nodes {
            if let Ok(mut node_guard) = node.lock() {
                if let Err(e) = node_guard.stop().await {
                    warn!("停止节点 {} 失败: {}", node_id, e);
                }
            }
        }

        self.is_running = false;
        info!("集群管理器已停止");
        Ok(())
    }
}

/// 集群管理器构建器
pub struct ClusterManagerBuilder {
    config: ClusterConfig,
}

impl ClusterManagerBuilder {
    pub fn new() -> Self {
        Self {
            config: ClusterConfig::default(),
        }
    }

    pub fn cluster_id(mut self, cluster_id: u64) -> Self {
        self.config.cluster_id = cluster_id;
        self
    }

    pub fn cluster_name(mut self, name: String) -> Self {
        self.config.cluster_name = name;
        self
    }

    pub fn min_nodes(mut self, min_nodes: usize) -> Self {
        self.config.min_nodes = min_nodes;
        self
    }

    pub fn max_nodes(mut self, max_nodes: usize) -> Self {
        self.config.max_nodes = max_nodes;
        self
    }

    pub fn enable_auto_scaling(mut self, enabled: bool) -> Self {
        self.config.enable_auto_scaling = enabled;
        self
    }

    pub fn scale_up_threshold(mut self, threshold: f64) -> Self {
        self.config.scale_up_threshold = threshold;
        self
    }

    pub fn scale_down_threshold(mut self, threshold: f64) -> Self {
        self.config.scale_down_threshold = threshold;
        self
    }

    pub fn enable_failover(mut self, enabled: bool) -> Self {
        self.config.enable_failover = enabled;
        self
    }

    pub fn failure_detection_interval(mut self, interval: u64) -> Self {
        self.config.failure_detection_interval = interval;
        self
    }

    pub fn failure_recovery_timeout(mut self, timeout: u64) -> Self {
        self.config.failure_recovery_timeout = timeout;
        self
    }

    pub fn build(self) -> ClusterManager {
        ClusterManager::new(self.config)
    }
}

impl Default for ClusterManagerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cluster_manager_creation() {
        let manager = ClusterManagerBuilder::new()
            .cluster_id(1)
            .cluster_name("test-cluster".to_string())
            .min_nodes(3)
            .max_nodes(10)
            .build();

        assert!(!manager.is_running());
        assert_eq!(manager.get_cluster_stats().total_nodes, 0);
    }

    #[tokio::test]
    async fn test_cluster_manager_startup() {
        let mut manager = ClusterManagerBuilder::new()
            .min_nodes(3)
            .max_nodes(10)
            .enable_failover(false)
            .enable_auto_scaling(false)
            .build();

        let result = manager.start().await;
        assert!(result.is_ok());
        assert!(manager.is_running());

        let stats = manager.get_cluster_stats();
        assert_eq!(stats.total_nodes, 3);
        assert_eq!(stats.active_nodes, 3);

        manager.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_cluster_operations() {
        let mut manager = ClusterManagerBuilder::new()
            .min_nodes(3)
            .max_nodes(10)
            .enable_failover(false)
            .enable_auto_scaling(false)
            .build();

        manager.start().await.unwrap();

        // 执行操作
        let operation = b"test_operation".to_vec();
        let result = manager.execute_operation(operation).await;
        assert!(result.is_ok());

        let stats = manager.get_cluster_stats();
        assert_eq!(stats.total_operations, 1);
        assert_eq!(stats.successful_operations, 1);

        manager.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_cluster_status() {
        let mut manager = ClusterManagerBuilder::new()
            .min_nodes(3)
            .max_nodes(10)
            .enable_failover(false)
            .enable_auto_scaling(false)
            .build();

        manager.start().await.unwrap();

        let status = manager.get_cluster_status().await;
        assert!(status.is_ok());

        let cluster_status = status.unwrap();
        assert!(matches!(
            cluster_status,
            ClusterStatus::Healthy | ClusterStatus::Degraded
        ));

        manager.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_node_management() {
        let mut manager = ClusterManagerBuilder::new()
            .min_nodes(3)
            .max_nodes(10)
            .enable_failover(false)
            .enable_auto_scaling(false)
            .build();

        manager.start().await.unwrap();

        // 添加节点
        let result = manager.add_node(4, "127.0.0.1".to_string(), 8083).await;
        assert!(result.is_ok());

        let stats = manager.get_cluster_stats();
        assert_eq!(stats.total_nodes, 4);
        assert_eq!(stats.active_nodes, 4);

        // 移除节点
        let result = manager.remove_node(4).await;
        assert!(result.is_ok());

        let stats = manager.get_cluster_stats();
        assert_eq!(stats.total_nodes, 3);
        assert_eq!(stats.active_nodes, 3);

        manager.stop().await.unwrap();
    }
}
