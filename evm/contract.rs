/// Settlement contract client for on-chain order settlement
use crate::config::EvmConfig;
use crate::evm::{EvmError, EvmProvider};
use ethers::{
    abi::{Abi, Token},
    contract::Contract,
    core::types::TransactionRequest,
    prelude::*,
    types::{Address, Bytes, H256, U256},
    utils::keccak256,
};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// Order side enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderSide {
    Buy = 0,
    Sell = 1,
}

impl From<&str> for OrderSide {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "buy" | "long" => OrderSide::Buy,
            "sell" | "short" => OrderSide::Sell,
            _ => OrderSide::Buy, // Default
        }
    }
}

/// Order type enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderType {
    Limit = 0,
    Market = 1,
}

impl From<&str> for OrderType {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "limit" => OrderType::Limit,
            "market" => OrderType::Market,
            _ => OrderType::Limit, // Default
        }
    }
}

/// Order status enum (on-chain)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending = 0,
    Active = 1,
    PartiallyFilled = 2,
    Filled = 3,
    Cancelled = 4,
    Rejected = 5,
}

/// Settlement contract client
pub struct SettlementContract {
    /// Contract address
    address: Address,

    /// EVM provider
    provider: EvmProvider,

    /// Contract ABI
    abi: Abi,

    /// Signer wallet (for sending transactions)
    wallet: Option<LocalWallet>,
}

impl SettlementContract {
    /// Create a new settlement contract client
    pub async fn new(
        config: &EvmConfig,
        provider: EvmProvider,
    ) -> Result<Self, EvmError> {
        // Parse contract address
        let address = config
            .settlement_contract_address
            .parse::<Address>()
            .map_err(|e| EvmError::ConfigError(format!("Invalid contract address: {}", e)))?;

        // Load ABI from embedded JSON
        let abi_json = include_str!("abi/settlement_contract.json");
        let abi: Abi = serde_json::from_str(abi_json)
            .map_err(|e| EvmError::ContractError(format!("Failed to parse ABI: {}", e)))?;

        // Create wallet from private key if provided
        let wallet = if !config.private_key.is_empty() {
            let key = config.private_key.trim_start_matches("0x");
            let wallet = key
                .parse::<LocalWallet>()
                .map_err(|e| EvmError::ConfigError(format!("Invalid private key: {}", e)))?;

            // Set chain ID
            let chain_id = config.chain_id;
            Some(wallet.with_chain_id(chain_id))
        } else {
            None
        };

        info!(
            "Settlement contract initialized at address: {:?}",
            address
        );

        Ok(Self {
            address,
            provider,
            abi,
            wallet,
        })
    }

    /// Get contract address
    pub fn address(&self) -> Address {
        self.address
    }

    /// Convert order ID string to bytes32
    fn order_id_to_bytes32(order_id: &str) -> [u8; 32] {
        let hash = keccak256(order_id.as_bytes());
        hash
    }

    /// Create an order on-chain
    pub async fn create_order(
        &self,
        order_id: &str,
        market_id: u64,
        trader: Address,
        side: OrderSide,
        order_type: OrderType,
        price: U256,
        size: U256,
        leverage: u8,
        signature: Bytes,
    ) -> Result<H256, EvmError> {
        let order_id_bytes = Self::order_id_to_bytes32(order_id);

        info!(
            "Creating order on-chain: order_id={}, market_id={}, trader={:?}",
            order_id, market_id, trader
        );

        // Prepare function call data
        let function = self
            .abi
            .function("createOrder")
            .map_err(|e| EvmError::ContractError(format!("Function not found: {}", e)))?;

        let tokens = vec![
            Token::FixedBytes(order_id_bytes.to_vec()),
            Token::Uint(U256::from(market_id)),
            Token::Address(trader),
            Token::Uint(U256::from(side as u8)),
            Token::Uint(U256::from(order_type as u8)),
            Token::Uint(price),
            Token::Uint(size),
            Token::Uint(U256::from(leverage)),
            Token::Bytes(signature.to_vec()),
        ];

        let data = function
            .encode_input(&tokens)
            .map_err(|e| EvmError::ContractError(format!("Failed to encode input: {}", e)))?;

        // Send transaction
        let tx_hash = self.send_transaction(data.into()).await?;

        info!("Order created on-chain: tx_hash={:?}", tx_hash);

        Ok(tx_hash)
    }

    /// Cancel an order on-chain
    pub async fn cancel_order(
        &self,
        order_id: &str,
        trader: Address,
    ) -> Result<H256, EvmError> {
        let order_id_bytes = Self::order_id_to_bytes32(order_id);

        info!(
            "Cancelling order on-chain: order_id={}, trader={:?}",
            order_id, trader
        );

        // Prepare function call data
        let function = self
            .abi
            .function("cancelOrder")
            .map_err(|e| EvmError::ContractError(format!("Function not found: {}", e)))?;

        let tokens = vec![
            Token::FixedBytes(order_id_bytes.to_vec()),
            Token::Address(trader),
        ];

        let data = function
            .encode_input(&tokens)
            .map_err(|e| EvmError::ContractError(format!("Failed to encode input: {}", e)))?;

        // Send transaction
        let tx_hash = self.send_transaction(data.into()).await?;

        info!("Order cancelled on-chain: tx_hash={:?}", tx_hash);

        Ok(tx_hash)
    }

    /// Settle an order on-chain
    pub async fn settle_order(
        &self,
        order_id: &str,
        filled_size: U256,
        execution_price: U256,
        fee: U256,
        pnl: I256,
    ) -> Result<H256, EvmError> {
        let order_id_bytes = Self::order_id_to_bytes32(order_id);

        info!(
            "Settling order on-chain: order_id={}, filled_size={}, execution_price={}",
            order_id, filled_size, execution_price
        );

        // Prepare function call data
        let function = self
            .abi
            .function("settleOrder")
            .map_err(|e| EvmError::ContractError(format!("Function not found: {}", e)))?;

        // Convert I256 to U256 for ABI encoding (signed int representation)
        let pnl_u256 = if pnl.is_negative() {
            // Two's complement for negative numbers
            U256::from(0) - U256::from(pnl.abs().low_u128())
        } else {
            U256::from(pnl.low_u128())
        };

        let tokens = vec![
            Token::FixedBytes(order_id_bytes.to_vec()),
            Token::Uint(filled_size),
            Token::Uint(execution_price),
            Token::Uint(fee),
            Token::Int(pnl_u256),
        ];

        let data = function
            .encode_input(&tokens)
            .map_err(|e| EvmError::ContractError(format!("Failed to encode input: {}", e)))?;

        // Send transaction
        let tx_hash = self.send_transaction(data.into()).await?;

        info!("Order settled on-chain: tx_hash={:?}", tx_hash);

        Ok(tx_hash)
    }

    /// Get order status from on-chain
    pub async fn get_order_status(
        &self,
        order_id: &str,
    ) -> Result<(bool, OrderStatus, Address, U256), EvmError> {
        let order_id_bytes = Self::order_id_to_bytes32(order_id);

        debug!("Querying order status on-chain: order_id={}", order_id);

        // This is a view function, so we use call instead of send
        let function = self
            .abi
            .function("getOrderStatus")
            .map_err(|e| EvmError::ContractError(format!("Function not found: {}", e)))?;

        let tokens = vec![Token::FixedBytes(order_id_bytes.to_vec())];

        let data = function
            .encode_input(&tokens)
            .map_err(|e| EvmError::ContractError(format!("Failed to encode input: {}", e)))?;

        // Call contract (read-only)
        let result = self.call_contract(data.into()).await?;

        // Decode result
        let decoded = function
            .decode_output(&result)
            .map_err(|e| EvmError::ContractError(format!("Failed to decode output: {}", e)))?;

        if decoded.len() != 4 {
            return Err(EvmError::ContractError(
                "Unexpected output length".to_string(),
            ));
        }

        let exists = decoded[0]
            .clone()
            .into_bool()
            .ok_or_else(|| EvmError::ContractError("Invalid exists value".to_string()))?;

        let status_u8 = decoded[1]
            .clone()
            .into_uint()
            .ok_or_else(|| EvmError::ContractError("Invalid status value".to_string()))?
            .low_u32() as u8;

        let status = match status_u8 {
            0 => OrderStatus::Pending,
            1 => OrderStatus::Active,
            2 => OrderStatus::PartiallyFilled,
            3 => OrderStatus::Filled,
            4 => OrderStatus::Cancelled,
            5 => OrderStatus::Rejected,
            _ => OrderStatus::Pending,
        };

        let trader = decoded[2]
            .clone()
            .into_address()
            .ok_or_else(|| EvmError::ContractError("Invalid trader address".to_string()))?;

        let filled_size = decoded[3]
            .clone()
            .into_uint()
            .ok_or_else(|| EvmError::ContractError("Invalid filled_size value".to_string()))?;

        Ok((exists, status, trader, filled_size))
    }

    /// Get trader balance
    pub async fn get_balance(&self, trader: Address) -> Result<U256, EvmError> {
        debug!("Querying balance on-chain: trader={:?}", trader);

        let function = self
            .abi
            .function("getBalance")
            .map_err(|e| EvmError::ContractError(format!("Function not found: {}", e)))?;

        let tokens = vec![Token::Address(trader)];

        let data = function
            .encode_input(&tokens)
            .map_err(|e| EvmError::ContractError(format!("Failed to encode input: {}", e)))?;

        let result = self.call_contract(data.into()).await?;

        let decoded = function
            .decode_output(&result)
            .map_err(|e| EvmError::ContractError(format!("Failed to decode output: {}", e)))?;

        let balance = decoded[0]
            .clone()
            .into_uint()
            .ok_or_else(|| EvmError::ContractError("Invalid balance value".to_string()))?;

        Ok(balance)
    }

    /// Send a transaction to the contract
    async fn send_transaction(&self, data: Bytes) -> Result<H256, EvmError> {
        let wallet = self
            .wallet
            .as_ref()
            .ok_or_else(|| EvmError::ConfigError("Wallet not configured".to_string()))?;

        // Build transaction
        let tx = TransactionRequest::new()
            .to(self.address)
            .data(data)
            .from(wallet.address());

        // Estimate gas (placeholder - in production, use provider.estimate_gas)
        let gas_limit = U256::from(500_000);
        let tx = tx.gas(gas_limit);

        // Get gas price
        let gas_price = self.provider.get_gas_price().await?;
        let tx = tx.gas_price(gas_price);

        // Get nonce (placeholder - in production, use provider.get_transaction_count)
        let nonce = U256::from(0); // TODO: Implement proper nonce management
        let tx = tx.nonce(nonce);

        // Sign transaction
        let tx_signed = wallet
            .sign_transaction(&tx.into())
            .await
            .map_err(|e| EvmError::ContractError(format!("Failed to sign transaction: {}", e)))?;

        // Send raw transaction (placeholder)
        // In production, use provider.send_raw_transaction(&tx_signed)
        warn!("Transaction signing implemented, but sending is not yet connected to provider");

        // For now, return a mock transaction hash
        let mock_hash = keccak256(format!("{:?}", tx_signed).as_bytes());
        Ok(H256::from_slice(&mock_hash))
    }

    /// Call a contract function (read-only)
    async fn call_contract(&self, data: Bytes) -> Result<Bytes, EvmError> {
        // Build call request
        let call = TransactionRequest::new().to(self.address).data(data);

        // Execute call (placeholder)
        // In production, use provider.call(&call.into(), None)
        warn!("Contract call not yet implemented - returning mock data");

        // Return mock empty bytes
        Ok(Bytes::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_side_conversion() {
        assert_eq!(OrderSide::from("buy"), OrderSide::Buy);
        assert_eq!(OrderSide::from("BUY"), OrderSide::Buy);
        assert_eq!(OrderSide::from("sell"), OrderSide::Sell);
        assert_eq!(OrderSide::from("SELL"), OrderSide::Sell);
        assert_eq!(OrderSide::from("long"), OrderSide::Buy);
        assert_eq!(OrderSide::from("short"), OrderSide::Sell);
    }

    #[test]
    fn test_order_type_conversion() {
        assert_eq!(OrderType::from("limit"), OrderType::Limit);
        assert_eq!(OrderType::from("LIMIT"), OrderType::Limit);
        assert_eq!(OrderType::from("market"), OrderType::Market);
        assert_eq!(OrderType::from("MARKET"), OrderType::Market);
    }

    #[test]
    fn test_order_id_to_bytes32() {
        let order_id = "test-order-123";
        let bytes = SettlementContract::order_id_to_bytes32(order_id);
        assert_eq!(bytes.len(), 32);
    }
}
