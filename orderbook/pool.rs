use pricelevel::OrderId;
use std::cell::RefCell;

/// Configuration for the matching pool sizes - OPTIMIZED FOR HIGH PERFORMANCE
/// Based on 16GB memory, 10 CPU cores (Apple M1 Pro)
const POOL_MAX_SIZE: usize = 256; // Increased from 16 to 256 for better reuse
const POOL_INITIAL_SIZE: usize = 32; // Increased from 8 to 32 for faster startup
const FILLED_ORDERS_VEC_CAPACITY: usize = 128; // Increased from 64 to 128
const PRICE_VEC_CAPACITY: usize = 512; // Increased from 128 to 512 for larger orderbooks
const MATCH_RESULT_VEC_CAPACITY: usize = 64; // New: for match results
const ORDER_ID_VEC_CAPACITY: usize = 256; // New: for order ID collections

/// A memory pool for reusing vectors to reduce allocations in hot paths.
///
/// This pool maintains a cache of pre-allocated vectors to avoid repeated
/// allocations during order matching operations. It implements a bounded
/// pool to prevent unbounded memory growth while maintaining high performance.
///
/// **Performance Optimizations (Phase 2)**:
/// - Increased pool sizes from 16 to 256 objects
/// - Added match_result_pool for MatchResult reuse
/// - Added order_id_pool for OrderId collection reuse
/// - Pre-allocation support for faster startup
#[derive(Debug)]
pub struct MatchingPool {
    filled_orders_pool: RefCell<Vec<Vec<OrderId>>>,
    price_vec_pool: RefCell<Vec<Vec<u64>>>,
    match_result_pool: RefCell<Vec<Vec<pricelevel::MatchResult>>>,
    order_id_pool: RefCell<Vec<Vec<OrderId>>>,
}

impl MatchingPool {
    /// Creates a new matching pool with optimized initial capacity.
    pub fn new() -> Self {
        MatchingPool {
            filled_orders_pool: RefCell::new(Vec::with_capacity(POOL_INITIAL_SIZE)),
            price_vec_pool: RefCell::new(Vec::with_capacity(POOL_INITIAL_SIZE)),
            match_result_pool: RefCell::new(Vec::with_capacity(POOL_INITIAL_SIZE)),
            order_id_pool: RefCell::new(Vec::with_capacity(POOL_INITIAL_SIZE)),
        }
    }

    /// Creates a new matching pool with pre-allocated vectors for faster startup.
    ///
    /// This is useful for production environments where startup performance matters.
    pub fn new_with_preallocation() -> Self {
        let mut pool = Self::new();
        pool.preallocate();
        pool
    }

    /// Pre-allocate vectors to avoid initial allocation overhead
    fn preallocate(&mut self) {
        // Pre-allocate filled_orders vectors
        for _ in 0..POOL_INITIAL_SIZE {
            self.filled_orders_pool
                .borrow_mut()
                .push(Vec::with_capacity(FILLED_ORDERS_VEC_CAPACITY));
        }

        // Pre-allocate price vectors
        for _ in 0..POOL_INITIAL_SIZE {
            self.price_vec_pool
                .borrow_mut()
                .push(Vec::with_capacity(PRICE_VEC_CAPACITY));
        }

        // Pre-allocate match result vectors
        for _ in 0..POOL_INITIAL_SIZE {
            self.match_result_pool
                .borrow_mut()
                .push(Vec::with_capacity(MATCH_RESULT_VEC_CAPACITY));
        }

        // Pre-allocate order ID vectors
        for _ in 0..POOL_INITIAL_SIZE {
            self.order_id_pool
                .borrow_mut()
                .push(Vec::with_capacity(ORDER_ID_VEC_CAPACITY));
        }
    }

    /// Retrieves a vector for filled orders from the pool.
    ///
    /// If the pool is empty, allocates a new vector with optimized capacity.
    pub fn get_filled_orders_vec(&self) -> Vec<OrderId> {
        self.filled_orders_pool
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(FILLED_ORDERS_VEC_CAPACITY))
    }

    /// Returns a filled orders vector to the pool for reuse.
    ///
    /// The vector is cleared and returned to the pool if under the max size limit.
    pub fn return_filled_orders_vec(&self, mut vec: Vec<OrderId>) {
        vec.clear();
        let mut pool = self.filled_orders_pool.borrow_mut();
        if pool.len() < POOL_MAX_SIZE {
            pool.push(vec);
        }
        // Otherwise, let vec drop to prevent unbounded growth
    }

    /// Retrieves a vector for prices from the pool.
    ///
    /// If the pool is empty, allocates a new vector with optimized capacity.
    pub fn get_price_vec(&self) -> Vec<u64> {
        self.price_vec_pool
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(PRICE_VEC_CAPACITY))
    }

    /// Returns a price vector to the pool for reuse.
    ///
    /// The vector is cleared and returned to the pool if under the max size limit.
    pub fn return_price_vec(&self, mut vec: Vec<u64>) {
        vec.clear();
        let mut pool = self.price_vec_pool.borrow_mut();
        if pool.len() < POOL_MAX_SIZE {
            pool.push(vec);
        }
        // Otherwise, let vec drop to prevent unbounded growth
    }

    /// Retrieves a vector for match results from the pool.
    pub fn get_match_result_vec(&self) -> Vec<pricelevel::MatchResult> {
        self.match_result_pool
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(MATCH_RESULT_VEC_CAPACITY))
    }

    /// Returns a match result vector to the pool for reuse.
    pub fn return_match_result_vec(&self, mut vec: Vec<pricelevel::MatchResult>) {
        vec.clear();
        let mut pool = self.match_result_pool.borrow_mut();
        if pool.len() < POOL_MAX_SIZE {
            pool.push(vec);
        }
    }

    /// Retrieves a vector for order IDs from the pool.
    pub fn get_order_id_vec(&self) -> Vec<OrderId> {
        self.order_id_pool
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(ORDER_ID_VEC_CAPACITY))
    }

    /// Returns an order ID vector to the pool for reuse.
    pub fn return_order_id_vec(&self, mut vec: Vec<OrderId>) {
        vec.clear();
        let mut pool = self.order_id_pool.borrow_mut();
        if pool.len() < POOL_MAX_SIZE {
            pool.push(vec);
        }
    }

    /// Get current pool statistics (for monitoring)
    pub fn stats(&self) -> PoolStats {
        PoolStats {
            filled_orders_pool_size: self.filled_orders_pool.borrow().len(),
            price_vec_pool_size: self.price_vec_pool.borrow().len(),
            match_result_pool_size: self.match_result_pool.borrow().len(),
            order_id_pool_size: self.order_id_pool.borrow().len(),
        }
    }
}

/// Statistics about pool usage
#[derive(Debug, Clone, Copy)]
pub struct PoolStats {
    pub filled_orders_pool_size: usize,
    pub price_vec_pool_size: usize,
    pub match_result_pool_size: usize,
    pub order_id_pool_size: usize,
}

impl Default for MatchingPool {
    fn default() -> Self {
        Self::new()
    }
}
