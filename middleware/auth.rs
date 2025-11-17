use axum::http::StatusCode;

/// Authentication errors
#[derive(Debug)]
pub enum AuthError {
    InvalidSignature,
    TimestampExpired,
    InvalidAddress,
    MalformedSignature,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AuthError::InvalidSignature => write!(f, "Invalid signature"),
            AuthError::TimestampExpired => write!(f, "Timestamp expired (>5 minutes old)"),
            AuthError::InvalidAddress => write!(f, "Invalid EVM address"),
            AuthError::MalformedSignature => write!(f, "Malformed signature format"),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<AuthError> for (StatusCode, String) {
    fn from(err: AuthError) -> Self {
        (StatusCode::UNAUTHORIZED, err.to_string())
    }
}

/// Verify EIP-712 signature for order requests
///
/// This function performs the following checks:
/// 1. Validates timestamp is not expired (within 5 minutes)
/// 2. Constructs EIP-712 message digest
/// 3. Recovers signer address from signature
/// 4. Verifies recovered address matches expected user_id
///
/// Note: Currently returns Ok for development. Will implement full verification
/// when smart contracts are deployed.
pub fn verify_signature(
    user_id: &str,
    message_data: &str,
    signature: &str,
    timestamp: u64,
) -> Result<(), AuthError> {
    // 1. Check timestamp (防重放攻击)
    let now = chrono::Utc::now().timestamp() as u64;
    if now > timestamp + 300 {
        // 5分钟过期
        return Err(AuthError::TimestampExpired);
    }

    // 2. Validate address format
    if !user_id.starts_with("0x") || user_id.len() != 42 {
        return Err(AuthError::InvalidAddress);
    }

    // 3. Validate signature format
    if !signature.starts_with("0x") || signature.len() < 132 {
        // 65 bytes = 130 hex chars + 0x
        return Err(AuthError::MalformedSignature);
    }

    // TODO: Implement full EIP-712 verification when contracts are deployed
    // For now, we'll implement basic validation and return Ok for development

    // Placeholder for EIP-712 verification:
    // - Get domain separator from config
    // - Hash message with keccak256
    // - Compute EIP-712 digest
    // - Recover signer from signature
    // - Compare with user_id

    Ok(())
}

/// Get EIP-712 domain separator for PerpDex
///
/// Domain separator ensures signatures are only valid for this specific
/// contract and chain.
pub fn get_domain_separator() -> [u8; 32] {
    // TODO: Replace with actual contract address after deployment
    // This will be the keccak256 hash of:
    // EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)

    [0u8; 32] // Placeholder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timestamp_expiry() {
        let old_timestamp = chrono::Utc::now().timestamp() as u64 - 400; // 6+ minutes ago
        let result = verify_signature(
            "0x1234567890123456789012345678901234567890",
            "test_data",
            "0x" + &"00".repeat(65),
            old_timestamp,
        );

        assert!(matches!(result, Err(AuthError::TimestampExpired)));
    }

    #[test]
    fn test_valid_timestamp() {
        let recent_timestamp = chrono::Utc::now().timestamp() as u64 - 60; // 1 minute ago
        let result = verify_signature(
            "0x1234567890123456789012345678901234567890",
            "test_data",
            "0x" + &"00".repeat(65),
            recent_timestamp,
        );

        // Should pass timestamp check (will pass for now as full sig verification is TODO)
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_address_format() {
        let now = chrono::Utc::now().timestamp() as u64;

        // Missing 0x prefix
        let result = verify_signature(
            "1234567890123456789012345678901234567890",
            "test_data",
            "0x" + &"00".repeat(65),
            now,
        );
        assert!(matches!(result, Err(AuthError::InvalidAddress)));

        // Wrong length
        let result = verify_signature("0x1234", "test_data", "0x" + &"00".repeat(65), now);
        assert!(matches!(result, Err(AuthError::InvalidAddress)));
    }

    #[test]
    fn test_invalid_signature_format() {
        let now = chrono::Utc::now().timestamp() as u64;

        // Too short
        let result = verify_signature(
            "0x1234567890123456789012345678901234567890",
            "test_data",
            "0x1234",
            now,
        );
        assert!(matches!(result, Err(AuthError::MalformedSignature)));

        // Missing 0x prefix
        let result = verify_signature(
            "0x1234567890123456789012345678901234567890",
            "test_data",
            &"00".repeat(65),
            now,
        );
        assert!(matches!(result, Err(AuthError::MalformedSignature)));
    }
}
