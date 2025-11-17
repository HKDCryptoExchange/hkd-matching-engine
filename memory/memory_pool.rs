//! 内存池
//!
//! 实现高效的内存池管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

/// 内存池配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPoolConfig {
    pub initial_size: usize,
    pub max_size: usize,
    pub chunk_size: usize,
    pub growth_factor: f64,
    pub enabled: bool,
}

/// 内存块
#[derive(Debug, Clone)]
pub struct MemoryChunk {
    pub id: String,
    pub data: Vec<u8>,
    pub size: usize,
    pub is_allocated: bool,
}

/// 内存池
pub struct MemoryPool {
    config: MemoryPoolConfig,
    chunks: HashMap<String, MemoryChunk>,
    free_chunks: Vec<String>,
    allocated_chunks: HashMap<String, String>,
    is_running: bool,
    total_allocated: usize,
}

impl MemoryPool {
    pub fn new(config: MemoryPoolConfig) -> Self {
        Self {
            chunks: HashMap::new(),
            free_chunks: Vec::new(),
            allocated_chunks: HashMap::new(),
            is_running: false,
            total_allocated: 0,
            config,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Memory pool is already running".to_string());
        }

        self.initialize_pool()?;
        self.is_running = true;
        info!("内存池已启动");
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Memory pool is not running".to_string());
        }

        self.is_running = false;
        info!("内存池已停止");
        Ok(())
    }

    fn initialize_pool(&mut self) -> Result<(), String> {
        for i in 0..self.config.initial_size {
            let chunk_id = format!("chunk_{}", i);
            let chunk = MemoryChunk {
                id: chunk_id.clone(),
                data: vec![0; self.config.chunk_size],
                size: self.config.chunk_size,
                is_allocated: false,
            };

            self.chunks.insert(chunk_id.clone(), chunk);
            self.free_chunks.push(chunk_id);
        }

        info!("内存池初始化完成: 块数量={}", self.config.initial_size);
        Ok(())
    }

    pub fn allocate(&mut self, size: usize) -> Result<String, String> {
        if !self.is_running {
            return Err("Memory pool is not running".to_string());
        }

        if size > self.config.chunk_size {
            return Err("Requested size exceeds chunk size".to_string());
        }

        if let Some(chunk_id) = self.free_chunks.pop() {
            if let Some(chunk) = self.chunks.get_mut(&chunk_id) {
                chunk.is_allocated = true;
                self.allocated_chunks
                    .insert(chunk_id.clone(), chunk_id.clone());
                self.total_allocated += size;

                info!("分配内存块: id={}, size={}", chunk_id, size);
                Ok(chunk_id)
            } else {
                Err("Chunk not found".to_string())
            }
        } else {
            Err("No free chunks available".to_string())
        }
    }

    pub fn deallocate(&mut self, chunk_id: &str) -> Result<(), String> {
        if !self.is_running {
            return Err("Memory pool is not running".to_string());
        }

        if let Some(chunk) = self.chunks.get_mut(chunk_id) {
            if chunk.is_allocated {
                chunk.is_allocated = false;
                self.free_chunks.push(chunk_id.to_string());
                self.allocated_chunks.remove(chunk_id);
                self.total_allocated = self.total_allocated.saturating_sub(chunk.size);

                info!("释放内存块: id={}", chunk_id);
                Ok(())
            } else {
                Err("Chunk is not allocated".to_string())
            }
        } else {
            Err("Chunk not found".to_string())
        }
    }

    pub fn get_stats(&self) -> (usize, usize, usize) {
        (
            self.chunks.len(),
            self.free_chunks.len(),
            self.total_allocated,
        )
    }
}

impl Default for MemoryPool {
    fn default() -> Self {
        Self::new(MemoryPoolConfig {
            initial_size: 1000,
            max_size: 10000,
            chunk_size: 1024,
            growth_factor: 1.5,
            enabled: true,
        })
    }
}
