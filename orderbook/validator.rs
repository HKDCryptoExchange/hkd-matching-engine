//! 订单业务验证器
//!
//! 提供订单的业务规则验证，确保订单符合交易所规则

use pricelevel::OrderType;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use std::collections::HashMap;

// Type alias for our OrderType with OrderId
type Order = OrderType<()>;

/// 订单验证错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum ValidationError {
    /// 价格超出范围
    PriceOutOfRange {
        price: Decimal,
        min: Decimal,
        max: Decimal,
    },
    /// 数量超出范围
    QuantityOutOfRange {
        quantity: Decimal,
        min: Decimal,
        max: Decimal,
    },
    /// 价格精度超出限制
    PricePrecisionExceeded { precision: u32, max_precision: u32 },
    /// 数量精度超出限制
    QuantityPrecisionExceeded { precision: u32, max_precision: u32 },
    /// 无效的用户ID
    InvalidUserId { user_id: u64 },
    /// 自成交保护
    SelfTradeProtection { user_id: u64 },
    /// 订单类型不支持
    UnsupportedOrderType,
    /// 市场关闭
    MarketClosed,
    /// 其他验证错误
    Other(String),
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::PriceOutOfRange { price, min, max } => {
                write!(f, "Price {} out of range [{}, {}]", price, min, max)
            },
            ValidationError::QuantityOutOfRange { quantity, min, max } => {
                write!(f, "Quantity {} out of range [{}, {}]", quantity, min, max)
            },
            ValidationError::PricePrecisionExceeded {
                precision,
                max_precision,
            } => {
                write!(
                    f,
                    "Price precision {} exceeds limit {}",
                    precision, max_precision
                )
            },
            ValidationError::QuantityPrecisionExceeded {
                precision,
                max_precision,
            } => {
                write!(
                    f,
                    "Quantity precision {} exceeds limit {}",
                    precision, max_precision
                )
            },
            ValidationError::InvalidUserId { user_id } => {
                write!(f, "Invalid user ID: {}", user_id)
            },
            ValidationError::SelfTradeProtection { user_id } => {
                write!(f, "Self-trade protection triggered for user {}", user_id)
            },
            ValidationError::UnsupportedOrderType => {
                write!(f, "Unsupported order type")
            },
            ValidationError::MarketClosed => {
                write!(f, "Market is closed")
            },
            ValidationError::Other(msg) => {
                write!(f, "Validation error: {}", msg)
            },
        }
    }
}

impl std::error::Error for ValidationError {}

/// 交易对配置
#[derive(Debug, Clone)]
pub struct SymbolConfig {
    /// 交易对名称
    pub symbol: String,
    /// 最小价格
    pub min_price: Decimal,
    /// 最大价格
    pub max_price: Decimal,
    /// 最小数量
    pub min_quantity: Decimal,
    /// 最大数量
    pub max_quantity: Decimal,
    /// 价格精度（小数位数）
    pub price_precision: u32,
    /// 数量精度（小数位数）
    pub quantity_precision: u32,
    /// 最小价格变动单位
    pub tick_size: Decimal,
    /// 最小数量变动单位
    pub step_size: Decimal,
    /// 是否允许自成交
    pub allow_self_trade: bool,
    /// 是否启用市场
    pub market_enabled: bool,
}

impl Default for SymbolConfig {
    fn default() -> Self {
        Self {
            symbol: "BTC/USDT".to_string(),
            min_price: Decimal::from(1),
            max_price: Decimal::from(1_000_000),
            min_quantity: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            max_quantity: Decimal::from(10_000),
            price_precision: 2,
            quantity_precision: 8,
            tick_size: Decimal::from_f64(0.01).unwrap_or(Decimal::ZERO),
            step_size: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            allow_self_trade: false,
            market_enabled: true,
        }
    }
}

/// 订单验证器
#[derive(Clone)]
pub struct OrderValidator {
    /// 交易对配置
    symbol_configs: HashMap<String, SymbolConfig>,
    /// 默认配置
    default_config: SymbolConfig,
}

impl OrderValidator {
    /// 创建新的订单验证器
    pub fn new() -> Self {
        let mut validator = Self {
            symbol_configs: HashMap::new(),
            default_config: SymbolConfig::default(),
        };

        // 添加一些常见交易对的配置
        validator.add_symbol_config(SymbolConfig {
            symbol: "BTC/USDT".to_string(),
            min_price: Decimal::from(1000),
            max_price: Decimal::from(200_000),
            min_quantity: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            max_quantity: Decimal::from(1000),
            price_precision: 2,
            quantity_precision: 8,
            tick_size: Decimal::from_f64(0.01).unwrap_or(Decimal::ZERO),
            step_size: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            allow_self_trade: false,
            market_enabled: true,
        });

        validator.add_symbol_config(SymbolConfig {
            symbol: "ETH/USDT".to_string(),
            min_price: Decimal::from(10),
            max_price: Decimal::from(50_000),
            min_quantity: Decimal::from_f64(0.001).unwrap_or(Decimal::ZERO),
            max_quantity: Decimal::from(10_000),
            price_precision: 2,
            quantity_precision: 6,
            tick_size: Decimal::from_f64(0.01).unwrap_or(Decimal::ZERO),
            step_size: Decimal::from_f64(0.001).unwrap_or(Decimal::ZERO),
            allow_self_trade: false,
            market_enabled: true,
        });

        // 添加带破折号的交易对配置 (for testing and compatibility)
        validator.add_symbol_config(SymbolConfig {
            symbol: "BTC-USDT".to_string(),
            min_price: Decimal::from(1000),
            max_price: Decimal::from(200_000),
            min_quantity: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            max_quantity: Decimal::from(1000),
            price_precision: 2,
            quantity_precision: 8,
            tick_size: Decimal::from_f64(0.01).unwrap_or(Decimal::ZERO),
            step_size: Decimal::from_f64(0.00001).unwrap_or(Decimal::ZERO),
            allow_self_trade: false,
            market_enabled: true,
        });

        validator.add_symbol_config(SymbolConfig {
            symbol: "ETH-USDT".to_string(),
            min_price: Decimal::from(10),
            max_price: Decimal::from(50_000),
            min_quantity: Decimal::from_f64(0.001).unwrap_or(Decimal::ZERO),
            max_quantity: Decimal::from(10_000),
            price_precision: 2,
            quantity_precision: 6,
            tick_size: Decimal::from_f64(0.01).unwrap_or(Decimal::ZERO),
            step_size: Decimal::from_f64(0.001).unwrap_or(Decimal::ZERO),
            allow_self_trade: false,
            market_enabled: true,
        });

        validator
    }

    /// 添加交易对配置
    pub fn add_symbol_config(&mut self, config: SymbolConfig) {
        self.symbol_configs.insert(config.symbol.clone(), config);
    }

    /// 获取交易对配置
    fn get_config(&self, symbol: &str) -> &SymbolConfig {
        self.symbol_configs
            .get(symbol)
            .unwrap_or(&self.default_config)
    }

    /// 验证订单
    pub fn validate_order(
        &self,
        order: &Order,
        symbol: &str,
        user_id: u64,
    ) -> Result<(), ValidationError> {
        let config = self.get_config(symbol);

        // 检查市场是否启用
        if !config.market_enabled {
            return Err(ValidationError::MarketClosed);
        }

        // 验证用户ID
        if user_id == 0 {
            return Err(ValidationError::InvalidUserId { user_id });
        }

        // 获取订单的价格和数量
        let (price, quantity) = self.extract_order_data(order);

        // 验证价格
        if let Some(price) = price {
            if price < config.min_price || price > config.max_price {
                return Err(ValidationError::PriceOutOfRange {
                    price,
                    min: config.min_price,
                    max: config.max_price,
                });
            }

            // 验证价格精度
            if price.scale() > config.price_precision {
                return Err(ValidationError::PricePrecisionExceeded {
                    precision: price.scale(),
                    max_precision: config.price_precision,
                });
            }

            // 验证价格步长
            if !self.is_valid_tick_size(price, config.tick_size) {
                return Err(ValidationError::Other(format!(
                    "Price {} is not a valid tick size multiple of {}",
                    price, config.tick_size
                )));
            }
        }

        // 验证数量
        if quantity < config.min_quantity || quantity > config.max_quantity {
            return Err(ValidationError::QuantityOutOfRange {
                quantity,
                min: config.min_quantity,
                max: config.max_quantity,
            });
        }

        // 验证数量精度
        if quantity.scale() > config.quantity_precision {
            return Err(ValidationError::QuantityPrecisionExceeded {
                precision: quantity.scale(),
                max_precision: config.quantity_precision,
            });
        }

        // 验证数量步长
        if !self.is_valid_step_size(quantity, config.step_size) {
            return Err(ValidationError::Other(format!(
                "Quantity {} is not a valid step size multiple of {}",
                quantity, config.step_size
            )));
        }

        Ok(())
    }

    /// 验证自成交保护
    pub fn validate_self_trade(
        &self,
        symbol: &str,
        user_id: u64,
        counterparty_user_id: u64,
    ) -> Result<(), ValidationError> {
        let config = self.get_config(symbol);

        if !config.allow_self_trade && user_id == counterparty_user_id {
            return Err(ValidationError::SelfTradeProtection { user_id });
        }

        Ok(())
    }

    /// 从订单类型中提取价格和数量
    fn extract_order_data(&self, order: &Order) -> (Option<Decimal>, Decimal) {
        match order {
            OrderType::Standard {
                price, quantity, ..
            } => (Some(Decimal::from(*price)), Decimal::from(*quantity)),
            OrderType::IcebergOrder {
                price,
                visible_quantity,
                hidden_quantity,
                ..
            } => (
                Some(Decimal::from(*price)),
                Decimal::from(*visible_quantity + *hidden_quantity),
            ),
            OrderType::PostOnly {
                price, quantity, ..
            } => (Some(Decimal::from(*price)), Decimal::from(*quantity)),
            OrderType::TrailingStop {
                price, quantity, ..
            } => (Some(Decimal::from(*price)), Decimal::from(*quantity)),
            OrderType::PeggedOrder {
                price, quantity, ..
            } => (Some(Decimal::from(*price)), Decimal::from(*quantity)),
            OrderType::MarketToLimit { quantity, .. } => (None, Decimal::from(*quantity)),
            OrderType::ReserveOrder {
                price,
                visible_quantity,
                hidden_quantity,
                ..
            } => (
                Some(Decimal::from(*price)),
                Decimal::from(*visible_quantity + *hidden_quantity),
            ),
        }
    }

    /// 验证价格步长
    fn is_valid_tick_size(&self, price: Decimal, tick_size: Decimal) -> bool {
        if tick_size == Decimal::ZERO {
            return true;
        }

        let remainder = price % tick_size;
        remainder == Decimal::ZERO
    }

    /// 验证数量步长
    fn is_valid_step_size(&self, quantity: Decimal, step_size: Decimal) -> bool {
        if step_size == Decimal::ZERO {
            return true;
        }

        let remainder = quantity % step_size;
        remainder == Decimal::ZERO
    }

    /// 获取交易对配置
    pub fn get_symbol_config(&self, symbol: &str) -> Option<&SymbolConfig> {
        self.symbol_configs.get(symbol)
    }

    /// 更新交易对配置
    pub fn update_symbol_config(&mut self, symbol: &str, config: SymbolConfig) {
        self.symbol_configs.insert(symbol.to_string(), config);
    }
}

impl Default for OrderValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_order_validation() {
        let validator = OrderValidator::new();

        // 测试正常订单
        let order = OrderType::Standard {
            id: pricelevel::OrderId::from_u64(1),
            price: 5000000, // 50000.00 * 100
            quantity: 100,  // 1.00 * 100
            side: pricelevel::Side::Buy,
            timestamp: 0,
            time_in_force: pricelevel::TimeInForce::Gtc,
            extra_fields: (),
        };

        assert!(validator.validate_order(&order, "BTC/USDT", 123).is_ok());

        // 测试价格超出范围
        let bad_order = OrderType::Standard {
            id: pricelevel::OrderId::from_u64(2),
            price: 30000000, // 300000.00 * 100，超出最大价格
            quantity: 100,
            side: pricelevel::Side::Buy,
            timestamp: 0,
            time_in_force: pricelevel::TimeInForce::Gtc,
            extra_fields: (),
        };

        assert!(validator
            .validate_order(&bad_order, "BTC/USDT", 123)
            .is_err());

        // 测试数量超出范围
        let bad_order2 = OrderType::Standard {
            id: pricelevel::OrderId::from_u64(3),
            price: 5000000,
            quantity: 200000, // 2000.00 * 100，超出最大数量
            side: pricelevel::Side::Buy,
            timestamp: 0,
            time_in_force: pricelevel::TimeInForce::Gtc,
            extra_fields: (),
        };

        assert!(validator
            .validate_order(&bad_order2, "BTC/USDT", 123)
            .is_err());
    }

    #[test]
    fn test_self_trade_protection() {
        let validator = OrderValidator::new();

        // 测试自成交保护
        assert!(validator.validate_self_trade("BTC/USDT", 123, 123).is_err());

        // 测试正常交易
        assert!(validator.validate_self_trade("BTC/USDT", 123, 456).is_ok());
    }

    #[test]
    fn test_tick_size_validation() {
        let validator = OrderValidator::new();

        // 测试有效的价格步长
        assert!(validator.is_valid_tick_size(dec!(50000.01), dec!(0.01)));
        assert!(validator.is_valid_tick_size(dec!(50000.00), dec!(0.01)));

        // 测试无效的价格步长
        assert!(!validator.is_valid_tick_size(dec!(50000.005), dec!(0.01)));
    }
}
