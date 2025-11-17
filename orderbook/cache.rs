/******************************************************************************
   Author: Joaquín Béjar García
   Email: jb@taunais.com
   Date: 15/7/25
******************************************************************************/

use pricelevel::Side;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Smart cache for best bid/ask prices with selective invalidation
///
/// This cache tracks which side (bid/ask) needs recalculation, avoiding
/// unnecessary full cache invalidations when only one side changes.
pub struct PriceLevelCache {
    best_bid_price: AtomicU64,
    best_ask_price: AtomicU64,
    bid_valid: AtomicBool,
    ask_valid: AtomicBool,
}

impl PriceLevelCache {
    pub fn new() -> Self {
        Self {
            best_bid_price: AtomicU64::new(0),
            best_ask_price: AtomicU64::new(0),
            bid_valid: AtomicBool::new(false),
            ask_valid: AtomicBool::new(false),
        }
    }

    /// Invalidate the entire cache (both sides)
    pub fn invalidate(&self) {
        self.bid_valid.store(false, Ordering::Relaxed);
        self.ask_valid.store(false, Ordering::Relaxed);
    }

    /// Selectively invalidate only the affected side
    ///
    /// This is more efficient than full invalidation when we know
    /// only one side of the book changed.
    pub fn invalidate_side(&self, side: Side) {
        match side {
            Side::Buy => self.bid_valid.store(false, Ordering::Relaxed),
            Side::Sell => self.ask_valid.store(false, Ordering::Relaxed),
        }
    }

    /// Conditionally invalidate based on price level
    ///
    /// Only invalidates if the price being modified could affect the best price.
    /// This prevents unnecessary invalidations for price levels deep in the book.
    pub fn invalidate_if_best(&self, price: u64, side: Side) {
        match side {
            Side::Buy => {
                if self.bid_valid.load(Ordering::Relaxed) {
                    let current_best = self.best_bid_price.load(Ordering::Relaxed);
                    if price >= current_best {
                        self.bid_valid.store(false, Ordering::Relaxed);
                    }
                }
            },
            Side::Sell => {
                if self.ask_valid.load(Ordering::Relaxed) {
                    let current_best = self.best_ask_price.load(Ordering::Relaxed);
                    if current_best == 0 || price <= current_best {
                        self.ask_valid.store(false, Ordering::Relaxed);
                    }
                }
            },
        }
    }

    pub fn get_cached_best_bid(&self) -> Option<u64> {
        if self.bid_valid.load(Ordering::Relaxed) {
            let price = self.best_bid_price.load(Ordering::Relaxed);
            if price > 0 {
                Some(price)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn get_cached_best_ask(&self) -> Option<u64> {
        if self.ask_valid.load(Ordering::Relaxed) {
            let price = self.best_ask_price.load(Ordering::Relaxed);
            if price > 0 {
                Some(price)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn update_best_prices(&self, best_bid: Option<u64>, best_ask: Option<u64>) {
        if let Some(bid) = best_bid {
            self.best_bid_price.store(bid, Ordering::Relaxed);
            self.bid_valid.store(true, Ordering::Relaxed);
        } else {
            self.best_bid_price.store(0, Ordering::Relaxed);
            self.bid_valid.store(false, Ordering::Relaxed);
        }

        if let Some(ask) = best_ask {
            self.best_ask_price.store(ask, Ordering::Relaxed);
            self.ask_valid.store(true, Ordering::Relaxed);
        } else {
            self.best_ask_price.store(0, Ordering::Relaxed);
            self.ask_valid.store(false, Ordering::Relaxed);
        }
    }

    /// Update only the bid side cache
    pub fn update_best_bid(&self, best_bid: Option<u64>) {
        if let Some(bid) = best_bid {
            self.best_bid_price.store(bid, Ordering::Relaxed);
            self.bid_valid.store(true, Ordering::Relaxed);
        } else {
            self.best_bid_price.store(0, Ordering::Relaxed);
            self.bid_valid.store(false, Ordering::Relaxed);
        }
    }

    /// Update only the ask side cache
    pub fn update_best_ask(&self, best_ask: Option<u64>) {
        if let Some(ask) = best_ask {
            self.best_ask_price.store(ask, Ordering::Relaxed);
            self.ask_valid.store(true, Ordering::Relaxed);
        } else {
            self.best_ask_price.store(0, Ordering::Relaxed);
            self.ask_valid.store(false, Ordering::Relaxed);
        }
    }

    /// Check if both sides are valid
    pub fn is_fully_valid(&self) -> bool {
        self.bid_valid.load(Ordering::Relaxed) && self.ask_valid.load(Ordering::Relaxed)
    }
}
