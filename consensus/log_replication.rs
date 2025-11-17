//! 日志复制
//!
//! 实现Raft日志复制机制

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{info, warn};

use super::raft_consensus::{LogEntry, RaftNode, RaftState};

/// 日志复制配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogReplicationConfig {
    /// 日志复制超时时间（毫秒）
    pub replication_timeout_ms: u64,
    /// 批量复制大小
    pub batch_size: usize,
    /// 最大重试次数
    pub max_retry_count: u32,
    /// 重试间隔（毫秒）
    pub retry_interval_ms: u64,
    /// 是否启用并行复制
    pub enable_parallel_replication: bool,
    /// 并行复制线程数
    pub parallel_threads: usize,
    /// 是否启用压缩
    pub enable_compression: bool,
    /// 压缩阈值（字节）
    pub compression_threshold: usize,
}

impl Default for LogReplicationConfig {
    fn default() -> Self {
        Self {
            replication_timeout_ms: 500,
            batch_size: 100,
            max_retry_count: 3,
            retry_interval_ms: 100,
            enable_parallel_replication: true,
            parallel_threads: 4,
            enable_compression: true,
            compression_threshold: 1024,
        }
    }
}

/// 复制状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReplicationStatus {
    NotStarted,
    InProgress,
    Completed,
    Failed,
    Timeout,
}

/// 复制请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplicationRequest {
    pub leader_id: u64,
    pub term: u64,
    pub prev_log_index: u64,
    pub prev_log_term: u64,
    pub entries: Vec<LogEntry>,
    pub leader_commit: u64,
    pub timestamp: u64,
}

/// 复制响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplicationResponse {
    pub follower_id: u64,
    pub term: u64,
    pub success: bool,
    pub match_index: u64,
    pub timestamp: u64,
}

/// 复制结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplicationResult {
    pub leader_id: u64,
    pub term: u64,
    pub entries_replicated: u32,
    pub successful_replications: u32,
    pub failed_replications: u32,
    pub replication_duration_ms: u64,
    pub timestamp: u64,
}

/// 复制统计信息
#[derive(Debug, Clone, Default)]
pub struct ReplicationStats {
    pub total_replications: u64,
    pub successful_replications: u64,
    pub failed_replications: u64,
    pub timeout_replications: u64,
    pub total_entries_replicated: u64,
    pub avg_replication_duration_ms: u64,
    pub min_replication_duration_ms: u64,
    pub max_replication_duration_ms: u64,
    pub avg_entries_per_replication: f64,
}

/// 日志复制器
pub struct LogReplicator {
    config: LogReplicationConfig,
    stats: ReplicationStats,
    current_replication: Option<ReplicationResult>,
    replication_status: ReplicationStatus,
    is_running: bool,
}

impl LogReplicator {
    /// 创建新的日志复制器
    pub fn new(config: LogReplicationConfig) -> Self {
        Self {
            config,
            stats: ReplicationStats::default(),
            current_replication: None,
            replication_status: ReplicationStatus::NotStarted,
            is_running: false,
        }
    }

    /// 启动复制器
    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Log replicator is already running".to_string());
        }

        self.is_running = true;
        info!("日志复制器已启动");
        Ok(())
    }

    /// 开始日志复制
    pub async fn start_replication(
        &mut self,
        leader_node: &mut RaftNode,
        cluster_nodes: &HashMap<u64, RaftNode>,
    ) -> Result<ReplicationResult, String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        if self.replication_status == ReplicationStatus::InProgress {
            return Err("Replication is already in progress".to_string());
        }

        if leader_node.state != RaftState::Leader {
            return Err("Only leader can start replication".to_string());
        }

        let start_time = Instant::now();
        let leader_id = leader_node.config.node_id;
        let term = leader_node.stats.current_term;

        info!("开始日志复制: leader={}, term={}", leader_id, term);

        // 更新复制状态
        self.replication_status = ReplicationStatus::InProgress;
        self.stats.total_replications += 1;

        // 准备复制请求
        let entries_to_replicate = self.prepare_entries_to_replicate(leader_node)?;
        let prev_log_index = if entries_to_replicate.is_empty() {
            0
        } else {
            entries_to_replicate[0].index - 1
        };
        let prev_log_term = if prev_log_index > 0 {
            leader_node
                .get_log_entry(prev_log_index)
                .map(|e| e.term)
                .unwrap_or(0)
        } else {
            0
        };

        let replication_request = ReplicationRequest {
            leader_id,
            term,
            prev_log_index,
            prev_log_term,
            entries: entries_to_replicate.clone(),
            leader_commit: leader_node.stats.commit_index,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        // 发送复制请求
        let mut successful_replications = 0;
        let mut failed_replications = 0;
        let total_nodes = cluster_nodes.len();

        for (node_id, node) in cluster_nodes {
            if *node_id == leader_id {
                continue; // 跳过领导者
            }

            // 发送复制请求
            match self
                .send_replication_request(node, &replication_request)
                .await
            {
                Ok(response) => {
                    if response.success {
                        successful_replications += 1;
                        info!(
                            "复制成功: follower={}, match_index={}",
                            response.follower_id, response.match_index
                        );
                    } else {
                        failed_replications += 1;
                        warn!("复制失败: follower={}", response.follower_id);
                    }
                },
                Err(e) => {
                    failed_replications += 1;
                    warn!("发送复制请求失败: follower={}, error={}", node_id, e);
                },
            }
        }

        let replication_duration = start_time.elapsed().as_millis() as u64;

        // 检查是否获得多数确认
        let majority = (total_nodes / 2) + 1;
        let is_successful = successful_replications >= majority;

        let result = ReplicationResult {
            leader_id,
            term,
            entries_replicated: entries_to_replicate.len() as u32,
            successful_replications: successful_replications as u32,
            failed_replications: failed_replications as u32,
            replication_duration_ms: replication_duration,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        // 更新统计信息
        if is_successful {
            self.stats.successful_replications += 1;
            self.stats.total_entries_replicated += entries_to_replicate.len() as u64;
            info!(
                "日志复制成功: leader={}, entries={}, successful={}/{}",
                leader_id,
                entries_to_replicate.len(),
                successful_replications,
                total_nodes
            );
        } else {
            self.stats.failed_replications += 1;
            warn!(
                "日志复制失败: leader={}, entries={}, successful={}/{}",
                leader_id,
                entries_to_replicate.len(),
                successful_replications,
                total_nodes
            );
        }

        // 更新复制持续时间统计
        if self.stats.min_replication_duration_ms == 0
            || replication_duration < self.stats.min_replication_duration_ms
        {
            self.stats.min_replication_duration_ms = replication_duration;
        }
        if replication_duration > self.stats.max_replication_duration_ms {
            self.stats.max_replication_duration_ms = replication_duration;
        }

        self.stats.avg_replication_duration_ms = (self.stats.avg_replication_duration_ms
            * (self.stats.total_replications - 1)
            + replication_duration)
            / self.stats.total_replications;

        // 更新平均条目数统计
        self.stats.avg_entries_per_replication =
            self.stats.total_entries_replicated as f64 / self.stats.total_replications as f64;

        self.current_replication = Some(result.clone());
        self.replication_status = ReplicationStatus::Completed;

        Ok(result)
    }

    /// 准备要复制的条目
    fn prepare_entries_to_replicate(
        &self,
        leader_node: &RaftNode,
    ) -> Result<Vec<LogEntry>, String> {
        let mut entries = Vec::new();
        let start_index = leader_node.stats.commit_index + 1;
        let end_index = leader_node.log_entries.len() as u64;

        for index in start_index..=end_index {
            if let Some(entry) = leader_node.get_log_entry(index) {
                entries.push(entry);
            }
        }

        // 限制批量大小
        if entries.len() > self.config.batch_size {
            entries.truncate(self.config.batch_size);
        }

        Ok(entries)
    }

    /// 发送复制请求
    async fn send_replication_request(
        &self,
        node: &RaftNode,
        request: &ReplicationRequest,
    ) -> Result<ReplicationResponse, String> {
        // 这里应该实现实际的网络通信
        // 为了演示，我们模拟复制请求处理

        // 模拟网络延迟
        tokio::time::sleep(Duration::from_millis(10)).await;

        // 模拟复制决策逻辑
        let success = self.simulate_replication_decision(node, request);

        Ok(ReplicationResponse {
            follower_id: node.config.node_id,
            term: request.term,
            success,
            match_index: if success {
                request.prev_log_index + request.entries.len() as u64
            } else {
                0
            },
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }

    /// 模拟复制决策
    fn simulate_replication_decision(&self, node: &RaftNode, request: &ReplicationRequest) -> bool {
        // 检查任期
        if request.term < node.stats.current_term {
            return false;
        }

        // 检查前一个日志条目
        if request.prev_log_index > 0 {
            if let Some(entry) = node.get_log_entry(request.prev_log_index) {
                if entry.term != request.prev_log_term {
                    return false;
                }
            } else {
                return false;
            }
        }

        // 接受复制
        true
    }

    /// 处理复制请求
    pub fn handle_replication_request(
        &mut self,
        node: &mut RaftNode,
        request: ReplicationRequest,
    ) -> Result<ReplicationResponse, String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        let entries_count = request.entries.len();
        let success = self.simulate_replication_decision(node, &request);

        if success {
            // 添加新的日志条目
            for entry in &request.entries {
                if entry.index == node.log_entries.len() as u64 + 1 {
                    node.log_entries.push(entry.clone());
                    node.stats.log_entries_count += 1;
                }
            }

            // 更新提交索引
            if request.leader_commit > node.stats.commit_index {
                node.stats.commit_index = request.leader_commit;
            }

            info!(
                "处理复制请求成功: follower={}, entries={}",
                node.config.node_id, entries_count
            );
        } else {
            warn!("处理复制请求失败: follower={}", node.config.node_id);
        }

        Ok(ReplicationResponse {
            follower_id: node.config.node_id,
            term: request.term,
            success,
            match_index: if success {
                request.prev_log_index + request.entries.len() as u64
            } else {
                0
            },
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }

    /// 处理复制响应
    pub fn handle_replication_response(
        &mut self,
        node: &mut RaftNode,
        response: ReplicationResponse,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        if response.term != node.stats.current_term {
            return Ok(());
        }

        if response.success {
            // 更新匹配索引
            if response.match_index > node.stats.commit_index {
                node.stats.commit_index = response.match_index;
            }
            info!(
                "处理复制响应成功: follower={}, match_index={}",
                response.follower_id, response.match_index
            );
        } else {
            warn!("处理复制响应失败: follower={}", response.follower_id);
        }

        Ok(())
    }

    /// 检查复制超时
    pub fn check_replication_timeout(&mut self, node: &mut RaftNode) -> Result<bool, String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        if node.state != RaftState::Leader {
            return Ok(false);
        }

        // 检查是否超时
        if let Some(replication_timeout) = node.election_timeout {
            if Instant::now() > replication_timeout {
                self.stats.timeout_replications += 1;
                self.replication_status = ReplicationStatus::Timeout;
                info!("复制超时: node={}", node.config.node_id);
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// 重置复制状态
    pub fn reset_replication_state(&mut self, node: &mut RaftNode) -> Result<(), String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        self.replication_status = ReplicationStatus::NotStarted;
        self.current_replication = None;

        info!("重置复制状态: node={}", node.config.node_id);
        Ok(())
    }

    /// 获取当前复制结果
    pub fn get_current_replication(&self) -> Option<ReplicationResult> {
        self.current_replication.clone()
    }

    /// 获取复制状态
    pub fn get_replication_status(&self) -> ReplicationStatus {
        self.replication_status.clone()
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> ReplicationStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止复制器
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Log replicator is not running".to_string());
        }

        self.is_running = false;
        self.replication_status = ReplicationStatus::NotStarted;
        self.current_replication = None;
        info!("日志复制器已停止");
        Ok(())
    }
}

/// 日志复制器构建器
pub struct LogReplicatorBuilder {
    config: LogReplicationConfig,
}

impl LogReplicatorBuilder {
    pub fn new() -> Self {
        Self {
            config: LogReplicationConfig::default(),
        }
    }

    pub fn replication_timeout(mut self, timeout_ms: u64) -> Self {
        self.config.replication_timeout_ms = timeout_ms;
        self
    }

    pub fn batch_size(mut self, size: usize) -> Self {
        self.config.batch_size = size;
        self
    }

    pub fn max_retry_count(mut self, count: u32) -> Self {
        self.config.max_retry_count = count;
        self
    }

    pub fn retry_interval(mut self, interval_ms: u64) -> Self {
        self.config.retry_interval_ms = interval_ms;
        self
    }

    pub fn enable_parallel_replication(mut self, enabled: bool) -> Self {
        self.config.enable_parallel_replication = enabled;
        self
    }

    pub fn parallel_threads(mut self, threads: usize) -> Self {
        self.config.parallel_threads = threads;
        self
    }

    pub fn enable_compression(mut self, enabled: bool) -> Self {
        self.config.enable_compression = enabled;
        self
    }

    pub fn compression_threshold(mut self, threshold: usize) -> Self {
        self.config.compression_threshold = threshold;
        self
    }

    pub fn build(self) -> LogReplicator {
        LogReplicator::new(self.config)
    }
}

impl Default for LogReplicatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::raft_consensus::{RaftConfig, RaftNode, RaftState};
    use super::*;

    #[tokio::test]
    async fn test_log_replicator_creation() {
        let replicator = LogReplicatorBuilder::new()
            .replication_timeout(500)
            .batch_size(100)
            .enable_parallel_replication(true)
            .build();

        assert!(!replicator.is_running());
        assert_eq!(
            replicator.get_replication_status(),
            ReplicationStatus::NotStarted
        );
        assert_eq!(replicator.get_stats().total_replications, 0);
    }

    #[tokio::test]
    async fn test_replication_operations() {
        let mut replicator = LogReplicatorBuilder::new()
            .replication_timeout(500)
            .batch_size(10)
            .build();

        replicator.start().unwrap();

        let mut leader = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        leader.state = RaftState::Leader;
        leader.stats.current_term = 1;
        leader.stats.commit_index = 0;

        // 添加一些日志条目
        leader.append_log_entry(b"data1".to_vec()).unwrap();
        leader.append_log_entry(b"data2".to_vec()).unwrap();

        let mut cluster_nodes = HashMap::new();
        cluster_nodes.insert(1, leader.clone());
        cluster_nodes.insert(
            2,
            RaftNode::new(RaftConfig {
                node_id: 2,
                cluster_id: 1,
                ..Default::default()
            }),
        );
        cluster_nodes.insert(
            3,
            RaftNode::new(RaftConfig {
                node_id: 3,
                cluster_id: 1,
                ..Default::default()
            }),
        );

        let result = replicator
            .start_replication(&mut leader, &cluster_nodes)
            .await;
        assert!(result.is_ok());

        let replication_result = result.unwrap();
        assert!(replication_result.entries_replicated > 0);
        assert!(replication_result.replication_duration_ms > 0);

        let stats = replicator.get_stats();
        assert_eq!(stats.total_replications, 1);

        replicator.stop().unwrap();
    }

    #[tokio::test]
    async fn test_replication_request_handling() {
        let mut replicator = LogReplicatorBuilder::new().build();
        replicator.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        let request = ReplicationRequest {
            leader_id: 2,
            term: 1,
            prev_log_index: 0,
            prev_log_term: 0,
            entries: vec![],
            leader_commit: 0,
            timestamp: 1234567890,
        };

        let response = replicator
            .handle_replication_request(&mut node, request)
            .unwrap();
        assert!(response.success);
        assert_eq!(response.follower_id, 1);
        assert_eq!(response.term, 1);

        replicator.stop().unwrap();
    }

    #[tokio::test]
    async fn test_replication_response_handling() {
        let mut replicator = LogReplicatorBuilder::new().build();
        replicator.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        let response = ReplicationResponse {
            follower_id: 2,
            term: 1,
            success: true,
            match_index: 5,
            timestamp: 1234567890,
        };

        let result = replicator.handle_replication_response(&mut node, response);
        assert!(result.is_ok());

        replicator.stop().unwrap();
    }

    #[tokio::test]
    async fn test_replication_timeout() {
        let mut replicator = LogReplicatorBuilder::new().replication_timeout(100).build();
        replicator.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        node.state = RaftState::Leader;
        node.election_timeout = Some(Instant::now() - Duration::from_millis(200));

        let is_timeout = replicator.check_replication_timeout(&mut node).unwrap();
        assert!(is_timeout);

        let stats = replicator.get_stats();
        assert_eq!(stats.timeout_replications, 1);

        replicator.stop().unwrap();
    }

    #[tokio::test]
    async fn test_replication_state_reset() {
        let mut replicator = LogReplicatorBuilder::new().build();
        replicator.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        replicator.replication_status = ReplicationStatus::InProgress;

        let result = replicator.reset_replication_state(&mut node);
        assert!(result.is_ok());

        assert_eq!(
            replicator.get_replication_status(),
            ReplicationStatus::NotStarted
        );
        assert!(replicator.get_current_replication().is_none());

        replicator.stop().unwrap();
    }
}
