//! Raft共识实现
//!
//! 基于TiKV/raft-rs的分布式共识系统

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{debug, info};

/// Raft配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaftConfig {
    /// 节点ID
    pub node_id: u64,
    /// 集群ID
    pub cluster_id: u64,
    /// 心跳间隔（毫秒）
    pub heartbeat_interval_ms: u64,
    /// 选举超时时间（毫秒）
    pub election_timeout_ms: u64,
    /// 日志复制超时时间（毫秒）
    pub log_replication_timeout_ms: u64,
    /// 快照间隔（日志条目数）
    pub snapshot_interval: u64,
    /// 最大日志条目大小（字节）
    pub max_log_entry_size: usize,
    /// 是否启用预投票
    pub enable_pre_vote: bool,
    /// 是否启用检查点
    pub enable_checkpoint: bool,
    /// 检查点间隔（秒）
    pub checkpoint_interval_seconds: u64,
}

impl Default for RaftConfig {
    fn default() -> Self {
        Self {
            node_id: 1,
            cluster_id: 1,
            heartbeat_interval_ms: 100,
            election_timeout_ms: 1000,
            log_replication_timeout_ms: 500,
            snapshot_interval: 10000,
            max_log_entry_size: 1024 * 1024, // 1MB
            enable_pre_vote: true,
            enable_checkpoint: true,
            checkpoint_interval_seconds: 300,
        }
    }
}

/// Raft状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RaftState {
    Follower,
    Candidate,
    Leader,
    PreCandidate,
}

/// 日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub index: u64,
    pub term: u64,
    pub data: Vec<u8>,
    pub timestamp: u64,
}

/// 快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub last_included_index: u64,
    pub last_included_term: u64,
    pub data: Vec<u8>,
    pub timestamp: u64,
}

/// 集群成员
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterMember {
    pub node_id: u64,
    pub address: String,
    pub port: u16,
    pub is_active: bool,
    pub last_heartbeat: Option<u64>,
}

/// Raft统计信息
#[derive(Debug, Clone, Default)]
pub struct RaftStats {
    pub current_term: u64,
    pub voted_for: Option<u64>,
    pub commit_index: u64,
    pub last_applied: u64,
    pub log_entries_count: u64,
    pub snapshots_count: u64,
    pub heartbeats_sent: u64,
    pub heartbeats_received: u64,
    pub votes_granted: u64,
    pub votes_denied: u64,
    pub leader_changes: u64,
    pub avg_heartbeat_latency_ms: u64,
    pub min_heartbeat_latency_ms: u64,
    pub max_heartbeat_latency_ms: u64,
}

/// Raft共识节点
#[derive(Clone)]
pub struct RaftNode {
    pub config: RaftConfig,
    pub stats: RaftStats,
    pub state: RaftState,
    pub cluster_members: HashMap<u64, ClusterMember>,
    pub log_entries: Vec<LogEntry>,
    pub snapshots: Vec<Snapshot>,
    pub is_running: bool,
    pub leader_id: Option<u64>,
    pub last_heartbeat_time: Option<Instant>,
    pub election_timeout: Option<Instant>,
}

impl RaftNode {
    /// 创建新的Raft节点
    pub fn new(config: RaftConfig) -> Self {
        Self {
            config,
            stats: RaftStats::default(),
            state: RaftState::Follower,
            cluster_members: HashMap::new(),
            log_entries: Vec::new(),
            snapshots: Vec::new(),
            is_running: false,
            leader_id: None,
            last_heartbeat_time: None,
            election_timeout: None,
        }
    }

    /// 启动Raft节点
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Raft node is already running".to_string());
        }

        info!(
            "启动Raft节点: {} (集群: {})",
            self.config.node_id, self.config.cluster_id
        );

        // 初始化集群成员
        self.initialize_cluster_members().await?;

        // 启动心跳循环
        self.start_heartbeat_loop().await?;

        // 启动选举超时循环
        self.start_election_timeout_loop().await?;

        // 启动日志复制循环
        self.start_log_replication_loop().await?;

        self.is_running = true;
        info!("Raft节点已启动");
        Ok(())
    }

    /// 初始化集群成员
    async fn initialize_cluster_members(&mut self) -> Result<(), String> {
        // 这里应该从配置或服务发现中获取集群成员信息
        // 为了演示，我们添加一些模拟成员
        let members = vec![
            ClusterMember {
                node_id: 1,
                address: "127.0.0.1".to_string(),
                port: 8080,
                is_active: true,
                last_heartbeat: None,
            },
            ClusterMember {
                node_id: 2,
                address: "127.0.0.1".to_string(),
                port: 8081,
                is_active: true,
                last_heartbeat: None,
            },
            ClusterMember {
                node_id: 3,
                address: "127.0.0.1".to_string(),
                port: 8082,
                is_active: true,
                last_heartbeat: None,
            },
        ];

        for member in members {
            self.cluster_members.insert(member.node_id, member);
        }

        info!("初始化了 {} 个集群成员", self.cluster_members.len());
        Ok(())
    }

    /// 启动心跳循环
    async fn start_heartbeat_loop(&mut self) -> Result<(), String> {
        let config = self.config.clone();
        let node_id = self.config.node_id;

        tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_millis(config.heartbeat_interval_ms));

            loop {
                interval.tick().await;

                // 这里应该实现实际的心跳发送逻辑
                // 为了演示，我们模拟心跳发送
                debug!("发送心跳 (节点: {})", node_id);
            }
        });

        Ok(())
    }

    /// 启动选举超时循环
    async fn start_election_timeout_loop(&mut self) -> Result<(), String> {
        let config = self.config.clone();
        let node_id = self.config.node_id;

        tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_millis(config.election_timeout_ms));

            loop {
                interval.tick().await;

                // 这里应该实现实际的选举超时逻辑
                // 为了演示，我们模拟选举超时
                debug!("选举超时 (节点: {})", node_id);
            }
        });

        Ok(())
    }

    /// 启动日志复制循环
    async fn start_log_replication_loop(&mut self) -> Result<(), String> {
        let config = self.config.clone();
        let node_id = self.config.node_id;

        tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_millis(config.log_replication_timeout_ms));

            loop {
                interval.tick().await;

                // 这里应该实现实际的日志复制逻辑
                // 为了演示，我们模拟日志复制
                debug!("日志复制 (节点: {})", node_id);
            }
        });

        Ok(())
    }

    /// 添加日志条目
    pub fn append_log_entry(&mut self, data: Vec<u8>) -> Result<u64, String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if data.len() > self.config.max_log_entry_size {
            return Err(format!(
                "Log entry size {} exceeds maximum {}",
                data.len(),
                self.config.max_log_entry_size
            ));
        }

        let index = self.log_entries.len() as u64 + 1;
        let term = self.stats.current_term;
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let log_entry = LogEntry {
            index,
            term,
            data,
            timestamp,
        };

        self.log_entries.push(log_entry);
        self.stats.log_entries_count += 1;

        info!("添加日志条目: index={}, term={}", index, term);
        Ok(index)
    }

    /// 获取日志条目
    pub fn get_log_entry(&self, index: u64) -> Option<LogEntry> {
        if index == 0 || index > self.log_entries.len() as u64 {
            return None;
        }

        self.log_entries.get((index - 1) as usize).cloned()
    }

    /// 获取日志条目范围
    pub fn get_log_entries(&self, start_index: u64, end_index: u64) -> Vec<LogEntry> {
        let start = (start_index - 1) as usize;
        let end = (end_index - 1) as usize;

        if start >= self.log_entries.len() || end >= self.log_entries.len() || start > end {
            return Vec::new();
        }

        self.log_entries[start..=end].to_vec()
    }

    /// 创建快照
    pub fn create_snapshot(&mut self) -> Result<Snapshot, String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if self.log_entries.is_empty() {
            return Err("No log entries to snapshot".to_string());
        }

        let last_entry = self.log_entries.last().unwrap();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的快照创建逻辑
        // 为了演示，我们创建一个简单的快照
        let snapshot = Snapshot {
            last_included_index: last_entry.index,
            last_included_term: last_entry.term,
            data: b"snapshot_data".to_vec(),
            timestamp,
        };

        self.snapshots.push(snapshot.clone());
        self.stats.snapshots_count += 1;

        info!(
            "创建快照: last_index={}, last_term={}",
            snapshot.last_included_index, snapshot.last_included_term
        );
        Ok(snapshot)
    }

    /// 获取快照
    pub fn get_snapshot(&self, index: u64) -> Option<Snapshot> {
        self.snapshots
            .iter()
            .find(|s| s.last_included_index == index)
            .cloned()
    }

    /// 获取最新快照
    pub fn get_latest_snapshot(&self) -> Option<Snapshot> {
        self.snapshots.last().cloned()
    }

    /// 处理心跳
    pub fn handle_heartbeat(&mut self, leader_id: u64, term: u64) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if term > self.stats.current_term {
            self.stats.current_term = term;
            self.stats.voted_for = None;
        }

        if term >= self.stats.current_term {
            self.leader_id = Some(leader_id);
            self.last_heartbeat_time = Some(Instant::now());
            self.stats.heartbeats_received += 1;

            // 重置选举超时
            self.election_timeout =
                Some(Instant::now() + Duration::from_millis(self.config.election_timeout_ms));

            info!("收到心跳: leader={}, term={}", leader_id, term);
        }

        Ok(())
    }

    /// 处理投票请求
    pub fn handle_vote_request(
        &mut self,
        candidate_id: u64,
        term: u64,
        last_log_index: u64,
        last_log_term: u64,
    ) -> Result<bool, String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        // 检查任期
        if term < self.stats.current_term {
            return Ok(false);
        }

        // 检查是否已经投票
        if let Some(voted_for) = self.stats.voted_for {
            if voted_for != candidate_id {
                self.stats.votes_denied += 1;
                return Ok(false);
            }
        }

        // 检查日志完整性
        let last_entry = self.log_entries.last();
        if let Some(entry) = last_entry {
            if entry.term > last_log_term
                || (entry.term == last_log_term && entry.index > last_log_index)
            {
                self.stats.votes_denied += 1;
                return Ok(false);
            }
        }

        // 授予投票
        self.stats.current_term = term;
        self.stats.voted_for = Some(candidate_id);
        self.stats.votes_granted += 1;

        info!("授予投票: candidate={}, term={}", candidate_id, term);
        Ok(true)
    }

    /// 处理投票响应
    pub fn handle_vote_response(
        &mut self,
        voter_id: u64,
        term: u64,
        granted: bool,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if term != self.stats.current_term {
            return Ok(());
        }

        if granted {
            self.stats.votes_granted += 1;
            info!("收到投票: voter={}, term={}", voter_id, term);
        } else {
            self.stats.votes_denied += 1;
            info!("投票被拒绝: voter={}, term={}", voter_id, term);
        }

        Ok(())
    }

    /// 处理日志复制请求
    pub fn handle_log_replication_request(
        &mut self,
        leader_id: u64,
        term: u64,
        prev_log_index: u64,
        prev_log_term: u64,
        entries: Vec<LogEntry>,
    ) -> Result<bool, String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        // 检查任期
        if term < self.stats.current_term {
            return Ok(false);
        }

        // 检查前一个日志条目
        if prev_log_index > 0 {
            if let Some(entry) = self.get_log_entry(prev_log_index) {
                if entry.term != prev_log_term {
                    return Ok(false);
                }
            } else {
                return Ok(false);
            }
        }

        // 添加新的日志条目
        for entry in &entries {
            if entry.index <= self.log_entries.len() as u64 {
                // 替换现有条目
                if let Some(existing_entry) = self.log_entries.get_mut((entry.index - 1) as usize) {
                    if existing_entry.term != entry.term {
                        // 删除冲突的条目
                        self.log_entries.truncate((entry.index - 1) as usize);
                    }
                }
            }

            if entry.index == self.log_entries.len() as u64 + 1 {
                self.log_entries.push(entry.clone());
                self.stats.log_entries_count += 1;
            }
        }

        info!(
            "处理日志复制请求: leader={}, term={}, entries={}",
            leader_id,
            term,
            entries.len()
        );
        Ok(true)
    }

    /// 处理日志复制响应
    pub fn handle_log_replication_response(
        &mut self,
        follower_id: u64,
        term: u64,
        success: bool,
        match_index: u64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if term != self.stats.current_term {
            return Ok(());
        }

        if success {
            // 更新匹配索引
            if match_index > self.stats.commit_index {
                self.stats.commit_index = match_index;
            }
            info!(
                "日志复制成功: follower={}, match_index={}",
                follower_id, match_index
            );
        } else {
            info!("日志复制失败: follower={}", follower_id);
        }

        Ok(())
    }

    /// 开始选举
    pub fn start_election(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if self.state != RaftState::Follower {
            return Err("Only followers can start elections".to_string());
        }

        // 转换为候选人状态
        self.state = RaftState::Candidate;
        self.stats.current_term += 1;
        self.stats.voted_for = Some(self.config.node_id);
        self.stats.votes_granted = 1; // 给自己投票

        info!("开始选举: term={}", self.stats.current_term);

        // 这里应该实现实际的选举逻辑
        // 向其他节点发送投票请求

        Ok(())
    }

    /// 成为领导者
    pub fn become_leader(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        if self.state != RaftState::Candidate {
            return Err("Only candidates can become leaders".to_string());
        }

        self.state = RaftState::Leader;
        self.leader_id = Some(self.config.node_id);
        self.stats.leader_changes += 1;

        info!("成为领导者: term={}", self.stats.current_term);

        // 这里应该实现实际的领导者逻辑
        // 开始向其他节点发送心跳

        Ok(())
    }

    /// 成为跟随者
    pub fn become_follower(&mut self, term: u64, leader_id: Option<u64>) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        self.state = RaftState::Follower;
        self.stats.current_term = term;
        self.stats.voted_for = None;
        self.leader_id = leader_id;

        info!("成为跟随者: term={}, leader={:?}", term, leader_id);

        Ok(())
    }

    /// 获取当前状态
    pub fn get_state(&self) -> RaftState {
        self.state.clone()
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> RaftStats {
        self.stats.clone()
    }

    /// 获取集群成员
    pub fn get_cluster_members(&self) -> Vec<ClusterMember> {
        self.cluster_members.values().cloned().collect()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止Raft节点
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Raft node is not running".to_string());
        }

        self.is_running = false;
        info!("Raft节点已停止");
        Ok(())
    }
}

/// Raft节点构建器
pub struct RaftNodeBuilder {
    config: RaftConfig,
}

impl RaftNodeBuilder {
    pub fn new() -> Self {
        Self {
            config: RaftConfig::default(),
        }
    }

    pub fn node_id(mut self, node_id: u64) -> Self {
        self.config.node_id = node_id;
        self
    }

    pub fn cluster_id(mut self, cluster_id: u64) -> Self {
        self.config.cluster_id = cluster_id;
        self
    }

    pub fn heartbeat_interval(mut self, interval_ms: u64) -> Self {
        self.config.heartbeat_interval_ms = interval_ms;
        self
    }

    pub fn election_timeout(mut self, timeout_ms: u64) -> Self {
        self.config.election_timeout_ms = timeout_ms;
        self
    }

    pub fn log_replication_timeout(mut self, timeout_ms: u64) -> Self {
        self.config.log_replication_timeout_ms = timeout_ms;
        self
    }

    pub fn snapshot_interval(mut self, interval: u64) -> Self {
        self.config.snapshot_interval = interval;
        self
    }

    pub fn max_log_entry_size(mut self, size: usize) -> Self {
        self.config.max_log_entry_size = size;
        self
    }

    pub fn enable_pre_vote(mut self, enabled: bool) -> Self {
        self.config.enable_pre_vote = enabled;
        self
    }

    pub fn enable_checkpoint(mut self, enabled: bool) -> Self {
        self.config.enable_checkpoint = enabled;
        self
    }

    pub fn checkpoint_interval(mut self, interval: u64) -> Self {
        self.config.checkpoint_interval_seconds = interval;
        self
    }

    pub fn build(self) -> RaftNode {
        RaftNode::new(self.config)
    }
}

impl Default for RaftNodeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_raft_node_creation() {
        let node = RaftNodeBuilder::new()
            .node_id(1)
            .cluster_id(1)
            .heartbeat_interval(100)
            .election_timeout(1000)
            .build();

        assert!(!node.is_running());
        assert_eq!(node.get_state(), RaftState::Follower);
        assert_eq!(node.get_stats().current_term, 0);
    }

    #[tokio::test]
    async fn test_raft_node_startup() {
        let mut node = RaftNodeBuilder::new().node_id(1).cluster_id(1).build();

        let result = node.start().await;
        assert!(result.is_ok());
        assert!(node.is_running());

        let members = node.get_cluster_members();
        assert!(!members.is_empty());

        node.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_log_operations() {
        let mut node = RaftNodeBuilder::new().build();
        node.start().await.unwrap();

        // 添加日志条目
        let data = b"test_data".to_vec();
        let index = node.append_log_entry(data).unwrap();
        assert_eq!(index, 1);

        // 获取日志条目
        let entry = node.get_log_entry(index).unwrap();
        assert_eq!(entry.index, index);
        assert_eq!(entry.data, b"test_data");

        // 获取日志条目范围
        let entries = node.get_log_entries(1, 1);
        assert_eq!(entries.len(), 1);

        node.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_snapshot_operations() {
        let mut node = RaftNodeBuilder::new().build();
        node.start().await.unwrap();

        // 添加一些日志条目
        node.append_log_entry(b"data1".to_vec()).unwrap();
        node.append_log_entry(b"data2".to_vec()).unwrap();

        // 创建快照
        let snapshot = node.create_snapshot().unwrap();
        assert_eq!(snapshot.last_included_index, 2);

        // 获取快照
        let retrieved_snapshot = node.get_snapshot(snapshot.last_included_index).unwrap();
        assert_eq!(
            retrieved_snapshot.last_included_index,
            snapshot.last_included_index
        );

        // 获取最新快照
        let latest_snapshot = node.get_latest_snapshot().unwrap();
        assert_eq!(latest_snapshot.last_included_index, 2);

        node.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_heartbeat_handling() {
        let mut node = RaftNodeBuilder::new().build();
        node.start().await.unwrap();

        // 处理心跳
        let result = node.handle_heartbeat(2, 1);
        assert!(result.is_ok());

        let stats = node.get_stats();
        assert_eq!(stats.current_term, 1);
        assert_eq!(stats.heartbeats_received, 1);

        node.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_vote_handling() {
        let mut node = RaftNodeBuilder::new().build();
        node.start().await.unwrap();

        // 处理投票请求
        let granted = node.handle_vote_request(2, 1, 0, 0).unwrap();
        assert!(granted);

        let stats = node.get_stats();
        assert_eq!(stats.current_term, 1);
        assert_eq!(stats.voted_for, Some(2));
        assert_eq!(stats.votes_granted, 1);

        node.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_election() {
        let mut node = RaftNodeBuilder::new().build();
        node.start().await.unwrap();

        // 开始选举
        let result = node.start_election();
        assert!(result.is_ok());

        let stats = node.get_stats();
        assert_eq!(stats.current_term, 1);
        assert_eq!(stats.voted_for, Some(1));
        assert_eq!(stats.votes_granted, 1);

        node.stop().await.unwrap();
    }
}
