/// EVM (Ethereum Virtual Machine) integration module
///
/// This module provides the infrastructure for interacting with EVM-compatible blockchains
/// including Ethereum, Polygon, BSC, and other L1/L2 networks.
///
/// Components:
/// - provider: RPC connection and provider management
/// - types: EVM-related data types and conversions
/// - contract: Smart contract client for order settlement

pub mod provider;
pub mod types;
pub mod contract;

pub use provider::*;
pub use types::*;
pub use contract::*;
