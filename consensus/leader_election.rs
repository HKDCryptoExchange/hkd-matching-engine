//! 领导者选举
//!
//! 实现Raft领导者选举算法

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{info, warn};

use super::raft_consensus::{RaftNode, RaftState, RaftConfig};

/// 选举配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectionConfig {
    /// 选举超时时间（毫秒）
    pub election_timeout_ms: u64,
    /// 随机化因子
    pub randomization_factor: f64,
    /// 最大重试次数
    pub max_retry_count: u32,
    /// 重试间隔（毫秒）
    pub retry_interval_ms: u64,
    /// 是否启用预投票
    pub enable_pre_vote: bool,
    /// 预投票超时时间（毫秒）
    pub pre_vote_timeout_ms: u64,
}

impl Default for ElectionConfig {
    fn default() -> Self {
        Self {
            election_timeout_ms: 1000,
            randomization_factor: 0.5,
            max_retry_count: 3,
            retry_interval_ms: 100,
            enable_pre_vote: true,
            pre_vote_timeout_ms: 500,
        }
    }
}

/// 选举状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ElectionStatus {
    NotStarted,
    InProgress,
    Completed,
    Failed,
    Timeout,
}

/// 投票请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteRequest {
    pub candidate_id: u64,
    pub term: u64,
    pub last_log_index: u64,
    pub last_log_term: u64,
    pub timestamp: u64,
}

/// 投票响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteResponse {
    pub voter_id: u64,
    pub term: u64,
    pub granted: bool,
    pub timestamp: u64,
}

/// 选举结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectionResult {
    pub winner_id: u64,
    pub term: u64,
    pub votes_received: u32,
    pub total_votes: u32,
    pub election_duration_ms: u64,
    pub timestamp: u64,
}

/// 选举统计信息
#[derive(Debug, Clone, Default)]
pub struct ElectionStats {
    pub total_elections: u64,
    pub successful_elections: u64,
    pub failed_elections: u64,
    pub timeout_elections: u64,
    pub avg_election_duration_ms: u64,
    pub min_election_duration_ms: u64,
    pub max_election_duration_ms: u64,
    pub votes_granted: u64,
    pub votes_denied: u64,
}

/// 领导者选举器
pub struct LeaderElection {
    config: ElectionConfig,
    stats: ElectionStats,
    current_election: Option<ElectionResult>,
    election_status: ElectionStatus,
    is_running: bool,
}

impl LeaderElection {
    /// 创建新的领导者选举器
    pub fn new(config: ElectionConfig) -> Self {
        Self {
            config,
            stats: ElectionStats::default(),
            current_election: None,
            election_status: ElectionStatus::NotStarted,
            is_running: false,
        }
    }

    /// 启动选举器
    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Leader election is already running".to_string());
        }

        self.is_running = true;
        info!("领导者选举器已启动");
        Ok(())
    }

    /// 开始选举
    pub async fn start_election(
        &mut self,
        candidate_node: &mut RaftNode,
        cluster_nodes: &HashMap<u64, RaftNode>,
    ) -> Result<ElectionResult, String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        if self.election_status == ElectionStatus::InProgress {
            return Err("Election is already in progress".to_string());
        }

        let start_time = Instant::now();
        let candidate_id = candidate_node.config.node_id;
        let term = candidate_node.stats.current_term + 1;

        info!("开始选举: candidate={}, term={}", candidate_id, term);

        // 更新选举状态
        self.election_status = ElectionStatus::InProgress;
        self.stats.total_elections += 1;

        // 转换为候选人状态
        candidate_node.state = RaftState::Candidate;
        candidate_node.stats.current_term = term;
        candidate_node.stats.voted_for = Some(candidate_id);
        candidate_node.stats.votes_granted = 1; // 给自己投票

        // 准备投票请求
        let last_log_index = candidate_node.log_entries.len() as u64;
        let last_log_term = candidate_node
            .log_entries
            .last()
            .map(|e| e.term)
            .unwrap_or(0);

        let vote_request = VoteRequest {
            candidate_id,
            term,
            last_log_index,
            last_log_term,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        // 发送投票请求
        let mut votes_received = 1; // 自己的投票
        let mut votes_denied = 0;
        let total_nodes = cluster_nodes.len();

        for (node_id, node) in cluster_nodes {
            if *node_id == candidate_id {
                continue; // 跳过自己
            }

            // 发送投票请求
            match self.send_vote_request(node, &vote_request).await {
                Ok(response) => {
                    if response.granted {
                        votes_received += 1;
                        candidate_node.stats.votes_granted += 1;
                        info!(
                            "收到投票: voter={}, term={}",
                            response.voter_id, response.term
                        );
                    } else {
                        votes_denied += 1;
                        candidate_node.stats.votes_denied += 1;
                        info!(
                            "投票被拒绝: voter={}, term={}",
                            response.voter_id, response.term
                        );
                    }
                },
                Err(e) => {
                    warn!("发送投票请求失败: voter={}, error={}", node_id, e);
                    votes_denied += 1;
                },
            }
        }

        let election_duration = start_time.elapsed().as_millis() as u64;

        // 检查是否获得多数票
        let majority = (total_nodes / 2) + 1;
        let is_elected = votes_received >= majority;

        let result = ElectionResult {
            winner_id: if is_elected { candidate_id } else { 0 },
            term,
            votes_received: votes_received as u32,
            total_votes: total_nodes as u32,
            election_duration_ms: election_duration,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        // 更新统计信息
        if is_elected {
            self.stats.successful_elections += 1;
            candidate_node.state = RaftState::Leader;
            candidate_node.leader_id = Some(candidate_id);
            info!(
                "选举成功: winner={}, term={}, votes={}/{}",
                candidate_id, term, votes_received, total_nodes
            );
        } else {
            self.stats.failed_elections += 1;
            candidate_node.state = RaftState::Follower;
            candidate_node.stats.voted_for = None;
            info!(
                "选举失败: candidate={}, term={}, votes={}/{}",
                candidate_id, term, votes_received, total_nodes
            );
        }

        // 更新选举持续时间统计
        if self.stats.min_election_duration_ms == 0
            || election_duration < self.stats.min_election_duration_ms
        {
            self.stats.min_election_duration_ms = election_duration;
        }
        if election_duration > self.stats.max_election_duration_ms {
            self.stats.max_election_duration_ms = election_duration;
        }

        self.stats.avg_election_duration_ms = (self.stats.avg_election_duration_ms
            * (self.stats.total_elections - 1)
            + election_duration)
            / self.stats.total_elections;

        self.current_election = Some(result.clone());
        self.election_status = ElectionStatus::Completed;

        Ok(result)
    }

    /// 发送投票请求
    async fn send_vote_request(
        &self,
        node: &RaftNode,
        request: &VoteRequest,
    ) -> Result<VoteResponse, String> {
        // 这里应该实现实际的网络通信
        // 为了演示，我们模拟投票请求处理

        // 模拟网络延迟
        tokio::time::sleep(Duration::from_millis(10)).await;

        // 模拟投票决策逻辑
        let granted = self.simulate_vote_decision(node, request);

        Ok(VoteResponse {
            voter_id: node.config.node_id,
            term: request.term,
            granted,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }

    /// 模拟投票决策
    fn simulate_vote_decision(&self, node: &RaftNode, request: &VoteRequest) -> bool {
        // 检查任期
        if request.term < node.stats.current_term {
            return false;
        }

        // 检查是否已经投票
        if let Some(voted_for) = node.stats.voted_for {
            if voted_for != request.candidate_id {
                return false;
            }
        }

        // 检查日志完整性
        let last_entry = node.log_entries.last();
        if let Some(entry) = last_entry {
            if entry.term > request.last_log_term
                || (entry.term == request.last_log_term && entry.index > request.last_log_index)
            {
                return false;
            }
        }

        // 授予投票
        true
    }

    /// 处理投票请求
    pub fn handle_vote_request(
        &mut self,
        node: &mut RaftNode,
        request: VoteRequest,
    ) -> Result<VoteResponse, String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        let granted = self.simulate_vote_decision(node, &request);

        if granted {
            node.stats.current_term = request.term;
            node.stats.voted_for = Some(request.candidate_id);
            self.stats.votes_granted += 1;
        } else {
            self.stats.votes_denied += 1;
        }

        Ok(VoteResponse {
            voter_id: node.config.node_id,
            term: request.term,
            granted,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }

    /// 处理投票响应
    pub fn handle_vote_response(
        &mut self,
        node: &mut RaftNode,
        response: VoteResponse,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        if response.term != node.stats.current_term {
            return Ok(());
        }

        if response.granted {
            node.stats.votes_granted += 1;
            info!(
                "收到投票: voter={}, term={}",
                response.voter_id, response.term
            );
        } else {
            node.stats.votes_denied += 1;
            info!(
                "投票被拒绝: voter={}, term={}",
                response.voter_id, response.term
            );
        }

        Ok(())
    }

    /// 检查选举超时
    pub fn check_election_timeout(&mut self, node: &mut RaftNode) -> Result<bool, String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        if node.state != RaftState::Candidate {
            return Ok(false);
        }

        // 检查是否超时
        if let Some(election_timeout) = node.election_timeout {
            if Instant::now() > election_timeout {
                self.stats.timeout_elections += 1;
                node.state = RaftState::Follower;
                node.stats.voted_for = None;
                self.election_status = ElectionStatus::Timeout;
                info!("选举超时: node={}", node.config.node_id);
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// 重置选举状态
    pub fn reset_election_state(&mut self, node: &mut RaftNode) -> Result<(), String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        node.state = RaftState::Follower;
        node.stats.voted_for = None;
        node.stats.votes_granted = 0;
        node.stats.votes_denied = 0;
        self.election_status = ElectionStatus::NotStarted;
        self.current_election = None;

        info!("重置选举状态: node={}", node.config.node_id);
        Ok(())
    }

    /// 获取当前选举结果
    pub fn get_current_election(&self) -> Option<ElectionResult> {
        self.current_election.clone()
    }

    /// 获取选举状态
    pub fn get_election_status(&self) -> ElectionStatus {
        self.election_status.clone()
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> ElectionStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止选举器
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Leader election is not running".to_string());
        }

        self.is_running = false;
        self.election_status = ElectionStatus::NotStarted;
        self.current_election = None;
        info!("领导者选举器已停止");
        Ok(())
    }
}

/// 领导者选举器构建器
pub struct LeaderElectionBuilder {
    config: ElectionConfig,
}

impl LeaderElectionBuilder {
    pub fn new() -> Self {
        Self {
            config: ElectionConfig::default(),
        }
    }

    pub fn election_timeout(mut self, timeout_ms: u64) -> Self {
        self.config.election_timeout_ms = timeout_ms;
        self
    }

    pub fn randomization_factor(mut self, factor: f64) -> Self {
        self.config.randomization_factor = factor;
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

    pub fn enable_pre_vote(mut self, enabled: bool) -> Self {
        self.config.enable_pre_vote = enabled;
        self
    }

    pub fn pre_vote_timeout(mut self, timeout_ms: u64) -> Self {
        self.config.pre_vote_timeout_ms = timeout_ms;
        self
    }

    pub fn build(self) -> LeaderElection {
        LeaderElection::new(self.config)
    }
}

impl Default for LeaderElectionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::raft_consensus::RaftNode;
    use super::*;

    #[tokio::test]
    async fn test_leader_election_creation() {
        let election = LeaderElectionBuilder::new()
            .election_timeout(1000)
            .randomization_factor(0.5)
            .enable_pre_vote(true)
            .build();

        assert!(!election.is_running());
        assert_eq!(election.get_election_status(), ElectionStatus::NotStarted);
        assert_eq!(election.get_stats().total_elections, 0);
    }

    #[tokio::test]
    async fn test_election_operations() {
        let mut election = LeaderElectionBuilder::new().election_timeout(1000).build();

        election.start().unwrap();

        let mut candidate = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        let mut cluster_nodes = HashMap::new();
        cluster_nodes.insert(1, candidate.clone());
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

        let result = election
            .start_election(&mut candidate, &cluster_nodes)
            .await;
        assert!(result.is_ok());

        let election_result = result.unwrap();
        assert!(election_result.votes_received > 0);
        assert!(election_result.election_duration_ms > 0);

        let stats = election.get_stats();
        assert_eq!(stats.total_elections, 1);

        election.stop().unwrap();
    }

    #[tokio::test]
    async fn test_vote_request_handling() {
        let mut election = LeaderElectionBuilder::new().build();
        election.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        let request = VoteRequest {
            candidate_id: 2,
            term: 1,
            last_log_index: 0,
            last_log_term: 0,
            timestamp: 1234567890,
        };

        let response = election.handle_vote_request(&mut node, request).unwrap();
        assert!(response.granted);
        assert_eq!(response.voter_id, 1);
        assert_eq!(response.term, 1);

        election.stop().unwrap();
    }

    #[tokio::test]
    async fn test_vote_response_handling() {
        let mut election = LeaderElectionBuilder::new().build();
        election.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        let response = VoteResponse {
            voter_id: 2,
            term: 1,
            granted: true,
            timestamp: 1234567890,
        };

        let result = election.handle_vote_response(&mut node, response);
        assert!(result.is_ok());

        let stats = election.get_stats();
        assert_eq!(stats.votes_granted, 1);

        election.stop().unwrap();
    }

    #[tokio::test]
    async fn test_election_timeout() {
        let mut election = LeaderElectionBuilder::new().election_timeout(100).build();
        election.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        node.state = RaftState::Candidate;
        node.election_timeout = Some(Instant::now() - Duration::from_millis(200));

        let is_timeout = election.check_election_timeout(&mut node).unwrap();
        assert!(is_timeout);
        assert_eq!(node.state, RaftState::Follower);

        let stats = election.get_stats();
        assert_eq!(stats.timeout_elections, 1);

        election.stop().unwrap();
    }

    #[tokio::test]
    async fn test_election_state_reset() {
        let mut election = LeaderElectionBuilder::new().build();
        election.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        node.state = RaftState::Candidate;
        node.stats.voted_for = Some(2);
        node.stats.votes_granted = 1;

        let result = election.reset_election_state(&mut node);
        assert!(result.is_ok());

        assert_eq!(node.state, RaftState::Follower);
        assert_eq!(node.stats.voted_for, None);
        assert_eq!(node.stats.votes_granted, 0);

        election.stop().unwrap();
    }
}
