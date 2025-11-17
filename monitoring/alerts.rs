//! 告警系统
//!
//! 实现系统告警和通知机制

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

/// 告警类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertType {
    Performance,
    Error,
    Warning,
    Info,
    Custom(String),
}

/// 告警严重程度
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

/// 告警状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertStatus {
    Active,
    Acknowledged,
    Resolved,
    Suppressed,
}

/// 告警
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub title: String,
    pub message: String,
    pub timestamp: u64,
    pub source: String,
    pub metadata: HashMap<String, String>,
}

/// 告警规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub condition: String,
    pub severity: AlertSeverity,
    pub enabled: bool,
    pub cooldown_seconds: u64,
}

/// 告警管理器
pub struct AlertManager {
    alerts: HashMap<String, Alert>,
    rules: Vec<AlertRule>,
    is_running: bool,
}

impl AlertManager {
    pub fn new() -> Self {
        Self {
            alerts: HashMap::new(),
            rules: Vec::new(),
            is_running: false,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Alert manager is already running".to_string());
        }

        self.is_running = true;
        info!("告警管理器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Alert manager is not running".to_string());
        }

        self.is_running = false;
        info!("告警管理器已停止");
        Ok(())
    }

    pub fn create_alert(&mut self, alert: Alert) -> Result<(), String> {
        if !self.is_running {
            return Err("Alert manager is not running".to_string());
        }

        self.alerts.insert(alert.id.clone(), alert.clone());
        info!(
            "创建告警: id={}, type={:?}, severity={:?}",
            alert.id, alert.alert_type, alert.severity
        );
        Ok(())
    }

    pub fn get_alerts(&self) -> Vec<Alert> {
        self.alerts.values().cloned().collect()
    }

    pub fn acknowledge_alert(&mut self, alert_id: &str) -> Result<(), String> {
        if let Some(alert) = self.alerts.get_mut(alert_id) {
            alert.status = AlertStatus::Acknowledged;
            info!("告警已确认: id={}", alert_id);
            Ok(())
        } else {
            Err(format!("Alert not found: {}", alert_id))
        }
    }

    pub fn resolve_alert(&mut self, alert_id: &str) -> Result<(), String> {
        if let Some(alert) = self.alerts.get_mut(alert_id) {
            alert.status = AlertStatus::Resolved;
            info!("告警已解决: id={}", alert_id);
            Ok(())
        } else {
            Err(format!("Alert not found: {}", alert_id))
        }
    }
}

impl Default for AlertManager {
    fn default() -> Self {
        Self::new()
    }
}
