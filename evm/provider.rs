/// EVM RPC provider management and connection handling
use crate::config::EvmConfig;
use ethers::{
    prelude::*,
    providers::{Http, Middleware, Provider, Ws},
    types::{BlockNumber, H256, U256, U64},
};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, error, info, warn};

/// EVM provider wrapper supporting multiple connection types
#[derive(Clone)]
pub enum EvmProvider {
    /// HTTP provider
    Http(Arc<Provider<Http>>),

    /// WebSocket provider
    Ws(Arc<Provider<Ws>>),
}

impl EvmProvider {
    /// Create a new HTTP provider
    pub async fn new_http(config: &EvmConfig) -> Result<Self, EvmError> {
        info!("Connecting to EVM RPC via HTTP: {}", config.rpc_url);

        let provider = Provider::<Http>::try_from(&config.rpc_url)
            .map_err(|e| EvmError::ConnectionError(format!("Failed to create HTTP provider: {}", e)))?;

        let provider = provider
            .interval(Duration::from_millis(500));

        let provider = Arc::new(provider);

        // Verify connection
        let chain_id = provider
            .get_chainid()
            .await
            .map_err(|e| EvmError::ConnectionError(format!("Failed to get chain ID: {}", e)))?;

        if chain_id.as_u64() != config.chain_id {
            return Err(EvmError::ChainIdMismatch {
                expected: config.chain_id,
                actual: chain_id.as_u64(),
            });
        }

        info!("✅ Connected to EVM chain (Chain ID: {})", chain_id);

        Ok(Self::Http(provider))
    }

    /// Create a new WebSocket provider
    pub async fn new_ws(config: &EvmConfig) -> Result<Self, EvmError> {
        let ws_url = config
            .ws_rpc_url
            .as_ref()
            .ok_or_else(|| EvmError::ConfigError("WebSocket URL not configured".to_string()))?;

        info!("Connecting to EVM RPC via WebSocket: {}", ws_url);

        let ws = Ws::connect(ws_url)
            .await
            .map_err(|e| EvmError::ConnectionError(format!("Failed to connect WebSocket: {}", e)))?;

        let provider = Provider::new(ws).interval(Duration::from_millis(500));
        let provider = Arc::new(provider);

        // Verify connection
        let chain_id = provider
            .get_chainid()
            .await
            .map_err(|e| EvmError::ConnectionError(format!("Failed to get chain ID: {}", e)))?;

        if chain_id.as_u64() != config.chain_id {
            return Err(EvmError::ChainIdMismatch {
                expected: config.chain_id,
                actual: chain_id.as_u64(),
            });
        }

        info!("✅ Connected to EVM chain via WebSocket (Chain ID: {})", chain_id);

        Ok(Self::Ws(provider))
    }

    /// Create provider from config (prefers WebSocket if available)
    pub async fn from_config(config: &EvmConfig) -> Result<Self, EvmError> {
        // Validate config first
        config.validate().map_err(EvmError::ConfigError)?;

        // Try WebSocket first if available, fallback to HTTP
        if config.ws_rpc_url.is_some() {
            match Self::new_ws(config).await {
                Ok(provider) => Ok(provider),
                Err(e) => {
                    warn!("Failed to connect via WebSocket: {}, falling back to HTTP", e);
                    Self::new_http(config).await
                }
            }
        } else {
            Self::new_http(config).await
        }
    }

    /// Get current block number
    pub async fn get_block_number(&self) -> Result<U64, EvmError> {
        match self {
            Self::Http(provider) => provider
                .get_block_number()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_block_number: {}", e))),
            Self::Ws(provider) => provider
                .get_block_number()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_block_number: {}", e))),
        }
    }

    /// Get chain ID
    pub async fn get_chain_id(&self) -> Result<U256, EvmError> {
        match self {
            Self::Http(provider) => provider
                .get_chainid()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_chainid: {}", e))),
            Self::Ws(provider) => provider
                .get_chainid()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_chainid: {}", e))),
        }
    }

    /// Get gas price
    pub async fn get_gas_price(&self) -> Result<U256, EvmError> {
        match self {
            Self::Http(provider) => provider
                .get_gas_price()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_gas_price: {}", e))),
            Self::Ws(provider) => provider
                .get_gas_price()
                .await
                .map_err(|e| EvmError::RpcError(format!("get_gas_price: {}", e))),
        }
    }

    /// Get transaction receipt
    pub async fn get_transaction_receipt(
        &self,
        tx_hash: H256,
    ) -> Result<Option<TransactionReceipt>, EvmError> {
        match self {
            Self::Http(provider) => provider
                .get_transaction_receipt(tx_hash)
                .await
                .map_err(|e| EvmError::RpcError(format!("get_transaction_receipt: {}", e))),
            Self::Ws(provider) => provider
                .get_transaction_receipt(tx_hash)
                .await
                .map_err(|e| EvmError::RpcError(format!("get_transaction_receipt: {}", e))),
        }
    }

    /// Wait for transaction confirmation with specified number of confirmations
    pub async fn wait_for_confirmations(
        &self,
        tx_hash: H256,
        confirmations: usize,
    ) -> Result<TransactionReceipt, EvmError> {
        debug!(
            "Waiting for {} confirmations for tx: {:?}",
            confirmations, tx_hash
        );

        let receipt = loop {
            match self.get_transaction_receipt(tx_hash).await? {
                Some(receipt) => {
                    if receipt.status == Some(U64::from(0)) {
                        return Err(EvmError::TransactionFailed(format!("{:?}", tx_hash)));
                    }

                    if let Some(block_number) = receipt.block_number {
                        let current_block = self.get_block_number().await?;
                        let confs = current_block.saturating_sub(block_number).as_u64();

                        if confs >= confirmations as u64 {
                            info!(
                                "Transaction {:?} confirmed with {} confirmations",
                                tx_hash, confs
                            );
                            break receipt;
                        }

                        debug!(
                            "Transaction {:?} has {} confirmations, waiting for {}",
                            tx_hash, confs, confirmations
                        );
                    }
                }
                None => {
                    debug!("Transaction {:?} not yet mined, waiting...", tx_hash);
                }
            }

            tokio::time::sleep(Duration::from_secs(2)).await;
        };

        Ok(receipt)
    }

    /// Get EIP-1559 fee data (base fee + priority fee)
    pub async fn get_fee_data(&self) -> Result<(U256, U256), EvmError> {
        match self {
            Self::Http(provider) => {
                let block = provider
                    .get_block(BlockNumber::Latest)
                    .await
                    .map_err(|e| EvmError::RpcError(format!("get_block: {}", e)))?
                    .ok_or_else(|| EvmError::RpcError("Latest block not found".to_string()))?;

                let base_fee = block
                    .base_fee_per_gas
                    .unwrap_or_else(|| U256::from(1_000_000_000u64)); // 1 gwei default

                let max_priority_fee = provider
                    .request("eth_maxPriorityFeePerGas", ())
                    .await
                    .unwrap_or_else(|_| U256::from(2_000_000_000u64)); // 2 gwei default

                Ok((base_fee, max_priority_fee))
            }
            Self::Ws(provider) => {
                let block = provider
                    .get_block(BlockNumber::Latest)
                    .await
                    .map_err(|e| EvmError::RpcError(format!("get_block: {}", e)))?
                    .ok_or_else(|| EvmError::RpcError("Latest block not found".to_string()))?;

                let base_fee = block
                    .base_fee_per_gas
                    .unwrap_or_else(|| U256::from(1_000_000_000u64));

                let max_priority_fee = provider
                    .request("eth_maxPriorityFeePerGas", ())
                    .await
                    .unwrap_or_else(|_| U256::from(2_000_000_000u64));

                Ok((base_fee, max_priority_fee))
            }
        }
    }

    /// Check if provider is connected
    pub async fn is_connected(&self) -> bool {
        self.get_block_number().await.is_ok()
    }
}

/// EVM-related errors
#[derive(Debug)]
pub enum EvmError {
    ConfigError(String),
    ConnectionError(String),
    RpcError(String),
    ChainIdMismatch { expected: u64, actual: u64 },
    TransactionFailed(String),
    ContractError(String),
}
impl std::fmt::Display for EvmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            Self::ConnectionError(msg) => write!(f, "Connection error: {}", msg),
            Self::RpcError(msg) => write!(f, "RPC error: {}", msg),
            Self::ChainIdMismatch { expected, actual } => {
                write!(f, "Chain ID mismatch: expected {}, got {}", expected, actual)
            }
            Self::TransactionFailed(msg) => write!(f, "Transaction failed: {}", msg),
            Self::ContractError(msg) => write!(f, "Contract error: {}", msg),
        }
    }
}

impl std::error::Error for EvmError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EvmConfig;

    #[tokio::test]
    async fn test_http_provider_creation() {
        // This test requires a local Ethereum node running on localhost:8545
        // Skip if not available
        let config = EvmConfig::local();

        match EvmProvider::new_http(&config).await {
            Ok(provider) => {
                assert!(provider.is_connected().await);
            }
            Err(e) => {
                eprintln!("Skipping test (no local node): {}", e);
            }
        }
    }

    #[test]
    fn test_evm_error_display() {
        let err = EvmError::ConfigError("test".to_string());
        assert_eq!(err.to_string(), "Configuration error: test");

        let err = EvmError::ChainIdMismatch {
            expected: 1,
            actual: 2,
        };
        assert_eq!(err.to_string(), "Chain ID mismatch: expected 1, got 2");
    }
}
