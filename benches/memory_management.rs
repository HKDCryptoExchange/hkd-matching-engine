//! 内存管理性能基准测试

use criterion::{black_box, criterion_group, BenchmarkId, Criterion, Throughput};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};

/// 内存池结构
#[derive(Debug)]
struct MemoryPool {
    chunks: Vec<Vec<u8>>,
    free_chunks: Vec<usize>,
    chunk_size: usize,
    total_allocated: usize,
}

impl MemoryPool {
    fn new(chunk_size: usize, initial_capacity: usize) -> Self {
        Self {
            chunks: Vec::with_capacity(initial_capacity),
            free_chunks: Vec::new(),
            chunk_size,
            total_allocated: 0,
        }
    }

    fn allocate(&mut self, size: usize) -> Option<*mut u8> {
        if size > self.chunk_size {
            return None;
        }

        // 尝试重用空闲块
        if let Some(chunk_index) = self.free_chunks.pop() {
            if chunk_index < self.chunks.len() {
                return Some(self.chunks[chunk_index].as_mut_ptr());
            }
        }

        // 分配新块
        let mut new_chunk = vec![0u8; self.chunk_size];
        let ptr = new_chunk.as_mut_ptr();
        self.chunks.push(new_chunk);
        self.total_allocated += self.chunk_size;

        Some(ptr)
    }

    fn deallocate(&mut self, ptr: *mut u8) {
        // 查找对应的块索引
        for (index, chunk) in self.chunks.iter().enumerate() {
            if chunk.as_ptr() == ptr {
                self.free_chunks.push(index);
                return;
            }
        }
    }

    fn get_stats(&self) -> (usize, usize, usize) {
        (
            self.chunks.len(),
            self.free_chunks.len(),
            self.total_allocated,
        )
    }
}

/// 对象池结构
#[derive(Debug)]
struct ObjectPool<T> {
    objects: Vec<T>,
    free_indices: Vec<usize>,
    factory: Box<dyn Fn() -> T>,
}

impl<T> ObjectPool<T> {
    fn new<F>(factory: F, initial_capacity: usize) -> Self
    where
        F: Fn() -> T + 'static,
    {
        let mut objects = Vec::with_capacity(initial_capacity);
        let mut free_indices = Vec::new();

        for i in 0..initial_capacity {
            objects.push(factory());
            free_indices.push(i);
        }

        Self {
            objects,
            free_indices,
            factory: Box::new(factory),
        }
    }

    fn get(&mut self) -> Option<&mut T> {
        if let Some(index) = self.free_indices.pop() {
            Some(&mut self.objects[index])
        } else {
            // 池已满，创建新对象
            self.objects.push((self.factory)());
            self.objects.last_mut()
        }
    }

    fn return_object(&mut self, index: usize) {
        if index < self.objects.len() {
            self.free_indices.push(index);
        }
    }

    fn size(&self) -> usize {
        self.objects.len()
    }

    fn available(&self) -> usize {
        self.free_indices.len()
    }
}

/// 内存分配基准测试
pub fn bench_memory_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_allocation");

    // 测试不同大小的内存分配
    for size in [64, 256, 1024, 4096, 16384].iter() {
        group.throughput(Throughput::Elements(1000));

        group.bench_with_input(BenchmarkId::new("std_alloc", size), size, |b, &size| {
            b.iter(|| {
                let mut vecs = Vec::new();
                for _ in 0..1000 {
                    let vec = vec![0u8; *size];
                    black_box(&vec);
                    vecs.push(vec);
                }
                black_box(vecs);
            });
        });
    }

    group.finish();
}

/// 内存池基准测试
pub fn bench_memory_pool(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_pool");

    for chunk_size in [64, 256, 1024, 4096].iter() {
        group.throughput(Throughput::Elements(1000));

        group.bench_with_input(
            BenchmarkId::new("pool_alloc", chunk_size),
            chunk_size,
            |b, &chunk_size| {
                b.iter(|| {
                    let mut pool = MemoryPool::new(*chunk_size, 1000);
                    let mut ptrs = Vec::new();

                    for _ in 0..1000 {
                        if let Some(ptr) = pool.allocate(*chunk_size) {
                            ptrs.push(ptr);
                        }
                    }

                    // 释放一半
                    for ptr in ptrs.iter().take(500) {
                        pool.deallocate(*ptr);
                    }

                    black_box(pool.get_stats());
                });
            },
        );
    }

    group.finish();
}

/// 对象池基准测试
pub fn bench_object_pool(c: &mut Criterion) {
    let mut group = c.benchmark_group("object_pool");

    #[derive(Debug, Clone)]
    struct TestObject {
        data: Vec<u8>,
        id: u64,
    }

    impl TestObject {
        fn new() -> Self {
            Self {
                data: vec![0u8; 1024],
                id: 0,
            }
        }
    }

    group.throughput(Throughput::Elements(1000));

    group.bench_function("object_pool_usage", |b| {
        b.iter(|| {
            let mut pool = ObjectPool::new(TestObject::new, 1000);
            let mut objects = Vec::new();

            // 获取对象
            for _ in 0..1000 {
                if let Some(obj) = pool.get() {
                    obj.id = black_box(42);
                    objects.push(obj as *mut TestObject as usize);
                }
            }

            // 返回一半对象
            for &obj_ptr in objects.iter().take(500) {
                // 这里简化处理，实际应该跟踪索引
                black_box(obj_ptr);
            }

            black_box((pool.size(), pool.available()));
        });
    });

    group.finish();
}

/// 内存复制基准测试
pub fn bench_memory_copy(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_copy");

    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        group.throughput(Throughput::Bytes(*size as u64));

        group.bench_with_input(BenchmarkId::new("memcpy", size), size, |b, &size| {
            let src = vec![0u8; *size];
            let mut dst = vec![0u8; *size];

            b.iter(|| {
                dst.copy_from_slice(&src);
                black_box(&dst);
            });
        });
    }

    group.finish();
}

/// 内存清零基准测试
pub fn bench_memory_zero(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_zero");

    for size in [1024, 4096, 16384, 65536, 262144].iter() {
        group.throughput(Throughput::Bytes(*size as u64));

        group.bench_with_input(BenchmarkId::new("memset_zero", size), size, |b, &size| {
            let mut data = vec![0xFFu8; *size];

            b.iter(|| {
                data.fill(0);
                black_box(&data);
            });
        });
    }

    group.finish();
}

/// 内存碎片化基准测试
pub fn bench_memory_fragmentation(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_fragmentation");

    group.bench_function("fragmentation_test", |b| {
        b.iter(|| {
            let mut allocations = Vec::new();

            // 分配不同大小的内存块
            for i in 0..1000 {
                let size = 64 + (i % 10) * 64; // 64, 128, 192, ..., 640
                let vec = vec![0u8; size];
                allocations.push(vec);
            }

            // 释放一半（随机释放）
            for i in (0..1000).step_by(2) {
                allocations[i] = Vec::new();
            }

            // 尝试分配大块内存
            let large_allocation = vec![0u8; 10000];
            black_box(large_allocation);

            black_box(allocations.len());
        });
    });

    group.finish();
}

/// 并发内存分配基准测试
pub fn bench_concurrent_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_allocation");

    for thread_count in [1, 2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::new("concurrent_alloc", thread_count),
            thread_count,
            |b, &thread_count| {
                b.iter(|| {
                    let mut handles = Vec::new();

                    for _ in 0..*thread_count {
                        let handle = std::thread::spawn(|| {
                            let mut allocations = Vec::new();

                            for _ in 0..1000 {
                                let vec = vec![0u8; 1024];
                                allocations.push(vec);
                            }

                            allocations.len()
                        });

                        handles.push(handle);
                    }

                    let total_allocations: usize =
                        handles.into_iter().map(|h| h.join().unwrap()).sum();

                    black_box(total_allocations);
                });
            },
        );
    }

    group.finish();
}

/// 内存使用统计基准测试
pub fn bench_memory_stats(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_stats");

    group.bench_function("memory_usage_tracking", |b| {
        b.iter(|| {
            let mut total_allocated = 0;
            let mut allocation_count = 0;
            let mut allocations = Vec::new();

            for i in 0..1000 {
                let size = 64 + (i % 10) * 64;
                let vec = vec![0u8; size];
                total_allocated += vec.len();
                allocation_count += 1;
                allocations.push(vec);
            }

            let avg_size = total_allocated / allocation_count;
            black_box((total_allocated, allocation_count, avg_size));
        });
    });

    group.finish();
}

criterion_group!(
    memory_management_benches,
    bench_memory_allocation,
    bench_memory_pool,
    bench_object_pool,
    bench_memory_copy,
    bench_memory_zero,
    bench_memory_fragmentation,
    bench_concurrent_allocation,
    bench_memory_stats
);
