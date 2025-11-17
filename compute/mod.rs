//! SIMD向量化计算模块
//!
//! 实现高性能的SIMD向量化价格计算和订单簿操作

pub mod order_book_operations;
pub mod price_calculator;
pub mod simd_order_matching;
pub mod simd_vectorization;

pub use order_book_operations::*;
pub use price_calculator::*;
pub use simd_order_matching::*;
pub use simd_vectorization::*;
