/// EVM-related data types and conversions
use ethers::types::{Address, H256, U256, U64};
use serde::{Deserialize, Serialize};

/// Transaction receipt status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TxStatus {
    /// Transaction is pending in mempool
    Pending,

    /// Transaction is included in a block
    Included,

    /// Transaction is confirmed with required confirmations
    Confirmed,

    /// Transaction failed
    Failed,
}

/// EVM transaction information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvmTransaction {
    /// Transaction hash
    pub tx_hash: H256,

    /// Block number (if included)
    pub block_number: Option<U64>,

    /// Transaction status
    pub status: TxStatus,

    /// Gas used
    pub gas_used: Option<U256>,

    /// Effective gas price
    pub effective_gas_price: Option<U256>,

    /// Number of confirmations
    pub confirmations: u64,
}

/// Settlement transaction request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementRequest {
    /// Order ID to settle
    pub order_id: String,

    /// User address (0x-prefixed)
    pub user_address: String,

    /// Market ID
    pub market_id: u64,

    /// Settlement amount (in base token)
    pub amount: String,

    /// Side (buy/sell)
    pub side: String,

    /// Price at settlement
    pub price: String,
}

/// Settlement transaction response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementResponse {
    /// Transaction hash
    pub tx_hash: String,

    /// Status
    pub status: TxStatus,

    /// Block number (if confirmed)
    pub block_number: Option<u64>,

    /// Gas used
    pub gas_used: Option<u64>,

    /// Timestamp
    pub timestamp: u64,
}

/// Chain information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainInfo {
    /// Chain ID
    pub chain_id: u64,

    /// Latest block number
    pub block_number: u64,

    /// Gas price (in wei)
    pub gas_price: U256,

    /// Base fee per gas (EIP-1559, in wei)
    pub base_fee: Option<U256>,

    /// Timestamp
    pub timestamp: u64,
}

/// Convert hex string to Address
pub fn parse_address(addr: &str) -> Result<Address, String> {
    let cleaned = addr.trim_start_matches("0x");
    cleaned
        .parse::<Address>()
        .map_err(|e| format!("Invalid address: {}", e))
}

/// Convert Address to hex string with 0x prefix
pub fn address_to_hex(addr: &Address) -> String {
    format!("0x{:x}", addr)
}

/// Convert U256 to string (for JSON serialization)
pub fn u256_to_string(value: &U256) -> String {
    value.to_string()
}

/// Convert string to U256
pub fn string_to_u256(s: &str) -> Result<U256, String> {
    U256::from_dec_str(s).map_err(|e| format!("Invalid U256: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_address() {
        // Valid address without 0x prefix
        let addr = "1234567890123456789012345678901234567890";
        assert!(parse_address(addr).is_ok());

        // Valid address with 0x prefix
        let addr_with_prefix = "0x1234567890123456789012345678901234567890";
        assert!(parse_address(addr_with_prefix).is_ok());

        // Invalid address (too short)
        let invalid = "0x123";
        assert!(parse_address(invalid).is_err());
    }

    #[test]
    fn test_address_to_hex() {
        let addr = parse_address("0x1234567890123456789012345678901234567890").unwrap();
        let hex = address_to_hex(&addr);
        assert!(hex.starts_with("0x"));
        assert_eq!(hex.len(), 42); // 0x + 40 hex chars
    }

    #[test]
    fn test_u256_conversion() {
        let value = U256::from(1000000);
        let s = u256_to_string(&value);
        assert_eq!(s, "1000000");

        let parsed = string_to_u256(&s).unwrap();
        assert_eq!(parsed, value);
    }

    #[test]
    fn test_tx_status() {
        let status = TxStatus::Pending;
        assert_eq!(status, TxStatus::Pending);

        let json = serde_json::to_string(&status).unwrap();
        let deserialized: TxStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, status);
    }
}
