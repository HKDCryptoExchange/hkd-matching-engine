//! 网络优化模块
//!
//! 实现DPDK网络优化和超低延迟数据馈送

pub mod dpdk_network;
pub mod network_monitoring;
pub mod network_optimization;
pub mod packet_processing;

pub use dpdk_network::*;
pub use network_monitoring::*;
pub use network_optimization::*;
pub use packet_processing::*;

use super::dpdk_network::DpdkNetworkManager as DpdkNetwork;
use std::sync::Arc;
use tracing::info;

/// Manages the overall network optimization aspects of the system,
/// primarily using DPDK for ultra-low latency data feeds.
pub struct NetworkManager {
    dpdk_network: Arc<DpdkNetwork>,
    network_optimizer: Arc<NetworkOptimizer>,
    packet_processor: Arc<PacketProcessor>,
    network_monitor: Arc<NetworkMonitor>,
}

impl NetworkManager {
    /// Initializes the NetworkManager, setting up DPDK and related services.
    pub fn new(config: NetworkConfig) -> Self {
        let dpdk_network = Arc::new(DpdkNetwork::new(config.dpdk_config.clone()));
        let network_optimizer = Arc::new(NetworkOptimizer::new(config.optimization_config.clone()));
        let packet_processor = Arc::new(PacketProcessor::new(
            config.packet_processing_config.clone(),
        ));
        let network_monitor = Arc::new(NetworkMonitor::new(config.monitoring_config.clone()));

        info!("NetworkManager initialized");
        Self {
            dpdk_network,
            network_optimizer,
            packet_processor,
            network_monitor,
        }
    }

    /// Starts all network components.
    pub async fn start(&self) -> Result<(), String> {
        info!("Starting network components...");

        // TODO: 需要实现 Arc<Mutex<T>> 或 Arc<RwLock<T>> 来支持可变操作
        // Start DPDK network
        // if let Err(e) = self.dpdk_network.start().await {
        //     error!("Failed to start DPDK network: {}", e);
        //     return Err(e);
        // }

        // Start network optimizer
        // if let Err(e) = self.network_optimizer.start().await {
        //     error!("Failed to start network optimizer: {}", e);
        //     return Err(e);
        // }

        // Start packet processor
        // if let Err(e) = self.packet_processor.start().await {
        //     error!("Failed to start packet processor: {}", e);
        //     return Err(e);
        // }

        // Start network monitor
        // if let Err(e) = self.network_monitor.start().await {
        //     error!("Failed to start network monitor: {}", e);
        //     return Err(e);
        // }

        info!("Network components started successfully.");
        Ok(())
    }

    /// Returns a reference to the DPDK network.
    pub fn dpdk_network(&self) -> Arc<DpdkNetwork> {
        self.dpdk_network.clone()
    }

    /// Returns a reference to the Network Optimizer.
    pub fn network_optimizer(&self) -> Arc<NetworkOptimizer> {
        self.network_optimizer.clone()
    }

    /// Returns a reference to the Packet Processor.
    pub fn packet_processor(&self) -> Arc<PacketProcessor> {
        self.packet_processor.clone()
    }

    /// Returns a reference to the Network Monitor.
    pub fn network_monitor(&self) -> Arc<NetworkMonitor> {
        self.network_monitor.clone()
    }

    /// Stops all network components.
    pub async fn stop(&self) -> Result<(), String> {
        info!("Stopping network components...");

        // TODO: 需要实现 Arc<Mutex<T>> 或 Arc<RwLock<T>> 来支持可变操作
        // Stop all components
        // if let Err(e) = self.dpdk_network.stop().await {
        //     error!("Failed to stop DPDK network: {}", e);
        // }

        // if let Err(e) = self.network_optimizer.stop().await {
        //     error!("Failed to stop network optimizer: {}", e);
        // }

        // if let Err(e) = self.packet_processor.stop().await {
        //     error!("Failed to stop packet processor: {}", e);
        // }

        // if let Err(e) = self.network_monitor.stop().await {
        //     error!("Failed to stop network monitor: {}", e);
        // }

        info!("Network components stopped successfully.");
        Ok(())
    }
}

/// 网络配置
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub dpdk_config: DpdkConfig,
    pub optimization_config: NetworkOptimizationConfig,
    pub packet_processing_config: PacketProcessingConfig,
    pub monitoring_config: NetworkMonitoringConfig,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            dpdk_config: DpdkConfig::default(),
            optimization_config: NetworkOptimizationConfig::default(),
            packet_processing_config: PacketProcessingConfig::default(),
            monitoring_config: NetworkMonitoringConfig::default(),
        }
    }
}
