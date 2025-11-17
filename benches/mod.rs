//! 性能基准测试模块

pub mod database_operations;
pub mod memory_management;
pub mod network_processing;
pub mod order_matching;
pub mod order_processing;

use criterion::{criterion_group, criterion_main, Criterion};

criterion_group!(
    benches,
    order_processing::bench_order_processing,
    order_matching::bench_order_matching,
    memory_management::bench_memory_management,
    network_processing::bench_network_processing,
    database_operations::bench_database_operations
);

criterion_main!(benches);
