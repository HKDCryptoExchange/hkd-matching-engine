//! 网络处理性能基准测试

use criterion::{black_box, criterion_group, BenchmarkId, Criterion, Throughput};
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

/// 网络包结构
#[derive(Debug, Clone)]
struct NetworkPacket {
    data: Vec<u8>,
    src_addr: SocketAddr,
    dst_addr: SocketAddr,
    timestamp: u64,
    protocol: u8,
}

impl NetworkPacket {
    fn new(data: Vec<u8>, src_addr: SocketAddr, dst_addr: SocketAddr) -> Self {
        Self {
            data,
            src_addr,
            dst_addr,
            timestamp: current_time_millis(),
            protocol: 0,
        }
    }

    fn size(&self) -> usize {
        self.data.len()
    }
}

/// 网络包处理器
#[derive(Debug)]
struct PacketProcessor {
    queue: VecDeque<NetworkPacket>,
    max_queue_size: usize,
    processed_count: u64,
    total_bytes: u64,
}

impl PacketProcessor {
    fn new(max_queue_size: usize) -> Self {
        Self {
            queue: VecDeque::with_capacity(max_queue_size),
            max_queue_size,
            processed_count: 0,
            total_bytes: 0,
        }
    }

    fn enqueue(&mut self, packet: NetworkPacket) -> bool {
        if self.queue.len() >= self.max_queue_size {
            return false;
        }

        self.queue.push_back(packet);
        true
    }

    fn process_packet(&mut self, packet: &NetworkPacket) -> bool {
        // 模拟包处理逻辑
        if packet.data.is_empty() {
            return false;
        }

        // 模拟协议解析
        let _protocol = packet.data[0];
        let _payload = &packet.data[1..];

        // 模拟业务逻辑处理
        let _result = packet
            .data
            .iter()
            .fold(0u64, |acc, &x| acc.wrapping_add(x as u64));

        self.processed_count += 1;
        self.total_bytes += packet.size() as u64;

        true
    }

    fn process_queue(&mut self) -> usize {
        let mut processed = 0;

        while let Some(packet) = self.queue.pop_front() {
            if self.process_packet(&packet) {
                processed += 1;
            }
        }

        processed
    }

    fn get_stats(&self) -> (u64, u64) {
        (self.processed_count, self.total_bytes)
    }
}

/// 网络缓冲区
#[derive(Debug)]
struct NetworkBuffer {
    buffer: Vec<u8>,
    read_pos: usize,
    write_pos: usize,
    capacity: usize,
}

impl NetworkBuffer {
    fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![0u8; capacity],
            read_pos: 0,
            write_pos: 0,
            capacity,
        }
    }

    fn write(&mut self, data: &[u8]) -> usize {
        let available = self.capacity - self.write_pos;
        let to_write = data.len().min(available);

        if to_write > 0 {
            self.buffer[self.write_pos..self.write_pos + to_write]
                .copy_from_slice(&data[..to_write]);
            self.write_pos += to_write;
        }

        to_write
    }

    fn read(&mut self, data: &mut [u8]) -> usize {
        let available = self.write_pos - self.read_pos;
        let to_read = data.len().min(available);

        if to_read > 0 {
            data[..to_read].copy_from_slice(&self.buffer[self.read_pos..self.read_pos + to_read]);
            self.read_pos += to_read;
        }

        to_read
    }

    fn available_read(&self) -> usize {
        self.write_pos - self.read_pos
    }

    fn available_write(&self) -> usize {
        self.capacity - self.write_pos
    }

    fn compact(&mut self) {
        if self.read_pos > 0 {
            let data_len = self.write_pos - self.read_pos;
            if data_len > 0 {
                self.buffer.copy_within(self.read_pos..self.write_pos, 0);
            }
            self.write_pos = data_len;
            self.read_pos = 0;
        }
    }
}

/// 网络包处理基准测试
pub fn bench_packet_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_processing");

    for packet_count in [100, 1000, 10000, 100000].iter() {
        group.throughput(Throughput::Elements(*packet_count as u64));

        group.bench_with_input(
            BenchmarkId::new("process_packets", packet_count),
            packet_count,
            |b, &packet_count| {
                // 准备测试数据
                let packets = create_test_packets(*packet_count);

                b.iter(|| {
                    let mut processor = PacketProcessor::new(100000);
                    let mut processed = 0;

                    for packet in &packets {
                        if processor.enqueue(packet.clone()) {
                            processed += 1;
                        }
                    }

                    let queue_processed = processor.process_queue();
                    black_box((processed, queue_processed));
                });
            },
        );
    }

    group.finish();
}

/// 网络缓冲区基准测试
pub fn bench_network_buffer(c: &mut Criterion) {
    let mut group = c.benchmark_group("network_buffer");

    for buffer_size in [1024, 4096, 16384, 65536].iter() {
        group.throughput(Throughput::Bytes(*buffer_size as u64));

        group.bench_with_input(
            BenchmarkId::new("buffer_operations", buffer_size),
            buffer_size,
            |b, &buffer_size| {
                b.iter(|| {
                    let mut buffer = NetworkBuffer::new(*buffer_size);
                    let test_data = vec![0x42u8; *buffer_size / 2];
                    let mut read_data = vec![0u8; *buffer_size / 2];

                    // 写入数据
                    let written = buffer.write(&test_data);
                    black_box(written);

                    // 读取数据
                    let read = buffer.read(&mut read_data);
                    black_box(read);

                    // 压缩缓冲区
                    buffer.compact();
                    black_box(buffer.available_write());
                });
            },
        );
    }

    group.finish();
}

/// 网络包解析基准测试
pub fn bench_packet_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_parsing");

    for packet_size in [64, 256, 1024, 4096].iter() {
        group.throughput(Throughput::Elements(1000));

        group.bench_with_input(
            BenchmarkId::new("parse_packets", packet_size),
            packet_size,
            |b, &packet_size| {
                let packets = create_test_packets_with_size(1000, *packet_size);

                b.iter(|| {
                    let mut total_protocols = 0;
                    let mut total_payloads = 0;

                    for packet in &packets {
                        if packet.data.len() > 0 {
                            let protocol = packet.data[0];
                            let payload_len = packet.data.len() - 1;

                            total_protocols += protocol as u64;
                            total_payloads += payload_len as u64;
                        }
                    }

                    black_box((total_protocols, total_payloads));
                });
            },
        );
    }

    group.finish();
}

/// 网络包路由基准测试
pub fn bench_packet_routing(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_routing");

    #[derive(Debug)]
    struct RouteTable {
        routes: Vec<(IpAddr, u8, IpAddr)>,
    }

    impl RouteTable {
        fn new() -> Self {
            let mut routes = Vec::new();

            // 添加一些测试路由
            for i in 0..1000 {
                let network = IpAddr::V4(Ipv4Addr::new(192, 168, (i / 256) as u8, (i % 256) as u8));
                let prefix_len = 24;
                let gateway = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));

                routes.push((network, prefix_len, gateway));
            }

            Self { routes }
        }

        fn route(&self, dest: IpAddr) -> Option<IpAddr> {
            for (network, prefix_len, gateway) in &self.routes {
                if self.matches_network(dest, *network, *prefix_len) {
                    return Some(*gateway);
                }
            }
            None
        }

        fn matches_network(&self, ip: IpAddr, network: IpAddr, prefix_len: u8) -> bool {
            match (ip, network) {
                (IpAddr::V4(ip), IpAddr::V4(net)) => {
                    let ip_u32 = u32::from(ip);
                    let net_u32 = u32::from(net);
                    let mask = if prefix_len == 0 {
                        0
                    } else {
                        !((1u32 << (32 - prefix_len)) - 1)
                    };

                    (ip_u32 & mask) == (net_u32 & mask)
                },
                _ => false,
            }
        }
    }

    group.throughput(Throughput::Elements(10000));

    group.bench_function("route_packets", |b| {
        let route_table = RouteTable::new();
        let test_ips = create_test_ips(10000);

        b.iter(|| {
            let mut routed_count = 0;

            for ip in &test_ips {
                if let Some(_gateway) = route_table.route(*ip) {
                    routed_count += 1;
                }
            }

            black_box(routed_count);
        });
    });

    group.finish();
}

/// 并发网络处理基准测试
pub fn bench_concurrent_network_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_network_processing");

    for thread_count in [1, 2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::new("concurrent_processing", thread_count),
            thread_count,
            |b, &thread_count| {
                b.iter(|| {
                    let packets = Arc::new(create_test_packets(10000));
                    let mut handles = Vec::new();

                    for _ in 0..thread_count {
                        let packets = packets.clone();
                        let handle = std::thread::spawn(move || {
                            let mut processor = PacketProcessor::new(10000);
                            let mut processed = 0;

                            for packet in packets.iter() {
                                if processor.enqueue(packet.clone()) {
                                    processed += 1;
                                }
                            }

                            processor.process_queue();
                            processor.get_stats()
                        });

                        handles.push(handle);
                    }

                    let total_stats: (u64, u64) = handles
                        .into_iter()
                        .map(|h| h.join().unwrap())
                        .fold((0, 0), |(acc_count, acc_bytes), (count, bytes)| {
                            (acc_count + count, acc_bytes + bytes)
                        });

                    black_box(total_stats);
                });
            },
        );
    }

    group.finish();
}

/// 网络包过滤基准测试
pub fn bench_packet_filtering(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_filtering");

    group.throughput(Throughput::Elements(10000));

    group.bench_function("filter_packets", |b| {
        let packets = create_test_packets(10000);

        b.iter(|| {
            let mut filtered_count = 0;
            let target_port = 8080;

            for packet in &packets {
                // 模拟端口过滤
                if packet.dst_addr.port() == target_port {
                    filtered_count += 1;
                }
            }

            black_box(filtered_count);
        });
    });

    group.finish();
}

/// 网络包聚合基准测试
pub fn bench_packet_aggregation(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_aggregation");

    group.throughput(Throughput::Elements(10000));

    group.bench_function("aggregate_packets", |b| {
        let packets = create_test_packets(10000);

        b.iter(|| {
            let mut aggregated_data = Vec::new();
            let mut total_size = 0;

            for packet in &packets {
                aggregated_data.extend_from_slice(&packet.data);
                total_size += packet.size();
            }

            black_box((aggregated_data.len(), total_size));
        });
    });

    group.finish();
}

/// 创建测试网络包
fn create_test_packets(count: usize) -> Vec<NetworkPacket> {
    let mut packets = Vec::with_capacity(count);

    for i in 0..count {
        let data = vec![0x42u8; 64 + (i % 10) * 64]; // 64, 128, 192, ..., 640 bytes
        let src_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)), 8080);
        let dst_addr = SocketAddr::new(
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 2)),
            8080 + (i % 100) as u16,
        );

        packets.push(NetworkPacket::new(data, src_addr, dst_addr));
    }

    packets
}

/// 创建指定大小的测试网络包
fn create_test_packets_with_size(count: usize, size: usize) -> Vec<NetworkPacket> {
    let mut packets = Vec::with_capacity(count);

    for i in 0..count {
        let data = vec![0x42u8; size];
        let src_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)), 8080);
        let dst_addr = SocketAddr::new(
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 2)),
            8080 + (i % 100) as u16,
        );

        packets.push(NetworkPacket::new(data, src_addr, dst_addr));
    }

    packets
}

/// 创建测试IP地址
fn create_test_ips(count: usize) -> Vec<IpAddr> {
    (0..count)
        .map(|i| IpAddr::V4(Ipv4Addr::new(192, 168, (i / 256) as u8, (i % 256) as u8)))
        .collect()
}

/// 辅助函数
fn current_time_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

criterion_group!(
    network_processing_benches,
    bench_packet_processing,
    bench_network_buffer,
    bench_packet_parsing,
    bench_packet_routing,
    bench_concurrent_network_processing,
    bench_packet_filtering,
    bench_packet_aggregation
);
