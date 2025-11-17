/// EVM (Ethereum Virtual Machine) configuration
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// EVM network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvmConfig {
    /// Chain ID (e.g., 1 for Ethereum mainnet, 5 for Goerli, 31337 for local)
    pub chain_id: u64,

    /// RPC endpoint URL (HTTP or WebSocket)
    /// Examples:
    /// - HTTP: "http://localhost:8545"
    /// - WebSocket: "ws://localhost:8546"
    /// - Infura: "https://mainnet.infura.io/v3/YOUR-PROJECT-ID"
    /// - Alchemy: "https://eth-mainnet.g.alchemy.com/v2/YOUR-API-KEY"
    pub rpc_url: String,

    /// WebSocket RPC endpoint (optional, for subscriptions)
    pub ws_rpc_url: Option<String>,

    /// Private key for signing transactions (hex format, without 0x prefix)
    /// WARNING: In production, use secure key management (e.g., AWS KMS, HashiCorp Vault)
    pub private_key: String,

    /// Settlement contract address (order settlement smart contract)
    pub settlement_contract_address: String,

    /// Gas price strategy
    pub gas_price_strategy: GasPriceStrategy,

    /// Maximum gas price willing to pay (in gwei)
    pub max_gas_price_gwei: u64,

    /// Connection timeout in seconds
    pub connection_timeout_secs: u64,

    /// Request timeout in seconds
    pub request_timeout_secs: u64,

    /// Number of confirmations required for finality
    pub confirmations: u64,

    /// Enable fallback RPC endpoints
    pub fallback_rpc_urls: Vec<String>,
}

/// Gas price strategy for transactions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GasPriceStrategy {
    /// Use legacy gas price (pre-EIP-1559)
    Legacy,

    /// Use EIP-1559 (base fee + priority fee)
    Eip1559 {
        /// Maximum priority fee per gas (in gwei)
        max_priority_fee_gwei: u64,
    },

    /// Dynamic pricing based on network conditions
    Dynamic,
}

impl Default for EvmConfig {
    fn default() -> Self {
        Self {
            chain_id: 31337, // Local development chain
            rpc_url: "http://localhost:8545".to_string(),
            ws_rpc_url: Some("ws://localhost:8546".to_string()),
            private_key: String::new(), // Must be configured
            settlement_contract_address: String::new(), // Must be deployed
            gas_price_strategy: GasPriceStrategy::Eip1559 {
                max_priority_fee_gwei: 2,
            },
            max_gas_price_gwei: 100,
            connection_timeout_secs: 30,
            request_timeout_secs: 60,
            confirmations: 3,
            fallback_rpc_urls: vec![],
        }
    }
}

impl EvmConfig {
    /// Create configuration for local development (Hardhat/Ganache)
    pub fn local() -> Self {
        Self {
            chain_id: 31337,
            rpc_url: "http://localhost:8545".to_string(),
            ws_rpc_url: Some("ws://localhost:8546".to_string()),
            confirmations: 1, // Faster for local testing
            ..Default::default()
        }
    }

    /// Create configuration for Ethereum mainnet
    pub fn mainnet(rpc_url: String) -> Self {
        Self {
            chain_id: 1,
            rpc_url,
            confirmations: 12, // Higher security
            max_gas_price_gwei: 200,
            gas_price_strategy: GasPriceStrategy::Eip1559 {
                max_priority_fee_gwei: 2,
            },
            ..Default::default()
        }
    }

    /// Create configuration for Goerli testnet
    pub fn goerli(rpc_url: String) -> Self {
        Self {
            chain_id: 5,
            rpc_url,
            confirmations: 3,
            ..Default::default()
        }
    }

    /// Create configuration for Sepolia testnet
    pub fn sepolia(rpc_url: String) -> Self {
        Self {
            chain_id: 11155111,
            rpc_url,
            confirmations: 3,
            ..Default::default()
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), String> {
        // Check chain ID
        if self.chain_id == 0 {
            return Err("chain_id must be non-zero".to_string());
        }

        // Check RPC URL
        if self.rpc_url.is_empty() {
            return Err("rpc_url cannot be empty".to_string());
        }

        if !self.rpc_url.starts_with("http://")
            && !self.rpc_url.starts_with("https://")
            && !self.rpc_url.starts_with("ws://")
            && !self.rpc_url.starts_with("wss://")
        {
            return Err("rpc_url must start with http://, https://, ws://, or wss://".to_string());
        }

        // Check private key (should be 64 hex characters for secp256k1)
        if !self.private_key.is_empty() {
            let cleaned_key = self.private_key.trim_start_matches("0x");
            if cleaned_key.len() != 64 {
                return Err("private_key must be 64 hex characters (32 bytes)".to_string());
            }
            if !cleaned_key.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err("private_key must contain only hex characters".to_string());
            }
        }

        // Check settlement contract address
        if !self.settlement_contract_address.is_empty() {
            let cleaned_addr = self.settlement_contract_address.trim_start_matches("0x");
            if cleaned_addr.len() != 40 {
                return Err(
                    "settlement_contract_address must be 40 hex characters (20 bytes)".to_string(),
                );
            }
            if !cleaned_addr.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(
                    "settlement_contract_address must contain only hex characters".to_string(),
                );
            }
        }

        // Check timeouts
        if self.connection_timeout_secs == 0 {
            return Err("connection_timeout_secs must be greater than 0".to_string());
        }

        if self.request_timeout_secs == 0 {
            return Err("request_timeout_secs must be greater than 0".to_string());
        }

        // Check confirmations
        if self.confirmations == 0 {
            return Err("confirmations must be at least 1".to_string());
        }

        Ok(())
    }

    /// Get connection timeout as Duration
    pub fn connection_timeout(&self) -> Duration {
        Duration::from_secs(self.connection_timeout_secs)
    }

    /// Get request timeout as Duration
    pub fn request_timeout(&self) -> Duration {
        Duration::from_secs(self.request_timeout_secs)
    }

    /// Get settlement contract address with 0x prefix
    pub fn settlement_contract_address_with_prefix(&self) -> String {
        if self.settlement_contract_address.starts_with("0x") {
            self.settlement_contract_address.clone()
        } else {
            format!("0x{}", self.settlement_contract_address)
        }
    }

    /// Get private key with 0x prefix
    pub fn private_key_with_prefix(&self) -> String {
        if self.private_key.starts_with("0x") {
            self.private_key.clone()
        } else {
            format!("0x{}", self.private_key)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = EvmConfig::default();
        assert_eq!(config.chain_id, 31337);
        assert_eq!(config.rpc_url, "http://localhost:8545");
    }

    #[test]
    fn test_local_config() {
        let config = EvmConfig::local();
        assert_eq!(config.chain_id, 31337);
        assert_eq!(config.confirmations, 1);
    }

    #[test]
    fn test_mainnet_config() {
        let config = EvmConfig::mainnet("https://eth-mainnet.example.com".to_string());
        assert_eq!(config.chain_id, 1);
        assert_eq!(config.confirmations, 12);
    }

    #[test]
    fn test_validate_chain_id() {
        let mut config = EvmConfig::default();
        config.chain_id = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_rpc_url() {
        let mut config = EvmConfig::default();
        config.rpc_url = String::new();
        assert!(config.validate().is_err());

        config.rpc_url = "invalid-url".to_string();
        assert!(config.validate().is_err());

        config.rpc_url = "https://example.com".to_string();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_private_key() {
        let mut config = EvmConfig::default();

        // Empty key is allowed (will be set later)
        config.private_key = String::new();
        assert!(config.validate().is_ok());

        // Invalid length
        config.private_key = "0x123".to_string();
        assert!(config.validate().is_err());

        // Valid key
        config.private_key =
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string();
        assert!(config.validate().is_ok());

        // Valid key with 0x prefix
        config.private_key =
            "0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string();
        assert!(config.validate().is_err()); // 66 chars with 0x, should be 64
    }

    #[test]
    fn test_validate_contract_address() {
        let mut config = EvmConfig::default();

        // Empty address is allowed (will be deployed later)
        config.settlement_contract_address = String::new();
        assert!(config.validate().is_ok());

        // Invalid length
        config.settlement_contract_address = "0x123".to_string();
        assert!(config.validate().is_err());

        // Valid address
        config.settlement_contract_address =
            "0123456789abcdef0123456789abcdef01234567".to_string();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_timeouts() {
        let config = EvmConfig::default();
        assert_eq!(
            config.connection_timeout(),
            Duration::from_secs(config.connection_timeout_secs)
        );
        assert_eq!(
            config.request_timeout(),
            Duration::from_secs(config.request_timeout_secs)
        );
    }

    #[test]
    fn test_address_with_prefix() {
        let mut config = EvmConfig::default();
        config.settlement_contract_address =
            "0123456789abcdef0123456789abcdef01234567".to_string();
        assert_eq!(
            config.settlement_contract_address_with_prefix(),
            "0x0123456789abcdef0123456789abcdef01234567"
        );

        config.settlement_contract_address =
            "0x0123456789abcdef0123456789abcdef01234567".to_string();
        assert_eq!(
            config.settlement_contract_address_with_prefix(),
            "0x0123456789abcdef0123456789abcdef01234567"
        );
    }
}
