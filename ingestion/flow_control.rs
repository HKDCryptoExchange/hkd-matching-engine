//! 流量控制
//!
//! 实现订单流量控制和限流机制

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tracing::info;

/// 流量控制策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FlowControlStrategy {
    TokenBucket,
    SlidingWindow,
    FixedWindow,
    Adaptive,
}

/// 流量控制配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowControlConfig {
    pub strategy: FlowControlStrategy,
    pub max_requests_per_second: u32,
    pub burst_capacity: u32,
    pub window_size_seconds: u64,
    pub enabled: bool,
}

/// 流量控制器
pub struct FlowController {
    config: FlowControlConfig,
    tokens: u32,
    last_refill: Instant,
    is_running: bool,
}

impl FlowController {
    pub fn new(config: FlowControlConfig) -> Self {
        Self {
            tokens: config.burst_capacity,
            last_refill: Instant::now(),
            is_running: false,
            config,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Flow controller is already running".to_string());
        }

        self.is_running = true;
        info!("流量控制器已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Flow controller is not running".to_string());
        }

        self.is_running = false;
        info!("流量控制器已停止");
        Ok(())
    }

    pub fn allow_request(&mut self) -> bool {
        if !self.is_running || !self.config.enabled {
            return true;
        }

        self.refill_tokens();

        if self.tokens > 0 {
            self.tokens -= 1;
            true
        } else {
            false
        }
    }

    fn refill_tokens(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill);

        if elapsed >= Duration::from_secs(1) {
            let tokens_to_add = (elapsed.as_secs() as u32) * self.config.max_requests_per_second;
            self.tokens = (self.tokens + tokens_to_add).min(self.config.burst_capacity);
            self.last_refill = now;
        }
    }

    pub fn get_current_tokens(&self) -> u32 {
        self.tokens
    }
}

impl Default for FlowController {
    fn default() -> Self {
        Self::new(FlowControlConfig {
            strategy: FlowControlStrategy::TokenBucket,
            max_requests_per_second: 1000,
            burst_capacity: 100,
            window_size_seconds: 1,
            enabled: true,
        })
    }
}
