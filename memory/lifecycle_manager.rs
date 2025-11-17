//! 生命周期管理器
//!
//! 实现对象生命周期管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::info;

/// 对象状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ObjectStatus {
    Created,
    Active,
    Inactive,
    Expired,
    Destroyed,
}

/// 生命周期配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleConfig {
    pub default_ttl: Duration,
    pub cleanup_interval: Duration,
    pub max_objects: usize,
    pub enabled: bool,
}

/// 生命周期对象
#[derive(Debug, Clone)]
pub struct LifecycleObject {
    pub id: String,
    pub status: ObjectStatus,
    pub created_at: Instant,
    pub last_accessed: Instant,
    pub ttl: Duration,
    pub data: Vec<u8>,
}

/// 生命周期管理器
pub struct LifecycleManager {
    config: LifecycleConfig,
    objects: HashMap<String, LifecycleObject>,
    is_running: bool,
    cleanup_count: u64,
}

impl LifecycleManager {
    pub fn new(config: LifecycleConfig) -> Self {
        Self {
            objects: HashMap::new(),
            is_running: false,
            cleanup_count: 0,
            config,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Lifecycle manager is already running".to_string());
        }

        self.is_running = true;
        info!("生命周期管理器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Lifecycle manager is not running".to_string());
        }

        self.is_running = false;
        info!("生命周期管理器已停止");
        Ok(())
    }

    pub fn create_object(&mut self, id: String, data: Vec<u8>) -> Result<(), String> {
        if !self.is_running {
            return Err("Lifecycle manager is not running".to_string());
        }

        if self.objects.len() >= self.config.max_objects {
            return Err("Maximum objects limit reached".to_string());
        }

        let now = Instant::now();
        let object = LifecycleObject {
            id: id.clone(),
            status: ObjectStatus::Created,
            created_at: now,
            last_accessed: now,
            ttl: self.config.default_ttl,
            data,
        };

        self.objects.insert(id.clone(), object);
        info!("创建对象: id={}", id);
        Ok(())
    }

    pub fn get_object(&mut self, id: &str) -> Option<&mut LifecycleObject> {
        if let Some(object) = self.objects.get_mut(id) {
            object.last_accessed = Instant::now();
            object.status = ObjectStatus::Active;
            Some(object)
        } else {
            None
        }
    }

    pub fn destroy_object(&mut self, id: &str) -> Result<(), String> {
        if !self.is_running {
            return Err("Lifecycle manager is not running".to_string());
        }

        if let Some(mut object) = self.objects.remove(id) {
            object.status = ObjectStatus::Destroyed;
            info!("销毁对象: id={}", id);
            Ok(())
        } else {
            Err(format!("Object not found: {}", id))
        }
    }

    pub fn cleanup_expired(&mut self) -> Result<u64, String> {
        if !self.is_running {
            return Err("Lifecycle manager is not running".to_string());
        }

        let now = Instant::now();
        let mut expired_ids = Vec::new();

        for (id, object) in &self.objects {
            if now.duration_since(object.last_accessed) > object.ttl {
                expired_ids.push(id.clone());
            }
        }

        let count = expired_ids.len();
        for id in expired_ids {
            if let Some(object) = self.objects.get_mut(&id) {
                object.status = ObjectStatus::Expired;
            }
        }

        self.cleanup_count += count as u64;
        info!("清理过期对象: 数量={}", count);
        Ok(count as u64)
    }

    pub fn get_stats(&self) -> (usize, u64) {
        (self.objects.len(), self.cleanup_count)
    }
}

impl Default for LifecycleManager {
    fn default() -> Self {
        Self::new(LifecycleConfig {
            default_ttl: Duration::from_secs(300),
            cleanup_interval: Duration::from_secs(60),
            max_objects: 10000,
            enabled: true,
        })
    }
}
