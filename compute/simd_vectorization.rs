//! SIMD向量化计算模块
//! 提供高性能的向量化计算功能，用于价格计算和订单匹配
//! 使用Rust标准库的SIMD intrinsics实现

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;
use std::time::Instant;
use tracing::info;

/// SIMD支持级别
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SimdLevel {
    None,
    SSE2,
    SSE4_1,
    AVX,
    AVX2,
    AVX512,
}

/// SIMD配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SimdConfig {
    pub level: SimdLevel,
    pub enable_auto_detection: bool,
    pub vector_size: usize,
    pub enable_aligned_memory: bool,
    pub enable_stats: bool,
}

impl Default for SimdConfig {
    fn default() -> Self {
        Self {
            level: SimdLevel::AVX2,
            enable_auto_detection: true,
            vector_size: 8, // AVX2可以处理8个f64
            enable_aligned_memory: true,
            enable_stats: true,
        }
    }
}

/// SIMD统计信息
#[derive(Debug, Clone, Default)]
pub struct SimdStats {
    pub total_operations: u64,
    pub vectorized_operations: u64,
    pub scalar_operations: u64,
    pub total_time_ns: u64,
    pub vectorized_time_ns: u64,
    pub scalar_time_ns: u64,
    pub speedup_factor: f64,
}

/// SIMD向量化计算器
pub struct SimdVectorization {
    config: SimdConfig,
    stats: SimdStats,
    detected_level: SimdLevel,
}

impl SimdVectorization {
    /// 创建新的SIMD向量化计算器
    pub fn new(config: SimdConfig) -> Self {
        let detected_level = if config.enable_auto_detection {
            Self::detect_simd_level()
        } else {
            config.level
        };

        info!(
            "SIMD向量化初始化: 配置级别={:?}, 检测级别={:?}",
            config.level, detected_level
        );

        Self {
            config,
            stats: SimdStats::default(),
            detected_level,
        }
    }

    /// 检测可用的SIMD级别
    pub fn detect_simd_level() -> SimdLevel {
        #[cfg(target_arch = "x86_64")]
        {
            unsafe {
                // 检查CPU特性
                let cpuid_result = __cpuid(1);
                let ecx = cpuid_result.ecx;
                let edx = cpuid_result.edx;

                // 检查AVX512
                if ecx & (1 << 28) != 0 {
                    let cpuid_result_7 = __cpuid(7);
                    if cpuid_result_7.ebx & (1 << 16) != 0 {
                        return SimdLevel::AVX512;
                    }
                }

                // 检查AVX2
                let cpuid_result_7 = __cpuid(7);
                if cpuid_result_7.ebx & (1 << 5) != 0 {
                    return SimdLevel::AVX2;
                }

                // 检查AVX
                if ecx & (1 << 28) != 0 {
                    return SimdLevel::AVX;
                }

                // 检查SSE4.1
                if ecx & (1 << 19) != 0 {
                    return SimdLevel::SSE4_1;
                }

                // 检查SSE2
                if edx & (1 << 26) != 0 {
                    return SimdLevel::SSE2;
                }
            }
        }

        SimdLevel::None
    }

    /// 向量化价格计算
    pub fn calculate_prices_vectorized(&mut self, prices: &[f64], quantities: &[f64]) -> Vec<f64> {
        let start_time = Instant::now();
        let mut results = Vec::with_capacity(prices.len());

        #[cfg(target_arch = "x86_64")]
        {
            if self.detected_level >= SimdLevel::AVX2 && prices.len() >= 8 {
                // 使用AVX2进行向量化计算
                results = self.calculate_prices_avx2(prices, quantities);
                self.stats.vectorized_operations += 1;
            } else if self.detected_level >= SimdLevel::SSE4_1 && prices.len() >= 4 {
                // 使用SSE4.1进行向量化计算
                results = self.calculate_prices_sse4_1(prices, quantities);
                self.stats.vectorized_operations += 1;
            } else {
                // 回退到标量计算
                results = self.calculate_prices_scalar(prices, quantities);
                self.stats.scalar_operations += 1;
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            // 非x86_64平台回退到标量计算
            results = self.calculate_prices_scalar(prices, quantities);
            self.stats.scalar_operations += 1;
        }

        let elapsed = start_time.elapsed().as_nanos() as u64;
        self.stats.total_operations += 1;
        self.stats.total_time_ns += elapsed;

        if self.config.enable_stats {
            self.update_speedup_stats();
        }

        results
    }

    /// AVX2向量化价格计算
    #[cfg(target_arch = "x86_64")]
    pub fn calculate_prices_avx2(&self, prices: &[f64], quantities: &[f64]) -> Vec<f64> {
        let mut results = Vec::with_capacity(prices.len());
        let mut i = 0;

        unsafe {
            // 处理8个元素为一组的数据
            while i + 8 <= prices.len() {
                let price_vec = _mm256_load_pd(prices.as_ptr().add(i));
                let quantity_vec = _mm256_load_pd(quantities.as_ptr().add(i));

                // 计算 price * quantity
                let result_vec = _mm256_mul_pd(price_vec, quantity_vec);

                // 存储结果
                let mut result_array = [0.0f64; 4];
                _mm256_store_pd(result_array.as_mut_ptr(), result_vec);
                results.extend_from_slice(&result_array);

                i += 8;
            }
        }

        // 处理剩余的元素
        while i < prices.len() {
            results.push(prices[i] * quantities[i]);
            i += 1;
        }

        results
    }

    /// SSE4.1向量化价格计算
    #[cfg(target_arch = "x86_64")]
    pub fn calculate_prices_sse4_1(&self, prices: &[f64], quantities: &[f64]) -> Vec<f64> {
        let mut results = Vec::with_capacity(prices.len());
        let mut i = 0;

        unsafe {
            // 处理4个元素为一组的数据
            while i + 4 <= prices.len() {
                let price_vec = _mm_load_pd(prices.as_ptr().add(i));
                let quantity_vec = _mm_load_pd(quantities.as_ptr().add(i));

                // 计算 price * quantity
                let result_vec = _mm_mul_pd(price_vec, quantity_vec);

                // 存储结果
                let mut result_array = [0.0f64; 2];
                _mm_store_pd(result_array.as_mut_ptr(), result_vec);
                results.extend_from_slice(&result_array);

                i += 4;
            }
        }

        // 处理剩余的元素
        while i < prices.len() {
            results.push(prices[i] * quantities[i]);
            i += 1;
        }

        results
    }

    /// 标量价格计算（回退方案）
    fn calculate_prices_scalar(&self, prices: &[f64], quantities: &[f64]) -> Vec<f64> {
        prices
            .iter()
            .zip(quantities.iter())
            .map(|(p, q)| p * q)
            .collect()
    }

    /// 向量化订单数量汇总
    pub fn sum_quantities_vectorized(&mut self, quantities: &[f64]) -> f64 {
        let start_time = Instant::now();

        let result = {
            #[cfg(target_arch = "x86_64")]
            {
                if self.detected_level >= SimdLevel::AVX2 && quantities.len() >= 8 {
                    self.sum_quantities_avx2(quantities)
                } else if self.detected_level >= SimdLevel::SSE4_1 && quantities.len() >= 4 {
                    self.sum_quantities_sse4_1(quantities)
                } else {
                    quantities.iter().sum()
                }
            }
            #[cfg(not(target_arch = "x86_64"))]
            {
                quantities.iter().sum()
            }
        };

        let elapsed = start_time.elapsed().as_nanos() as u64;
        self.stats.total_operations += 1;
        self.stats.total_time_ns += elapsed;

        result
    }

    /// AVX2向量化求和
    #[cfg(target_arch = "x86_64")]
    pub fn sum_quantities_avx2(&self, quantities: &[f64]) -> f64 {
        unsafe {
            let mut sum_vec = _mm256_setzero_pd();
            let mut i = 0;

            // 处理8个元素为一组的数据
            while i + 8 <= quantities.len() {
                let quantity_vec = _mm256_load_pd(quantities.as_ptr().add(i));
                sum_vec = _mm256_add_pd(sum_vec, quantity_vec);
                i += 8;
            }

            // 水平求和
            let mut sum_array = [0.0f64; 4];
            _mm256_store_pd(sum_array.as_mut_ptr(), sum_vec);
            let mut sum = sum_array.iter().sum::<f64>();

            // 处理剩余的元素
            while i < quantities.len() {
                sum += quantities[i];
                i += 1;
            }

            sum
        }
    }

    /// SSE4.1向量化求和
    #[cfg(target_arch = "x86_64")]
    pub fn sum_quantities_sse4_1(&self, quantities: &[f64]) -> f64 {
        unsafe {
            let mut sum_vec = _mm_setzero_pd();
            let mut i = 0;

            // 处理4个元素为一组的数据
            while i + 4 <= quantities.len() {
                let quantity_vec = _mm_load_pd(quantities.as_ptr().add(i));
                sum_vec = _mm_add_pd(sum_vec, quantity_vec);
                i += 4;
            }

            // 水平求和
            let mut sum_array = [0.0f64; 2];
            _mm_store_pd(sum_array.as_mut_ptr(), sum_vec);
            let mut sum = sum_array.iter().sum::<f64>();

            // 处理剩余的元素
            while i < quantities.len() {
                sum += quantities[i];
                i += 1;
            }

            sum
        }
    }

    /// 向量化价格比较
    pub fn compare_prices_vectorized(&mut self, prices1: &[f64], prices2: &[f64]) -> Vec<bool> {
        let start_time = Instant::now();
        let mut results = Vec::with_capacity(prices1.len());

        #[cfg(target_arch = "x86_64")]
        {
            if self.detected_level >= SimdLevel::AVX2 && prices1.len() >= 8 {
                results = self.compare_prices_avx2(prices1, prices2);
                self.stats.vectorized_operations += 1;
            } else if self.detected_level >= SimdLevel::SSE4_1 && prices1.len() >= 4 {
                results = self.compare_prices_sse4_1(prices1, prices2);
                self.stats.vectorized_operations += 1;
            } else {
                results = prices1
                    .iter()
                    .zip(prices2.iter())
                    .map(|(p1, p2)| p1 > p2)
                    .collect();
                self.stats.scalar_operations += 1;
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            results = prices1
                .iter()
                .zip(prices2.iter())
                .map(|(p1, p2)| p1 > p2)
                .collect();
            self.stats.scalar_operations += 1;
        }

        let elapsed = start_time.elapsed().as_nanos() as u64;
        self.stats.total_operations += 1;
        self.stats.total_time_ns += elapsed;

        results
    }

    /// AVX2向量化价格比较
    #[cfg(target_arch = "x86_64")]
    pub fn compare_prices_avx2(&self, prices1: &[f64], prices2: &[f64]) -> Vec<bool> {
        let mut results = Vec::with_capacity(prices1.len());
        let mut i = 0;

        unsafe {
            while i + 8 <= prices1.len() {
                let price1_vec = _mm256_load_pd(prices1.as_ptr().add(i));
                let price2_vec = _mm256_load_pd(prices2.as_ptr().add(i));

                // 比较 p1 > p2
                let cmp_result = _mm256_cmp_pd(price1_vec, price2_vec, _CMP_GT_OQ);

                // 转换为布尔值
                let mut cmp_array = [0u64; 4];
                _mm256_store_pd(cmp_array.as_mut_ptr() as *mut f64, cmp_result);

                for j in 0..4 {
                    results.push(cmp_array[j] != 0);
                }

                i += 8;
            }
        }

        // 处理剩余的元素
        while i < prices1.len() {
            results.push(prices1[i] > prices2[i]);
            i += 1;
        }

        results
    }

    /// SSE4.1向量化价格比较
    #[cfg(target_arch = "x86_64")]
    pub fn compare_prices_sse4_1(&self, prices1: &[f64], prices2: &[f64]) -> Vec<bool> {
        let mut results = Vec::with_capacity(prices1.len());
        let mut i = 0;

        unsafe {
            while i + 4 <= prices1.len() {
                let price1_vec = _mm_load_pd(prices1.as_ptr().add(i));
                let price2_vec = _mm_load_pd(prices2.as_ptr().add(i));

                // 比较 p1 > p2
                let cmp_result = _mm_cmp_pd(price1_vec, price2_vec, _CMP_GT_OQ);

                // 转换为布尔值
                let mut cmp_array = [0u64; 2];
                _mm_store_pd(cmp_array.as_mut_ptr() as *mut f64, cmp_result);

                for j in 0..2 {
                    results.push(cmp_array[j] != 0);
                }

                i += 4;
            }
        }

        // 处理剩余的元素
        while i < prices1.len() {
            results.push(prices1[i] > prices2[i]);
            i += 1;
        }

        results
    }

    /// 向量化价格级别查找
    pub fn find_price_levels_vectorized(
        &mut self,
        prices: &[f64],
        target_price: f64,
    ) -> Vec<usize> {
        let start_time = Instant::now();
        let mut results = Vec::new();

        #[cfg(target_arch = "x86_64")]
        {
            if self.detected_level >= SimdLevel::AVX2 && prices.len() >= 8 {
                results = self.find_price_levels_avx2(prices, target_price);
                self.stats.vectorized_operations += 1;
            } else if self.detected_level >= SimdLevel::SSE4_1 && prices.len() >= 4 {
                results = self.find_price_levels_sse4_1(prices, target_price);
                self.stats.vectorized_operations += 1;
            } else {
                results = prices
                    .iter()
                    .enumerate()
                    .filter(|(_, &price)| (price - target_price).abs() < 1e-10)
                    .map(|(i, _)| i)
                    .collect();
                self.stats.scalar_operations += 1;
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            results = prices
                .iter()
                .enumerate()
                .filter(|(_, &price)| (price - target_price).abs() < 1e-10)
                .map(|(i, _)| i)
                .collect();
            self.stats.scalar_operations += 1;
        }

        let elapsed = start_time.elapsed().as_nanos() as u64;
        self.stats.total_operations += 1;
        self.stats.total_time_ns += elapsed;

        results
    }

    /// AVX2向量化价格级别查找
    #[cfg(target_arch = "x86_64")]
    pub fn find_price_levels_avx2(&self, prices: &[f64], target_price: f64) -> Vec<usize> {
        let mut results = Vec::new();
        let target_vec = unsafe { _mm256_set1_pd(target_price) };
        let epsilon = 1e-10;
        let epsilon_vec = unsafe { _mm256_set1_pd(epsilon) };
        let mut i = 0;

        unsafe {
            while i + 8 <= prices.len() {
                let price_vec = _mm256_load_pd(prices.as_ptr().add(i));
                let diff_vec = _mm256_sub_pd(price_vec, target_vec);
                let abs_diff_vec = _mm256_andnot_pd(_mm256_set1_pd(-0.0), diff_vec);
                let cmp_result = _mm256_cmp_pd(abs_diff_vec, epsilon_vec, _CMP_LT_OQ);

                // 检查每个元素
                let mut cmp_array = [0u64; 4];
                _mm256_store_pd(cmp_array.as_mut_ptr() as *mut f64, cmp_result);

                for j in 0..4 {
                    if cmp_array[j] != 0 {
                        results.push(i + j);
                    }
                }

                i += 8;
            }
        }

        // 处理剩余的元素
        while i < prices.len() {
            if (prices[i] - target_price).abs() < epsilon {
                results.push(i);
            }
            i += 1;
        }

        results
    }

    /// SSE4.1向量化价格级别查找
    #[cfg(target_arch = "x86_64")]
    pub fn find_price_levels_sse4_1(&self, prices: &[f64], target_price: f64) -> Vec<usize> {
        let mut results = Vec::new();
        let target_vec = unsafe { _mm_set1_pd(target_price) };
        let epsilon = 1e-10;
        let epsilon_vec = unsafe { _mm_set1_pd(epsilon) };
        let mut i = 0;

        unsafe {
            while i + 4 <= prices.len() {
                let price_vec = _mm_load_pd(prices.as_ptr().add(i));
                let diff_vec = _mm_sub_pd(price_vec, target_vec);
                let abs_diff_vec = _mm_andnot_pd(_mm_set1_pd(-0.0), diff_vec);
                let cmp_result = _mm_cmp_pd(abs_diff_vec, epsilon_vec, _CMP_LT_OQ);

                // 检查每个元素
                let mut cmp_array = [0u64; 2];
                _mm_store_pd(cmp_array.as_mut_ptr() as *mut f64, cmp_result);

                for j in 0..2 {
                    if cmp_array[j] != 0 {
                        results.push(i + j);
                    }
                }

                i += 4;
            }
        }

        // 处理剩余的元素
        while i < prices.len() {
            if (prices[i] - target_price).abs() < epsilon {
                results.push(i);
            }
            i += 1;
        }

        results
    }

    /// 更新加速比统计
    fn update_speedup_stats(&mut self) {
        if self.stats.scalar_operations > 0 && self.stats.vectorized_operations > 0 {
            let scalar_avg_time =
                self.stats.scalar_time_ns as f64 / self.stats.scalar_operations as f64;
            let vectorized_avg_time =
                self.stats.vectorized_time_ns as f64 / self.stats.vectorized_operations as f64;

            if vectorized_avg_time > 0.0 {
                self.stats.speedup_factor = scalar_avg_time / vectorized_avg_time;
            }
        }
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> &SimdStats {
        &self.stats
    }

    /// 获取检测到的SIMD级别
    pub fn get_detected_level(&self) -> SimdLevel {
        self.detected_level
    }

    /// 重置统计信息
    pub fn reset_stats(&mut self) {
        self.stats = SimdStats::default();
    }

    /// 向量化价格求和（兼容性方法）
    pub fn vectorized_price_sum(&mut self, values: &[f64]) -> Result<f64, String> {
        Ok(self.sum_quantities_vectorized(values))
    }

    /// 向量化价格计算（兼容性方法）
    pub fn vectorized_price_calculation(
        &mut self,
        prices: &[f64],
        quantities: &[f64],
        results: &mut Vec<f64>,
    ) -> Result<(), String> {
        let calculated = self.calculate_prices_vectorized(prices, quantities);
        results.clear();
        results.extend(calculated);
        Ok(())
    }
}

/// SIMD向量化构建器
pub struct SimdVectorizationBuilder {
    config: SimdConfig,
}

impl SimdVectorizationBuilder {
    pub fn new() -> Self {
        Self {
            config: SimdConfig::default(),
        }
    }

    pub fn simd_level(mut self, level: SimdLevel) -> Self {
        self.config.level = level;
        self
    }

    pub fn auto_detect(mut self, enabled: bool) -> Self {
        self.config.enable_auto_detection = enabled;
        self
    }

    pub fn vectorization_threshold(mut self, threshold: usize) -> Self {
        self.config.vector_size = threshold;
        self
    }

    pub fn aligned_memory(mut self, enabled: bool) -> Self {
        self.config.enable_aligned_memory = enabled;
        self
    }

    pub fn enable_stats(mut self, enabled: bool) -> Self {
        self.config.enable_stats = enabled;
        self
    }

    pub fn build(self) -> SimdVectorization {
        SimdVectorization::new(self.config)
    }
}

impl Default for SimdVectorizationBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_detection() {
        let level = SimdVectorization::detect_simd_level();
        println!("检测到的SIMD级别: {:?}", level);
        // 在x86_64平台上应该至少支持SSE2
        #[cfg(target_arch = "x86_64")]
        assert!(matches!(
            level,
            SimdLevel::SSE2
                | SimdLevel::SSE4_1
                | SimdLevel::AVX
                | SimdLevel::AVX2
                | SimdLevel::AVX512
        ));
    }

    #[test]
    fn test_price_calculation() {
        let mut simd = SimdVectorization::new(SimdConfig::default());
        let prices = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let quantities = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];

        let results = simd.calculate_prices_vectorized(&prices, &quantities);
        let expected: Vec<f64> = prices
            .iter()
            .zip(quantities.iter())
            .map(|(p, q)| p * q)
            .collect();

        assert_eq!(results, expected);
    }

    #[test]
    fn test_quantity_sum() {
        let mut simd = SimdVectorization::new(SimdConfig::default());
        let quantities = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];

        let result = simd.sum_quantities_vectorized(&quantities);
        let expected: f64 = quantities.iter().sum();

        assert!((result - expected).abs() < 1e-10);
    }

    #[test]
    fn test_price_comparison() {
        let mut simd = SimdVectorization::new(SimdConfig::default());
        let prices1 = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let prices2 = vec![0.5, 2.5, 2.5, 4.5, 4.5, 6.5, 6.5, 8.5];

        let results = simd.compare_prices_vectorized(&prices1, &prices2);
        let expected: Vec<bool> = prices1
            .iter()
            .zip(prices2.iter())
            .map(|(p1, p2)| p1 > p2)
            .collect();

        assert_eq!(results, expected);
    }

    #[test]
    fn test_price_level_finding() {
        let mut simd = SimdVectorization::new(SimdConfig::default());
        let prices = vec![1.0, 2.0, 3.0, 2.0, 5.0, 6.0, 2.0, 8.0];
        let target_price = 2.0;

        let results = simd.find_price_levels_vectorized(&prices, target_price);
        let expected: Vec<usize> = prices
            .iter()
            .enumerate()
            .filter(|(_, &price)| (price - target_price).abs() < 1e-10)
            .map(|(i, _)| i)
            .collect();

        assert_eq!(results, expected);
    }
}
