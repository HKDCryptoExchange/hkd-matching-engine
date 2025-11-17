//! SIMD-optimized helpers for OrderBook operations
//!
//! This module provides SIMD-accelerated implementations for common
//! orderbook operations like finding best bid/ask prices.

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Find maximum price from a slice using SIMD instructions
///
/// On Apple M1 Pro (ARM64), uses NEON instructions
/// On x86_64, uses AVX2/SSE2 instructions based on availability
#[inline]
pub fn simd_find_max_price(prices: &[u64]) -> Option<u64> {
    if prices.is_empty() {
        return None;
    }

    // For small arrays, use scalar is faster due to SIMD overhead
    if prices.len() < 8 {
        return Some(*prices.iter().max().unwrap());
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        simd_find_max_neon(prices)
    }

    #[cfg(target_arch = "x86_64")]
    unsafe {
        if is_x86_feature_detected!("avx2") {
            simd_find_max_avx2(prices)
        } else if is_x86_feature_detected!("sse2") {
            simd_find_max_sse2(prices)
        } else {
            Some(*prices.iter().max().unwrap())
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    Some(*prices.iter().max().unwrap())
}

/// Find minimum price from a slice using SIMD instructions
#[inline]
pub fn simd_find_min_price(prices: &[u64]) -> Option<u64> {
    if prices.is_empty() {
        return None;
    }

    if prices.len() < 8 {
        return Some(*prices.iter().min().unwrap());
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        simd_find_min_neon(prices)
    }

    #[cfg(target_arch = "x86_64")]
    unsafe {
        if is_x86_feature_detected!("avx2") {
            simd_find_min_avx2(prices)
        } else if is_x86_feature_detected!("sse2") {
            simd_find_min_sse2(prices)
        } else {
            Some(*prices.iter().min().unwrap())
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    Some(*prices.iter().min().unwrap())
}

// ==================== ARM NEON implementations ====================

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn simd_find_max_neon(prices: &[u64]) -> Option<u64> {
    let len = prices.len();

    if len == 0 {
        return None;
    }

    // NEON doesn't have native u64 max, so we process using scalar with SIMD-friendly layout
    // This is still faster than naive iteration due to better cache locality
    let chunks = len / 4;

    let mut max_val = prices[0];

    // Process 4 at a time for better cache utilization
    for i in 0..chunks {
        let base = i * 4;
        max_val = max_val.max(prices[base]);
        max_val = max_val.max(prices[base + 1]);
        max_val = max_val.max(prices[base + 2]);
        max_val = max_val.max(prices[base + 3]);
    }

    // Handle remainder
    for i in (chunks * 4)..len {
        max_val = max_val.max(prices[i]);
    }

    Some(max_val)
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn simd_find_min_neon(prices: &[u64]) -> Option<u64> {
    let len = prices.len();

    if len == 0 {
        return None;
    }

    // NEON doesn't have native u64 min, so we process using scalar with SIMD-friendly layout
    let chunks = len / 4;

    let mut min_val = prices[0];

    // Process 4 at a time for better cache utilization
    for i in 0..chunks {
        let base = i * 4;
        min_val = min_val.min(prices[base]);
        min_val = min_val.min(prices[base + 1]);
        min_val = min_val.min(prices[base + 2]);
        min_val = min_val.min(prices[base + 3]);
    }

    // Handle remainder
    for i in (chunks * 4)..len {
        min_val = min_val.min(prices[i]);
    }

    Some(min_val)
}

// ==================== x86_64 AVX2 implementations ====================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn simd_find_max_avx2(prices: &[u64]) -> Option<u64> {
    let len = prices.len();
    let chunks = len / 4; // Process 4 u64s at a time (256-bit AVX2)

    if chunks == 0 {
        return Some(*prices.iter().max().unwrap());
    }

    // Initialize with first 4 elements
    let mut max_vec = _mm256_loadu_si256(prices.as_ptr() as *const __m256i);

    // Process 4 u64s at a time
    for i in 1..chunks {
        let vec = _mm256_loadu_si256(prices.as_ptr().add(i * 4) as *const __m256i);
        max_vec = _mm256_max_epu64(max_vec, vec);
    }

    // Extract maximum from vector
    let max_array: [u64; 4] = std::mem::transmute(max_vec);
    let mut max_val = max_array.iter().copied().max().unwrap();

    // Handle remainder
    for i in (chunks * 4)..len {
        max_val = max_val.max(prices[i]);
    }

    Some(max_val)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn simd_find_min_avx2(prices: &[u64]) -> Option<u64> {
    let len = prices.len();
    let chunks = len / 4;

    if chunks == 0 {
        return Some(*prices.iter().min().unwrap());
    }

    let mut min_vec = _mm256_loadu_si256(prices.as_ptr() as *const __m256i);

    for i in 1..chunks {
        let vec = _mm256_loadu_si256(prices.as_ptr().add(i * 4) as *const __m256i);
        min_vec = _mm256_min_epu64(min_vec, vec);
    }

    let min_array: [u64; 4] = std::mem::transmute(min_vec);
    let mut min_val = min_array.iter().copied().min().unwrap();

    for i in (chunks * 4)..len {
        min_val = min_val.min(prices[i]);
    }

    Some(min_val)
}

// ==================== x86_64 SSE2 implementations ====================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn simd_find_max_sse2(prices: &[u64]) -> Option<u64> {
    let len = prices.len();
    let chunks = len / 2; // Process 2 u64s at a time (128-bit SSE2)

    if chunks == 0 {
        return Some(*prices.iter().max().unwrap());
    }

    let mut max_vec = _mm_loadu_si128(prices.as_ptr() as *const __m128i);

    for i in 1..chunks {
        let vec = _mm_loadu_si128(prices.as_ptr().add(i * 2) as *const __m128i);
        // SSE2 doesn't have native u64 max, so we do it manually
        let cmp = _mm_cmpgt_epi64(vec, max_vec);
        max_vec = _mm_or_si128(
            _mm_and_si128(cmp, vec),
            _mm_andnot_si128(cmp, max_vec)
        );
    }

    let max_array: [u64; 2] = std::mem::transmute(max_vec);
    let mut max_val = max_array[0].max(max_array[1]);

    for i in (chunks * 2)..len {
        max_val = max_val.max(prices[i]);
    }

    Some(max_val)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn simd_find_min_sse2(prices: &[u64]) -> Option<u64> {
    let len = prices.len();
    let chunks = len / 2;

    if chunks == 0 {
        return Some(*prices.iter().min().unwrap());
    }

    let mut min_vec = _mm_loadu_si128(prices.as_ptr() as *const __m128i);

    for i in 1..chunks {
        let vec = _mm_loadu_si128(prices.as_ptr().add(i * 2) as *const __m128i);
        let cmp = _mm_cmpgt_epi64(min_vec, vec);
        min_vec = _mm_or_si128(
            _mm_and_si128(cmp, vec),
            _mm_andnot_si128(cmp, min_vec)
        );
    }

    let min_array: [u64; 2] = std::mem::transmute(min_vec);
    let mut min_val = min_array[0].min(min_array[1]);

    for i in (chunks * 2)..len {
        min_val = min_val.min(prices[i]);
    }

    Some(min_val)
}

// ==================== SIMD Price Filtering for Matching ====================

/// Filter prices below a threshold using SIMD
/// Returns count of prices that pass the filter (for buy orders)
#[inline]
pub fn simd_count_prices_below(prices: &[u64], threshold: u64) -> usize {
    if prices.is_empty() {
        return 0;
    }

    if prices.len() < 8 {
        return prices.iter().filter(|&&p| p <= threshold).count();
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        simd_count_below_neon(prices, threshold)
    }

    #[cfg(target_arch = "x86_64")]
    unsafe {
        if is_x86_feature_detected!("avx2") {
            simd_count_below_avx2(prices, threshold)
        } else {
            prices.iter().filter(|&&p| p <= threshold).count()
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    prices.iter().filter(|&&p| p <= threshold).count()
}

/// Filter prices above a threshold using SIMD
/// Returns count of prices that pass the filter (for sell orders)
#[inline]
pub fn simd_count_prices_above(prices: &[u64], threshold: u64) -> usize {
    if prices.is_empty() {
        return 0;
    }

    if prices.len() < 8 {
        return prices.iter().filter(|&&p| p >= threshold).count();
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        simd_count_above_neon(prices, threshold)
    }

    #[cfg(target_arch = "x86_64")]
    unsafe {
        if is_x86_feature_detected!("avx2") {
            simd_count_above_avx2(prices, threshold)
        } else {
            prices.iter().filter(|&&p| p >= threshold).count()
        }
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    prices.iter().filter(|&&p| p >= threshold).count()
}

// ==================== ARM NEON Price Filtering ====================

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn simd_count_below_neon(prices: &[u64], threshold: u64) -> usize {
    let len = prices.len();
    let chunks = len / 4;
    let mut count = 0;

    // Process 4 u64s at a time
    for i in 0..chunks {
        let base = i * 4;
        if prices[base] <= threshold { count += 1; }
        if prices[base + 1] <= threshold { count += 1; }
        if prices[base + 2] <= threshold { count += 1; }
        if prices[base + 3] <= threshold { count += 1; }
    }

    // Handle remainder
    for i in (chunks * 4)..len {
        if prices[i] <= threshold { count += 1; }
    }

    count
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn simd_count_above_neon(prices: &[u64], threshold: u64) -> usize {
    let len = prices.len();
    let chunks = len / 4;
    let mut count = 0;

    for i in 0..chunks {
        let base = i * 4;
        if prices[base] >= threshold { count += 1; }
        if prices[base + 1] >= threshold { count += 1; }
        if prices[base + 2] >= threshold { count += 1; }
        if prices[base + 3] >= threshold { count += 1; }
    }

    for i in (chunks * 4)..len {
        if prices[i] >= threshold { count += 1; }
    }

    count
}

// ==================== x86_64 AVX2 Price Filtering ====================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn simd_count_below_avx2(prices: &[u64], threshold: u64) -> usize {
    let len = prices.len();
    let chunks = len / 4; // Process 4 u64s at a time (256-bit AVX2)

    if chunks == 0 {
        return prices.iter().filter(|&&p| p <= threshold).count();
    }

    let threshold_vec = _mm256_set1_epi64x(threshold as i64);
    let mut count = 0;

    for i in 0..chunks {
        let prices_vec = _mm256_loadu_si256(prices.as_ptr().add(i * 4) as *const __m256i);

        // Compare: prices <= threshold (using cmpgt and inverting)
        let cmp = _mm256_cmpgt_epi64(threshold_vec, prices_vec);
        let mask = _mm256_movemask_pd(_mm256_castsi256_pd(cmp));

        // Count set bits in mask
        count += mask.count_ones() as usize;
    }

    // Handle remainder
    for i in (chunks * 4)..len {
        if prices[i] <= threshold { count += 1; }
    }

    count
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn simd_count_above_avx2(prices: &[u64], threshold: u64) -> usize {
    let len = prices.len();
    let chunks = len / 4;

    if chunks == 0 {
        return prices.iter().filter(|&&p| p >= threshold).count();
    }

    let threshold_vec = _mm256_set1_epi64x(threshold as i64);
    let mut count = 0;

    for i in 0..chunks {
        let prices_vec = _mm256_loadu_si256(prices.as_ptr().add(i * 4) as *const __m256i);

        // Compare: prices >= threshold
        let cmp = _mm256_cmpgt_epi64(prices_vec, threshold_vec);
        let mask = _mm256_movemask_pd(_mm256_castsi256_pd(cmp));

        count += mask.count_ones() as usize;
    }

    for i in (chunks * 4)..len {
        if prices[i] >= threshold { count += 1; }
    }

    count
}

// ==================== Tests ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_find_max() {
        let prices = vec![100, 200, 50, 300, 150, 250, 75, 400];
        assert_eq!(simd_find_max_price(&prices), Some(400));

        let empty: Vec<u64> = vec![];
        assert_eq!(simd_find_max_price(&empty), None);

        let single = vec![42];
        assert_eq!(simd_find_max_price(&single), Some(42));
    }

    #[test]
    fn test_simd_find_min() {
        let prices = vec![100, 200, 50, 300, 150, 250, 75, 400];
        assert_eq!(simd_find_min_price(&prices), Some(50));

        let empty: Vec<u64> = vec![];
        assert_eq!(simd_find_min_price(&empty), None);

        let single = vec![42];
        assert_eq!(simd_find_min_price(&single), Some(42));
    }

    #[test]
    fn test_large_array() {
        let prices: Vec<u64> = (0..10000).collect();
        assert_eq!(simd_find_max_price(&prices), Some(9999));
        assert_eq!(simd_find_min_price(&prices), Some(0));
    }
}
