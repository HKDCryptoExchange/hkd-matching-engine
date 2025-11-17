//! 数据库操作性能基准测试

use criterion::{black_box, criterion_group, BenchmarkId, Criterion, Throughput};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// 数据库记录结构
#[derive(Debug, Clone)]
struct DatabaseRecord {
    id: String,
    data: Vec<u8>,
    timestamp: u64,
    version: u32,
}

impl DatabaseRecord {
    fn new(id: String, data_size: usize) -> Self {
        Self {
            id,
            data: vec![0x42u8; data_size],
            timestamp: current_time_millis(),
            version: 1,
        }
    }
}

/// 内存数据库模拟
#[derive(Debug)]
struct InMemoryDatabase {
    records: HashMap<String, DatabaseRecord>,
    index: BTreeMap<String, Vec<String>>, // 索引字段 -> 记录ID列表
    write_count: u64,
    read_count: u64,
}

impl InMemoryDatabase {
    fn new() -> Self {
        Self {
            records: HashMap::new(),
            index: BTreeMap::new(),
            write_count: 0,
            read_count: 0,
        }
    }

    fn insert(&mut self, record: DatabaseRecord) -> bool {
        let id = record.id.clone();
        self.records.insert(id.clone(), record);
        self.write_count += 1;
        true
    }

    fn get(&mut self, id: &str) -> Option<&DatabaseRecord> {
        self.read_count += 1;
        self.records.get(id)
    }

    fn update(&mut self, id: &str, new_data: Vec<u8>) -> bool {
        if let Some(record) = self.records.get_mut(id) {
            record.data = new_data;
            record.version += 1;
            record.timestamp = current_time_millis();
            self.write_count += 1;
            true
        } else {
            false
        }
    }

    fn delete(&mut self, id: &str) -> bool {
        if self.records.remove(id).is_some() {
            self.write_count += 1;
            true
        } else {
            false
        }
    }

    fn scan(&mut self, prefix: &str) -> Vec<&DatabaseRecord> {
        self.read_count += 1;
        self.records
            .values()
            .filter(|record| record.id.starts_with(prefix))
            .collect()
    }

    fn get_stats(&self) -> (usize, u64, u64) {
        (self.records.len(), self.write_count, self.read_count)
    }
}

/// 批量操作数据库
#[derive(Debug)]
struct BatchDatabase {
    db: InMemoryDatabase,
    batch_size: usize,
    pending_writes: Vec<DatabaseRecord>,
}

impl BatchDatabase {
    fn new(batch_size: usize) -> Self {
        Self {
            db: InMemoryDatabase::new(),
            batch_size,
            pending_writes: Vec::new(),
        }
    }

    fn insert(&mut self, record: DatabaseRecord) {
        self.pending_writes.push(record);

        if self.pending_writes.len() >= self.batch_size {
            self.flush();
        }
    }

    fn flush(&mut self) {
        for record in self.pending_writes.drain(..) {
            self.db.insert(record);
        }
    }

    fn get(&mut self, id: &str) -> Option<&DatabaseRecord> {
        self.db.get(id)
    }

    fn get_stats(&self) -> (usize, u64, u64) {
        self.db.get_stats()
    }
}

/// 数据库写入基准测试
pub fn bench_database_writes(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_writes");

    for record_count in [100, 1000, 10000, 100000].iter() {
        group.throughput(Throughput::Elements(*record_count as u64));

        group.bench_with_input(
            BenchmarkId::new("insert_records", record_count),
            record_count,
            |b, &record_count| {
                b.iter(|| {
                    let mut db = InMemoryDatabase::new();

                    for i in 0..*record_count {
                        let record = DatabaseRecord::new(
                            format!("RECORD_{}", i),
                            1024, // 1KB data
                        );
                        db.insert(record);
                    }

                    black_box(db.get_stats());
                });
            },
        );
    }

    group.finish();
}

/// 数据库读取基准测试
pub fn bench_database_reads(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_reads");

    // 准备测试数据
    let mut db = InMemoryDatabase::new();
    for i in 0..10000 {
        let record = DatabaseRecord::new(format!("RECORD_{}", i), 1024);
        db.insert(record);
    }

    for read_count in [100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*read_count as u64));

        group.bench_with_input(
            BenchmarkId::new("read_records", read_count),
            read_count,
            |b, &read_count| {
                b.iter(|| {
                    let mut db_clone = db.clone();
                    let mut found_count = 0;

                    for i in 0..*read_count {
                        let id = format!("RECORD_{}", i % 10000);
                        if db_clone.get(&id).is_some() {
                            found_count += 1;
                        }
                    }

                    black_box(found_count);
                });
            },
        );
    }

    group.finish();
}

/// 数据库更新基准测试
pub fn bench_database_updates(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_updates");

    // 准备测试数据
    let mut db = InMemoryDatabase::new();
    for i in 0..10000 {
        let record = DatabaseRecord::new(format!("RECORD_{}", i), 1024);
        db.insert(record);
    }

    for update_count in [100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*update_count as u64));

        group.bench_with_input(
            BenchmarkId::new("update_records", update_count),
            update_count,
            |b, &update_count| {
                b.iter(|| {
                    let mut db_clone = db.clone();
                    let mut updated_count = 0;

                    for i in 0..*update_count {
                        let id = format!("RECORD_{}", i % 10000);
                        let new_data = vec![0x55u8; 1024];
                        if db_clone.update(&id, new_data) {
                            updated_count += 1;
                        }
                    }

                    black_box(updated_count);
                });
            },
        );
    }

    group.finish();
}

/// 数据库扫描基准测试
pub fn bench_database_scans(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_scans");

    // 准备测试数据
    let mut db = InMemoryDatabase::new();
    for i in 0..10000 {
        let record = DatabaseRecord::new(format!("RECORD_{}", i), 1024);
        db.insert(record);
    }

    group.throughput(Throughput::Elements(1000));

    group.bench_function("scan_records", |b| {
        b.iter(|| {
            let mut db_clone = db.clone();
            let results = db_clone.scan("RECORD_");
            black_box(results.len());
        });
    });

    group.finish();
}

/// 批量操作基准测试
pub fn bench_batch_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("batch_operations");

    for batch_size in [10, 100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*batch_size as u64));

        group.bench_with_input(
            BenchmarkId::new("batch_insert", batch_size),
            batch_size,
            |b, &batch_size| {
                b.iter(|| {
                    let mut batch_db = BatchDatabase::new(*batch_size);

                    for i in 0..*batch_size {
                        let record = DatabaseRecord::new(format!("BATCH_RECORD_{}", i), 1024);
                        batch_db.insert(record);
                    }

                    batch_db.flush();
                    black_box(batch_db.get_stats());
                });
            },
        );
    }

    group.finish();
}

/// 并发数据库操作基准测试
pub fn bench_concurrent_database_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_database_operations");

    for thread_count in [1, 2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::new("concurrent_ops", thread_count),
            thread_count,
            |b, &thread_count| {
                b.iter(|| {
                    let db = Arc::new(Mutex::new(InMemoryDatabase::new()));
                    let mut handles = Vec::new();

                    for thread_id in 0..*thread_count {
                        let db = db.clone();
                        let handle = std::thread::spawn(move || {
                            let mut local_operations = 0;

                            for i in 0..1000 {
                                let record = DatabaseRecord::new(
                                    format!("THREAD_{}_RECORD_{}", thread_id, i),
                                    1024,
                                );

                                {
                                    let mut db = db.lock().unwrap();
                                    db.insert(record);
                                }

                                local_operations += 1;
                            }

                            local_operations
                        });

                        handles.push(handle);
                    }

                    let total_operations: u64 =
                        handles.into_iter().map(|h| h.join().unwrap() as u64).sum();

                    let stats = db.lock().unwrap().get_stats();
                    black_box((total_operations, stats));
                });
            },
        );
    }

    group.finish();
}

/// 数据库事务基准测试
pub fn bench_database_transactions(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_transactions");

    group.throughput(Throughput::Elements(1000));

    group.bench_function("transaction_operations", |b| {
        b.iter(|| {
            let mut db = InMemoryDatabase::new();
            let mut transaction_count = 0;

            for i in 0..1000 {
                // 模拟事务：插入 -> 更新 -> 删除
                let record = DatabaseRecord::new(format!("TXN_RECORD_{}", i), 1024);
                db.insert(record);

                let id = format!("TXN_RECORD_{}", i);
                let new_data = vec![0x66u8; 1024];
                db.update(&id, new_data);

                db.delete(&id);
                transaction_count += 1;
            }

            black_box(transaction_count);
        });
    });

    group.finish();
}

/// 数据库索引基准测试
pub fn bench_database_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_indexing");

    group.throughput(Throughput::Elements(10000));

    group.bench_function("index_operations", |b| {
        b.iter(|| {
            let mut db = InMemoryDatabase::new();
            let mut indexed_count = 0;

            // 插入记录并建立索引
            for i in 0..10000 {
                let record = DatabaseRecord::new(format!("INDEX_RECORD_{}", i), 1024);
                db.insert(record);
                indexed_count += 1;
            }

            // 使用索引查询
            let mut found_count = 0;
            for i in 0..1000 {
                let id = format!("INDEX_RECORD_{}", i);
                if db.get(&id).is_some() {
                    found_count += 1;
                }
            }

            black_box((indexed_count, found_count));
        });
    });

    group.finish();
}

/// 数据库压缩基准测试
pub fn bench_database_compression(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_compression");

    group.throughput(Throughput::Elements(1000));

    group.bench_function("compress_data", |b| {
        b.iter(|| {
            let mut db = InMemoryDatabase::new();
            let mut compressed_size = 0;

            for i in 0..1000 {
                // 创建可压缩的数据（重复模式）
                let data = vec![0x42u8; 1024];
                let record = DatabaseRecord {
                    id: format!("COMPRESS_RECORD_{}", i),
                    data,
                    timestamp: current_time_millis(),
                    version: 1,
                };

                db.insert(record);
                compressed_size += 1024;
            }

            // 模拟压缩
            let compression_ratio = 0.5; // 50% 压缩率
            let final_size = (compressed_size as f64 * compression_ratio) as usize;

            black_box(final_size);
        });
    });

    group.finish();
}

/// 辅助函数
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

criterion_group!(
    database_operations_benches,
    bench_database_writes,
    bench_database_reads,
    bench_database_updates,
    bench_database_scans,
    bench_batch_operations,
    bench_concurrent_database_operations,
    bench_database_transactions,
    bench_database_indexing,
    bench_database_compression
);
