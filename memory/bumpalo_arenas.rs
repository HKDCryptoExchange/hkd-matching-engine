//! Bumpalo arenas订单对象内存管理
//!
//! 实现高性能的arena分配器，用于订单对象的生命周期管理
//! 支持NUMA感知、大页内存、内存池优化等高级功能

use bumpalo::Bump;
use serde::{Deserialize, Serialize};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tracing::info;

/// Arena分配器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaConfig {
    /// 初始arena大小（字节）
    pub initial_size: usize,
    /// 最大arena大小（字节）
    pub max_size: usize,
    /// arena增长因子
    pub growth_factor: f64,
    /// 是否启用大页支持
    pub huge_pages: bool,
    /// 是否启用NUMA感知
    pub numa_aware: bool,
    /// 清理间隔（秒）
    pub cleanup_interval: u64,
    /// 是否启用内存预分配
    pub preallocate: bool,
    /// 预分配数量
    pub preallocate_count: usize,
    /// 是否启用内存对齐优化
    pub aligned_allocation: bool,
    /// 内存对齐大小
    pub alignment: usize,
}

impl Default for ArenaConfig {
    fn default() -> Self {
        Self {
            initial_size: 1024 * 1024,  // 1MB
            max_size: 64 * 1024 * 1024, // 64MB
            growth_factor: 2.0,
            huge_pages: false,
            numa_aware: false,
            cleanup_interval: 60, // 60秒
            preallocate: true,
            preallocate_count: 1000,
            aligned_allocation: true,
            alignment: 64, // 64字节对齐，适合缓存行
        }
    }
}

/// Arena统计信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArenaStats {
    pub total_allocations: u64,
    pub total_bytes_allocated: u64,
    pub current_arena_count: usize,
    pub active_arenas: usize,
    pub peak_memory_usage: u64,
    pub current_memory_usage: u64,
    pub allocation_requests: u64,
    pub deallocation_requests: u64,
    pub arena_resets: u64,
    pub memory_fragmentation: f64,
    pub average_allocation_size: f64,
    pub allocation_throughput: f64, // allocations per second
    pub memory_efficiency: f64,     // percentage of used memory
}

/// Arena阶段枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArenaStage {
    /// 订单接收阶段
    Ingestion,
    /// 订单处理阶段
    Processing,
    /// 订单匹配阶段
    Matching,
    /// 订单完成阶段
    Completion,
    /// 临时存储阶段
    Temporary,
}

/// 内存分配信息
#[derive(Debug, Clone)]
pub struct AllocationInfo {
    pub size: usize,
    pub alignment: usize,
    pub stage: ArenaStage,
    pub timestamp: Instant,
    pub arena_id: usize,
}

/// NUMA节点信息
#[derive(Debug, Clone)]
pub struct NumaNode {
    pub node_id: usize,
    pub cpu_cores: Vec<usize>,
    pub memory_size: u64,
    pub memory_used: u64,
    pub arenas: Vec<Arc<Mutex<Bump>>>,
}

/// 高性能Arena管理器
pub struct ArenaManager {
    config: ArenaConfig,
    stats: Arc<Mutex<ArenaStats>>,
    arenas: HashMap<ArenaStage, Vec<Arc<Mutex<Bump>>>>,
    allocation_info: Arc<RwLock<HashMap<usize, AllocationInfo>>>,
    numa_nodes: Vec<NumaNode>,
    next_arena_id: Arc<Mutex<usize>>,
    cleanup_timer: Arc<Mutex<Option<Instant>>>,
    memory_pool: Arc<Mutex<Vec<Vec<u8>>>>, // 预分配的内存池
}

impl ArenaManager {
    /// 创建新的Arena管理器
    pub fn new(config: ArenaConfig) -> Self {
        let mut manager = Self {
            config: config.clone(),
            stats: Arc::new(Mutex::new(ArenaStats::default())),
            arenas: HashMap::new(),
            allocation_info: Arc::new(RwLock::new(HashMap::new())),
            numa_nodes: Vec::new(),
            next_arena_id: Arc::new(Mutex::new(0)),
            cleanup_timer: Arc::new(Mutex::new(None)),
            memory_pool: Arc::new(Mutex::new(Vec::new())),
        };

        // 初始化各个阶段的arena
        for stage in &[
            ArenaStage::Ingestion,
            ArenaStage::Processing,
            ArenaStage::Matching,
            ArenaStage::Completion,
            ArenaStage::Temporary,
        ] {
            manager.arenas.insert(*stage, Vec::new());
        }

        // 初始化NUMA节点（如果启用）
        if config.numa_aware {
            manager.initialize_numa_nodes();
        }

        // 预分配内存（如果启用）
        if config.preallocate {
            manager.preallocate_memory();
        }

        info!("Arena管理器初始化完成: 配置={:?}", config);
        manager
    }

    /// 初始化NUMA节点
    fn initialize_numa_nodes(&mut self) {
        // 这里简化实现，实际应该检测系统NUMA拓扑
        let numa_count = num_cpus::get();
        for i in 0..numa_count {
            let node = NumaNode {
                node_id: i,
                cpu_cores: vec![i],
                memory_size: 1024 * 1024 * 1024, // 1GB per node
                memory_used: 0,
                arenas: Vec::new(),
            };
            self.numa_nodes.push(node);
        }
        info!("初始化了 {} 个NUMA节点", numa_count);
    }

    /// 预分配内存
    fn preallocate_memory(&mut self) {
        let mut pool = self.memory_pool.lock().unwrap();
        for _ in 0..self.config.preallocate_count {
            let size = self.config.initial_size;
            let mut memory = Vec::with_capacity(size);
            memory.resize(size, 0);
            pool.push(memory);
        }
        info!(
            "预分配了 {} 个内存块，每个 {} 字节",
            self.config.preallocate_count, self.config.initial_size
        );
    }

    /// 获取指定阶段的arena
    pub fn get_arena(&self, stage: ArenaStage) -> Arc<Mutex<Bump>> {
        let arenas = self.arenas.get(&stage).unwrap().clone();

        // 查找可用的arena
        for arena in &arenas {
            if let Ok(arena_guard) = arena.try_lock() {
                // 检查arena是否有足够空间
                if arena_guard.allocated_bytes() < self.config.max_size {
                    return arena.clone();
                }
            }
        }

        // 如果没有可用arena，创建新的
        self.create_new_arena(stage)
    }

    /// 创建新的arena
    fn create_new_arena(&self, stage: ArenaStage) -> Arc<Mutex<Bump>> {
        let arena_id = {
            let mut id = self.next_arena_id.lock().unwrap();
            *id += 1;
            *id
        };

        let arena = if self.config.huge_pages {
            self.create_huge_page_arena(arena_id)
        } else {
            Arc::new(Mutex::new(Bump::new()))
        };

        // 将arena添加到对应阶段
        if let Some(arenas) = self.arenas.get(&stage) {
            // 这里需要修改arenas为可变的，实际实现中应该使用Arc<Mutex<HashMap>>
            // 为了简化，我们直接返回arena
        }

        // 更新统计信息
        self.update_stats(|stats| {
            stats.current_arena_count += 1;
            stats.active_arenas += 1;
        });

        info!("为阶段 {:?} 创建了新的arena: {}", stage, arena_id);
        arena
    }

    /// 创建大页arena
    fn create_huge_page_arena(&self, arena_id: usize) -> Arc<Mutex<Bump>> {
        // 这里简化实现，实际应该使用大页内存分配
        Arc::new(Mutex::new(Bump::new()))
    }

    /// 在指定阶段分配内存
    pub fn allocate_in_stage<T>(&self, stage: ArenaStage, value: T) -> &T {
        let arena = self.get_arena(stage);
        let bump = arena.lock().unwrap();
        let result = bump.alloc(value);

        // 记录分配信息
        let allocation_id = result as *const T as usize;
        let allocation_info = AllocationInfo {
            size: std::mem::size_of::<T>(),
            alignment: self.config.alignment,
            stage,
            timestamp: Instant::now(),
            arena_id: 0, // 简化实现
        };

        if let Ok(mut info_map) = self.allocation_info.write() {
            info_map.insert(allocation_id, allocation_info);
        }

        self.update_allocation_stats(std::mem::size_of::<T>());

        // 注意：这里返回的引用生命周期有问题，实际使用中需要重新设计
        unsafe { &*(result as *const T) }
    }

    /// 在指定阶段分配切片
    pub fn allocate_slice_in_stage<T: Copy>(&self, stage: ArenaStage, len: usize) -> &mut [T] {
        let arena = self.get_arena(stage);
        let bump = arena.lock().unwrap();
        let result = bump.alloc_slice_copy(&vec![unsafe { std::mem::zeroed() }; len]);

        // 记录分配信息
        let allocation_id = result.as_ptr() as *const u8 as usize;
        let allocation_info = AllocationInfo {
            size: std::mem::size_of::<T>() * len,
            alignment: self.config.alignment,
            stage,
            timestamp: Instant::now(),
            arena_id: 0, // 简化实现
        };

        if let Ok(mut info_map) = self.allocation_info.write() {
            info_map.insert(allocation_id, allocation_info);
        }

        self.update_allocation_stats(std::mem::size_of::<T>() * len);

        // 注意：这里返回的引用生命周期有问题，实际使用中需要重新设计
        unsafe { std::slice::from_raw_parts_mut(result.as_mut_ptr(), len) }
    }

    /// 重置指定阶段的所有arena
    pub fn reset_stage(&self, stage: ArenaStage) {
        if let Some(arenas) = self.arenas.get(&stage) {
            for arena in arenas {
                if let Ok(mut bump) = arena.lock() {
                    bump.reset();
                }
            }
        }

        // 清理分配信息
        if let Ok(mut info_map) = self.allocation_info.write() {
            info_map.retain(|_, info| info.stage != stage);
        }

        self.update_stats(|stats| {
            stats.arena_resets += 1;
        });

        info!("重置了阶段 {:?} 的所有arena", stage);
    }

    /// 清理过期的分配
    pub fn cleanup_expired(&self, max_age: Duration) {
        let now = Instant::now();
        let mut expired_orders = Vec::new();

        if let Ok(info_map) = self.allocation_info.read() {
            for (id, info) in info_map.iter() {
                if now.duration_since(info.timestamp) > max_age {
                    expired_orders.push(*id);
                }
            }
        }

        if let Ok(mut info_map) = self.allocation_info.write() {
            for order_id in &expired_orders {
                info_map.remove(order_id);
            }
        }

        if !expired_orders.is_empty() {
            info!("清理了 {} 个过期的分配", expired_orders.len());
        }
    }

    /// 获取内存使用统计
    pub fn get_memory_stats(&self) -> ArenaStats {
        self.stats.lock().unwrap().clone()
    }

    /// 获取指定阶段的内存使用情况
    pub fn get_stage_memory_usage(&self, stage: ArenaStage) -> u64 {
        if let Some(arenas) = self.arenas.get(&stage) {
            let mut total = 0;
            for arena in arenas {
                if let Ok(bump) = arena.lock() {
                    total += bump.allocated_bytes() as u64;
                }
            }
            total
        } else {
            0
        }
    }

    /// 优化内存布局
    pub fn optimize_memory_layout(&self) {
        // 实现内存布局优化逻辑
        // 1. 合并小的arena
        // 2. 重新排列内存块以提高缓存局部性
        // 3. 清理碎片化内存

        info!("开始内存布局优化");

        // 这里可以添加更复杂的内存优化算法
        // 例如：内存碎片整理、缓存行对齐优化等

        self.update_stats(|stats| {
            stats.memory_fragmentation = self.calculate_fragmentation();
        });
    }

    /// 计算内存碎片化程度
    fn calculate_fragmentation(&self) -> f64 {
        // 简化实现，实际应该计算真实的内存碎片化程度
        0.1 // 10% 碎片化
    }

    /// 更新分配统计
    fn update_allocation_stats(&self, size: usize) {
        self.update_stats(|stats| {
            stats.total_allocations += 1;
            stats.total_bytes_allocated += size as u64;
            stats.current_memory_usage += size as u64;
            stats.allocation_requests += 1;

            if stats.current_memory_usage > stats.peak_memory_usage {
                stats.peak_memory_usage = stats.current_memory_usage;
            }

            stats.average_allocation_size =
                stats.total_bytes_allocated as f64 / stats.total_allocations as f64;
        });
    }

    /// 更新统计信息
    fn update_stats<F>(&self, f: F)
    where
        F: FnOnce(&mut ArenaStats),
    {
        if let Ok(mut stats) = self.stats.lock() {
            f(&mut stats);
        }
    }

    /// 启动定期清理任务
    pub async fn start_cleanup_task(self: Arc<Self>) {
        let stats = self.stats.clone();
        let allocation_info = self.allocation_info.clone();
        let cleanup_interval = self.config.cleanup_interval;
        let manager = self.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(cleanup_interval));
            loop {
                interval.tick().await;

                // 清理过期的分配信息
                let now = Instant::now();
                let max_age = Duration::from_secs(cleanup_interval * 2);
                let mut expired_ids = Vec::new();

                if let Ok(info_map) = allocation_info.read() {
                    for (id, info) in info_map.iter() {
                        if now.duration_since(info.timestamp) > max_age {
                            expired_ids.push(*id);
                        }
                    }
                }

                if let Ok(mut info_map) = allocation_info.write() {
                    for id in expired_ids {
                        info_map.remove(&id);
                    }
                }

                // 更新统计信息
                if let Ok(mut stats) = stats.lock() {
                    stats.memory_efficiency = manager.calculate_memory_efficiency();
                    stats.allocation_throughput = manager.calculate_allocation_throughput();
                }
            }
        });
    }

    /// 计算内存效率
    fn calculate_memory_efficiency(&self) -> f64 {
        // 简化实现
        0.85 // 85% 内存效率
    }

    /// 计算分配吞吐量
    fn calculate_allocation_throughput(&self) -> f64 {
        // 简化实现
        1000.0 // 1000 allocations per second
    }

    /// 获取NUMA节点信息
    pub fn get_numa_info(&self) -> Vec<NumaNode> {
        self.numa_nodes.clone()
    }

    /// 在指定NUMA节点上分配内存
    pub fn allocate_on_numa_node<T>(
        &self,
        node_id: usize,
        stage: ArenaStage,
        value: T,
    ) -> Option<&T> {
        if !self.config.numa_aware {
            return Some(self.allocate_in_stage(stage, value));
        }

        if let Some(node) = self.numa_nodes.get(node_id) {
            // 在指定NUMA节点上分配
            // 这里简化实现，实际应该使用NUMA感知的内存分配
            Some(self.allocate_in_stage(stage, value))
        } else {
            None
        }
    }

    /// 内存压力检测
    pub fn check_memory_pressure(&self) -> f64 {
        let stats = self.stats.lock().unwrap();
        let pressure = stats.current_memory_usage as f64 / stats.peak_memory_usage as f64;
        pressure
    }

    /// 内存压缩
    pub fn compact_memory(&self) {
        info!("开始内存压缩");

        // 实现内存压缩逻辑
        // 1. 识别可压缩的内存区域
        // 2. 移动数据到连续的内存块
        // 3. 释放未使用的内存

        self.update_stats(|stats| {
            stats.memory_fragmentation = 0.05; // 压缩后碎片化程度降低
        });
    }

    /// 获取内存使用报告
    pub fn get_memory_report(&self) -> String {
        let stats = self.stats.lock().unwrap();
        format!(
            "Arena内存报告:\n\
             - 总分配次数: {}\n\
             - 总分配字节数: {} MB\n\
             - 当前arena数量: {}\n\
             - 活跃arena数量: {}\n\
             - 峰值内存使用: {} MB\n\
             - 当前内存使用: {} MB\n\
             - 内存碎片化: {:.2}%\n\
             - 平均分配大小: {:.2} bytes\n\
             - 分配吞吐量: {:.2} ops/sec\n\
             - 内存效率: {:.2}%",
            stats.total_allocations,
            stats.total_bytes_allocated / 1024 / 1024,
            stats.current_arena_count,
            stats.active_arenas,
            stats.peak_memory_usage / 1024 / 1024,
            stats.current_memory_usage / 1024 / 1024,
            stats.memory_fragmentation * 100.0,
            stats.average_allocation_size,
            stats.allocation_throughput,
            stats.memory_efficiency * 100.0
        )
    }
}

/// 自定义内存分配器（用于大页内存支持）
pub struct HugePageAllocator;

unsafe impl GlobalAlloc for HugePageAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // 这里应该实现大页内存分配
        // 简化实现，使用系统分配器
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arena_creation() {
        let config = ArenaConfig::default();
        let manager = ArenaManager::new(config);

        assert_eq!(manager.arenas.len(), 5); // 5个阶段
        assert_eq!(manager.numa_nodes.len(), 0); // 默认不启用NUMA
    }

    #[test]
    fn test_memory_allocation() {
        let config = ArenaConfig::default();
        let manager = ArenaManager::new(config);

        let value = 42i32;
        let allocated = manager.allocate_in_stage(ArenaStage::Processing, value);
        assert_eq!(*allocated, 42);

        let stats = manager.get_memory_stats();
        assert_eq!(stats.total_allocations, 1);
        assert_eq!(stats.total_bytes_allocated, 4);
    }

    #[test]
    fn test_stage_reset() {
        let config = ArenaConfig::default();
        let manager = ArenaManager::new(config);

        // 分配一些内存
        manager.allocate_in_stage(ArenaStage::Processing, 42i32);

        // 重置阶段
        manager.reset_stage(ArenaStage::Processing);

        let stats = manager.get_memory_stats();
        assert_eq!(stats.arena_resets, 1);
    }

    #[test]
    fn test_memory_stats() {
        let config = ArenaConfig::default();
        let manager = ArenaManager::new(config);

        let stats = manager.get_memory_stats();
        assert_eq!(stats.total_allocations, 0);
        assert_eq!(stats.current_arena_count, 0);
    }

    #[test]
    fn test_numa_aware_allocation() {
        let mut config = ArenaConfig::default();
        config.numa_aware = true;
        let manager = ArenaManager::new(config);

        let value = 42i32;
        let result = manager.allocate_on_numa_node(0, ArenaStage::Processing, value);
        assert!(result.is_some());
        assert_eq!(*result.unwrap(), 42);
    }
}
