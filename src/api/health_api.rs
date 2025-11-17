//! 健康检查API接口
//! 
//! 提供系统健康检查的API接口

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::{Duration, Instant};

/// 健康检查API管理器
pub struct HealthApi {
    health_status: Arc<RwLock<HealthStatus>>,
}

impl HealthApi {
    /// 创建健康检查API
    pub fn new() -> Self {
        Self {
            health_status: Arc::new(RwLock::new(HealthStatus::new())),
        }
    }
    
    /// 检查系统健康状态
    pub async fn check_health(&self) -> HealthStatus {
        let mut status = self.health_status.write().await;
        status.update();
        status.clone()
    }
    
    /// 更新健康状态
    pub async fn update_health(&self, component: Component, status: ComponentStatus) {
        let mut health = self.health_status.write().await;
        health.update_component(component, status);
    }
}

/// 组件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Component {
    OrderBook,
    MatchingEngine,
    MemoryManager,
    NetworkManager,
    StorageManager,
    ConsensusManager,
}

/// 组件状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComponentStatus {
    Healthy,
    Warning,
    Error,
    Unknown,
}

/// 健康状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub overall_status: ComponentStatus,
    pub timestamp: u64,
    pub uptime: Duration,
    pub components: std::collections::HashMap<Component, ComponentStatus>,
    pub last_check: Instant,
}

impl HealthStatus {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            overall_status: ComponentStatus::Healthy,
            timestamp: chrono::Utc::now().timestamp() as u64,
            uptime: Duration::ZERO,
            components: std::collections::HashMap::new(),
            last_check: now,
        }
    }
    
    pub fn update(&mut self) {
        self.timestamp = chrono::Utc::now().timestamp() as u64;
        self.uptime = self.last_check.elapsed();
        self.last_check = Instant::now();
        
        // 计算整体状态
        if self.components.values().any(|&status| status == ComponentStatus::Error) {
            self.overall_status = ComponentStatus::Error;
        } else if self.components.values().any(|&status| status == ComponentStatus::Warning) {
            self.overall_status = ComponentStatus::Warning;
        } else if self.components.values().any(|&status| status == ComponentStatus::Unknown) {
            self.overall_status = ComponentStatus::Unknown;
        } else {
            self.overall_status = ComponentStatus::Healthy;
        }
    }
    
    pub fn update_component(&mut self, component: Component, status: ComponentStatus) {
        self.components.insert(component, status);
        self.update();
    }
}
