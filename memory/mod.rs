//! 高性能内存管理系统
//!
//! 基于bumpalo arenas的订单对象生命周期管理

pub mod advanced_memory_pool;
pub mod bumpalo_arenas;
pub mod lifecycle_manager;
pub mod memory_pool;

pub use advanced_memory_pool::*;
pub use bumpalo_arenas::*;
pub use lifecycle_manager::*;
pub use memory_pool::*;
