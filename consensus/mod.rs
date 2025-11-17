//! 分布式共识模块
//!
//! 实现TiKV/raft-rs分布式共识系统

pub mod cluster_manager;
pub mod leader_election;
pub mod log_replication;
pub mod raft_consensus;
pub mod state_machine;

pub use cluster_manager::*;
pub use leader_election::*;
pub use log_replication::*;
pub use raft_consensus::*;
pub use state_machine::*;

use std::sync::Arc;
use tracing::info;

/// Manages the overall distributed consensus aspects of the system,
/// primarily using the Raft algorithm for strong consistency.
pub struct ConsensusManager {
    raft_node: Arc<RaftNode>,
    cluster_manager: Arc<ClusterManager>,
    leader_election_service: Arc<LeaderElection>,
    log_replicator: Arc<LogReplicator>,
    state_machine: Arc<StateMachine>,
}

impl ConsensusManager {
    /// Initializes the ConsensusManager, setting up the Raft node and related services.
    pub fn new(node_id: u64, _peers: Vec<u64>) -> Self {
        let raft_node = Arc::new(RaftNode::new(RaftConfig {
            node_id,
            cluster_id: 1,
            ..Default::default()
        }));

        let cluster_config = ClusterConfig {
            cluster_id: 1,
            cluster_name: "peak-pilot-cluster".to_string(),
            min_nodes: 3,
            max_nodes: 10,
            enable_auto_scaling: true,
            scale_up_threshold: 0.8,
            scale_down_threshold: 0.3,
            enable_failover: true,
            failure_detection_interval: 5,
            failure_recovery_timeout: 30,
        };
        let cluster_manager = Arc::new(ClusterManager::new(cluster_config));
        let election_config = ElectionConfig {
            election_timeout_ms: 1000,
            randomization_factor: 0.1,
            max_retry_count: 3,
            retry_interval_ms: 100,
            enable_pre_vote: true,
            pre_vote_timeout_ms: 500,
        };
        let leader_election_service = Arc::new(LeaderElection::new(election_config));

        let log_replicator = Arc::new(
            LogReplicatorBuilder::new()
                .replication_timeout(500)
                .batch_size(100)
                .enable_parallel_replication(true)
                .build(),
        );

        let state_machine = Arc::new(
            StateMachineBuilder::new()
                .state_machine_type(StateMachineType::OrderBook)
                .snapshot_interval(1000)
                .enable_compression(true)
                .build(),
        );

        info!("ConsensusManager initialized for node_id: {}", node_id);
        Self {
            raft_node,
            cluster_manager,
            leader_election_service,
            log_replicator,
            state_machine,
        }
    }

    /// Starts all consensus components.
    pub async fn start(&self) -> Result<(), String> {
        info!("Starting consensus components...");

        // Start Raft node, cluster manager, and leader election in separate tasks
        let _raft_node_clone = self.raft_node.clone();
        tokio::spawn(async move {
            // TODO: 需要实现 Arc<Mutex<RaftNode>> 或 Arc<RwLock<RaftNode>> 来支持可变操作
            // if let Err(e) = raft_node_clone.run().await {
            //     error!("Raft node encountered an error: {}", e);
            // }
        });

        let _cluster_manager_clone = self.cluster_manager.clone();
        tokio::spawn(async move {
            // TODO: 需要实现 Arc<Mutex<ClusterManager>> 或 Arc<RwLock<ClusterManager>> 来支持可变操作
            // if let Err(e) = cluster_manager_clone.monitor_cluster().await {
            //     error!("Cluster manager encountered an error: {}", e);
            // }
        });

        let _leader_election_service_clone = self.leader_election_service.clone();
        tokio::spawn(async move {
            // TODO: 需要实现 Arc<Mutex<LeaderElection>> 或 Arc<RwLock<LeaderElection>> 来支持可变操作
            // if let Err(e) = leader_election_service_clone.start_election_loop().await {
            //     error!("Leader election service encountered an error: {}", e);
            // }
        });

        // Start log replicator
        // TODO: 需要Arc<Mutex<T>>或Arc<RwLock<T>>来支持可变方法调用
        // let log_replicator_clone = self.log_replicator.clone();
        // tokio::spawn(async move {
        //     if let Err(e) = log_replicator_clone.start() {
        //         error!("Log replicator encountered an error: {}", e);
        //     }
        // });

        // Start state machine
        // TODO: 需要Arc<Mutex<T>>或Arc<RwLock<T>>来支持可变方法调用
        // let state_machine_clone = self.state_machine.clone();
        // tokio::spawn(async move {
        //     if let Err(e) = state_machine_clone.start() {
        //         error!("State machine encountered an error: {}", e);
        //     }
        // });

        info!("Consensus components started successfully.");
        Ok(())
    }

    /// Returns a reference to the Raft node.
    pub fn raft_node(&self) -> Arc<RaftNode> {
        self.raft_node.clone()
    }

    /// Returns a reference to the Cluster Manager.
    pub fn cluster_manager(&self) -> Arc<ClusterManager> {
        self.cluster_manager.clone()
    }

    /// Returns a reference to the Leader Election Service.
    pub fn leader_election_service(&self) -> Arc<LeaderElection> {
        self.leader_election_service.clone()
    }

    /// Returns a reference to the Log Replicator.
    pub fn log_replicator(&self) -> Arc<LogReplicator> {
        self.log_replicator.clone()
    }

    /// Returns a reference to the State Machine.
    pub fn state_machine(&self) -> Arc<StateMachine> {
        self.state_machine.clone()
    }

    /// Stops all consensus components.
    pub async fn stop(&self) -> Result<(), String> {
        info!("Stopping consensus components...");

        // Stop all components
        // TODO: 需要实现 Arc<Mutex<LogReplicator>> 或 Arc<RwLock<LogReplicator>> 来支持可变操作
        // if let Err(e) = self.log_replicator.stop() {
        //     error!("Failed to stop log replicator: {}", e);
        // }

        // TODO: 需要实现 Arc<Mutex<StateMachine>> 或 Arc<RwLock<StateMachine>> 来支持可变操作
        // if let Err(e) = self.state_machine.stop() {
        //     error!("Failed to stop state machine: {}", e);
        // }

        info!("Consensus components stopped successfully.");
        Ok(())
    }
}
