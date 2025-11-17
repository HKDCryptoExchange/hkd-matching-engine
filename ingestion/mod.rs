//! 多源订单流摄取系统
//!
//! 基于crossbeam-channel MPMC实现的高性能订单摄取管道

pub mod flow_control;
pub mod mpmc_ingestion;
pub mod order_router;

pub use flow_control::*;
pub use mpmc_ingestion::*;
pub use order_router::*;
