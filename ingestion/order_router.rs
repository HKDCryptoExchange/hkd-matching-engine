//! 订单路由器
//!
//! 实现订单路由和分发机制

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

/// 路由规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRule {
    pub id: String,
    pub name: String,
    pub condition: String,
    pub target: String,
    pub priority: u32,
    pub enabled: bool,
}

/// 订单路由器
pub struct OrderRouter {
    rules: Vec<RoutingRule>,
    targets: HashMap<String, String>,
    is_running: bool,
}

impl OrderRouter {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            targets: HashMap::new(),
            is_running: false,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Order router is already running".to_string());
        }

        self.is_running = true;
        info!("订单路由器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Order router is not running".to_string());
        }

        self.is_running = false;
        info!("订单路由器已停止");
        Ok(())
    }

    pub fn add_rule(&mut self, rule: RoutingRule) -> Result<(), String> {
        if !self.is_running {
            return Err("Order router is not running".to_string());
        }

        self.rules.push(rule);
        info!("添加路由规则");
        Ok(())
    }

    pub fn route_order(&self, order_data: &str) -> Result<String, String> {
        if !self.is_running {
            return Err("Order router is not running".to_string());
        }

        // 简化的路由逻辑
        for rule in &self.rules {
            if rule.enabled && self.matches_condition(order_data, &rule.condition) {
                return Ok(rule.target.clone());
            }
        }

        Err("No matching routing rule found".to_string())
    }

    fn matches_condition(&self, order_data: &str, condition: &str) -> bool {
        // 简化的条件匹配逻辑
        order_data.contains(condition)
    }
}

impl Default for OrderRouter {
    fn default() -> Self {
        Self::new()
    }
}
