//! 生产环境配置管理

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tracing::{info, warn};

/// 撮合引擎配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingEngineConfig {
    /// 基础配置
    pub basic: BasicConfig,
    /// 性能配置
    pub performance: PerformanceConfig,
    /// 监控配置
    pub monitoring: MonitoringConfig,
    /// 安全配置
    pub security: SecurityConfig,
    /// 日志配置
    pub logging: LoggingConfig,
}

/// 基础配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicConfig {
    /// 交易对符号
    pub symbol: String,
    /// 最大订单数量
    pub max_orders: u64,
    /// 最大价格级别数
    pub max_price_levels: usize,
    /// 是否启用交易监听器
    pub enable_trade_listener: bool,
}

/// 性能配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    /// 内存池大小
    pub memory_pool_size: usize,
    /// 批处理大小
    pub batch_size: usize,
    /// 是否启用NUMA优化
    pub enable_numa_optimization: bool,
    /// 是否启用SIMD优化
    pub enable_simd_optimization: bool,
    /// 最大并发线程数
    pub max_concurrent_threads: usize,
}

/// 监控配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// 是否启用指标收集
    pub enable_metrics: bool,
    /// 指标导出间隔（秒）
    pub metrics_export_interval: u64,
    /// 是否启用健康检查
    pub enable_health_checks: bool,
    /// 健康检查间隔（秒）
    pub health_check_interval: u64,
    /// 是否启用告警
    pub enable_alerts: bool,
    /// 告警阈值配置
    pub alert_thresholds: AlertThresholds,
}

/// 告警阈值配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertThresholds {
    /// 最大内存使用量（MB）
    pub max_memory_mb: u64,
    /// 最大延迟（微秒）
    pub max_latency_us: u64,
    /// 最大错误率（百分比）
    pub max_error_rate_percent: f64,
    /// 最小TPS
    pub min_tps: f64,
}

/// 安全配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// 是否启用订单验证
    pub enable_order_validation: bool,
    /// 最大订单金额
    pub max_order_amount: u64,
    /// 最大订单数量
    pub max_order_quantity: u64,
    /// 是否启用价格保护
    pub enable_price_protection: bool,
    /// 价格保护阈值（百分比）
    pub price_protection_threshold_percent: f64,
}

/// 日志配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// 日志级别
    pub level: String,
    /// 日志格式
    pub format: String,
    /// 日志文件路径
    pub file_path: Option<String>,
    /// 是否启用结构化日志
    pub enable_structured_logging: bool,
    /// 是否启用性能日志
    pub enable_performance_logging: bool,
}

impl Default for MatchingEngineConfig {
    fn default() -> Self {
        Self {
            basic: BasicConfig {
                symbol: "BTC/USD".to_string(),
                max_orders: 1_000_000,
                max_price_levels: 10_000,
                enable_trade_listener: true,
            },
            performance: PerformanceConfig {
                memory_pool_size: 1024,
                batch_size: 100,
                enable_numa_optimization: false,
                enable_simd_optimization: true,
                max_concurrent_threads: num_cpus::get(),
            },
            monitoring: MonitoringConfig {
                enable_metrics: true,
                metrics_export_interval: 10,
                enable_health_checks: true,
                health_check_interval: 5,
                enable_alerts: true,
                alert_thresholds: AlertThresholds {
                    max_memory_mb: 1024,
                    max_latency_us: 1000,
                    max_error_rate_percent: 1.0,
                    min_tps: 1000.0,
                },
            },
            security: SecurityConfig {
                enable_order_validation: true,
                max_order_amount: 1_000_000_000,
                max_order_quantity: 1_000_000,
                enable_price_protection: true,
                price_protection_threshold_percent: 10.0,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                format: "json".to_string(),
                file_path: Some("logs/matching_engine.log".to_string()),
                enable_structured_logging: true,
                enable_performance_logging: true,
            },
        }
    }
}

/// 配置管理器
pub struct ConfigManager {
    config: MatchingEngineConfig,
    config_path: String,
}

impl ConfigManager {
    /// 从文件加载配置
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path_str = path.as_ref().to_string_lossy().to_string();

        if !path.as_ref().exists() {
            warn!(
                "Config file {} does not exist, using default config",
                path_str
            );
            return Ok(Self {
                config: MatchingEngineConfig::default(),
                config_path: path_str,
            });
        }

        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| format!("Failed to read config file: {}", e))?;

        let config: MatchingEngineConfig =
            toml::from_str(&content).map_err(|e| format!("Failed to parse config file: {}", e))?;

        info!("Loaded config from {}", path_str);

        Ok(Self {
            config,
            config_path: path_str,
        })
    }

    /// 从环境变量加载配置
    pub fn from_env() -> Result<Self, String> {
        let mut config = MatchingEngineConfig::default();

        // 从环境变量覆盖配置
        if let Ok(symbol) = std::env::var("MATCHING_ENGINE_SYMBOL") {
            config.basic.symbol = symbol;
        }

        if let Ok(max_orders) = std::env::var("MATCHING_ENGINE_MAX_ORDERS") {
            config.basic.max_orders = max_orders
                .parse()
                .map_err(|e| format!("Invalid MAX_ORDERS value: {}", e))?;
        }

        if let Ok(enable_metrics) = std::env::var("MATCHING_ENGINE_ENABLE_METRICS") {
            config.monitoring.enable_metrics = enable_metrics
                .parse()
                .map_err(|e| format!("Invalid ENABLE_METRICS value: {}", e))?;
        }

        if let Ok(log_level) = std::env::var("MATCHING_ENGINE_LOG_LEVEL") {
            config.logging.level = log_level;
        }

        info!("Loaded config from environment variables");

        Ok(Self {
            config,
            config_path: "environment".to_string(),
        })
    }

    /// 保存配置到文件
    pub fn save_to_file(&self) -> Result<(), String> {
        let content = toml::to_string_pretty(&self.config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;

        fs::write(&self.config_path, content)
            .map_err(|e| format!("Failed to write config file: {}", e))?;

        info!("Saved config to {}", self.config_path);
        Ok(())
    }

    /// 获取配置
    pub fn get_config(&self) -> &MatchingEngineConfig {
        &self.config
    }

    /// 更新配置
    pub fn update_config<F>(&mut self, updater: F) -> Result<(), String>
    where
        F: FnOnce(&mut MatchingEngineConfig),
    {
        updater(&mut self.config);
        self.save_to_file()?;
        info!("Updated config and saved to {}", self.config_path);
        Ok(())
    }

    /// 验证配置
    pub fn validate(&self) -> Result<(), String> {
        let config = &self.config;

        // 验证基础配置
        if config.basic.symbol.is_empty() {
            return Err("Symbol cannot be empty".to_string());
        }

        if config.basic.max_orders == 0 {
            return Err("Max orders must be greater than 0".to_string());
        }

        if config.basic.max_price_levels == 0 {
            return Err("Max price levels must be greater than 0".to_string());
        }

        // 验证性能配置
        if config.performance.memory_pool_size == 0 {
            return Err("Memory pool size must be greater than 0".to_string());
        }

        if config.performance.batch_size == 0 {
            return Err("Batch size must be greater than 0".to_string());
        }

        if config.performance.max_concurrent_threads == 0 {
            return Err("Max concurrent threads must be greater than 0".to_string());
        }

        // 验证监控配置
        if config.monitoring.metrics_export_interval == 0 {
            return Err("Metrics export interval must be greater than 0".to_string());
        }

        if config.monitoring.health_check_interval == 0 {
            return Err("Health check interval must be greater than 0".to_string());
        }

        // 验证告警阈值
        let thresholds = &config.monitoring.alert_thresholds;
        if thresholds.max_memory_mb == 0 {
            return Err("Max memory threshold must be greater than 0".to_string());
        }

        if thresholds.max_latency_us == 0 {
            return Err("Max latency threshold must be greater than 0".to_string());
        }

        if thresholds.max_error_rate_percent < 0.0 || thresholds.max_error_rate_percent > 100.0 {
            return Err("Max error rate must be between 0 and 100".to_string());
        }

        if thresholds.min_tps < 0.0 {
            return Err("Min TPS must be non-negative".to_string());
        }

        // 验证安全配置
        if config.security.max_order_amount == 0 {
            return Err("Max order amount must be greater than 0".to_string());
        }

        if config.security.max_order_quantity == 0 {
            return Err("Max order quantity must be greater than 0".to_string());
        }

        if config.security.price_protection_threshold_percent < 0.0
            || config.security.price_protection_threshold_percent > 100.0
        {
            return Err("Price protection threshold must be between 0 and 100".to_string());
        }

        // 验证日志配置
        let valid_log_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_log_levels.contains(&config.logging.level.as_str()) {
            return Err(format!(
                "Invalid log level: {}. Valid levels: {:?}",
                config.logging.level, valid_log_levels
            ));
        }

        let valid_log_formats = ["json", "text"];
        if !valid_log_formats.contains(&config.logging.format.as_str()) {
            return Err(format!(
                "Invalid log format: {}. Valid formats: {:?}",
                config.logging.format, valid_log_formats
            ));
        }

        info!("Configuration validation passed");
        Ok(())
    }

    /// 创建示例配置文件
    pub fn create_example_config<P: AsRef<Path>>(path: P) -> Result<(), String> {
        let config = MatchingEngineConfig::default();
        let content = toml::to_string_pretty(&config)
            .map_err(|e| format!("Failed to serialize example config: {}", e))?;

        fs::write(path.as_ref(), content)
            .map_err(|e| format!("Failed to write example config file: {}", e))?;

        info!("Created example config file at {:?}", path.as_ref());
        Ok(())
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self {
            config: MatchingEngineConfig::default(),
            config_path: "config.toml".to_string(),
        }
    }
}
