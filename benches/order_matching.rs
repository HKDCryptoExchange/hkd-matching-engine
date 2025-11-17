//! 订单匹配性能基准测试

use criterion::{black_box, criterion_group, BenchmarkId, Criterion, Throughput};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// 订单结构
#[derive(Debug, Clone)]
struct Order {
    id: String,
    symbol: String,
    side: String,
    price: f64,
    quantity: f64,
    timestamp: u64,
}

/// 匹配结果
#[derive(Debug, Clone)]
struct MatchResult {
    buy_order_id: String,
    sell_order_id: String,
    price: f64,
    quantity: f64,
    timestamp: u64,
}

/// 订单簿结构
#[derive(Debug)]
struct OrderBook {
    symbol: String,
    bids: BTreeMap<u64, Vec<Order>>, // 价格 -> 订单列表 (降序)
    asks: BTreeMap<u64, Vec<Order>>, // 价格 -> 订单列表 (升序)
}

impl OrderBook {
    fn new(symbol: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    fn add_order(&mut self, order: Order) -> Vec<MatchResult> {
        let mut matches = Vec::new();

        match order.side.as_str() {
            "BUY" => {
                // 尝试匹配卖单
                matches.extend(self.match_buy_order(order));
            },
            "SELL" => {
                // 尝试匹配买单
                matches.extend(self.match_sell_order(order));
            },
            _ => {},
        }

        matches
    }

    fn match_buy_order(&mut self, mut buy_order: Order) -> Vec<MatchResult> {
        let mut matches = Vec::new();
        let price_key = (buy_order.price * 1000000.0) as u64; // 转换为整数避免浮点精度问题

        // 查找可匹配的卖单
        let mut ask_prices: Vec<u64> = self.asks.keys().cloned().collect();
        ask_prices.sort();

        for ask_price in ask_prices {
            if ask_price > price_key {
                break; // 价格不匹配
            }

            if let Some(ask_orders) = self.asks.get_mut(&ask_price) {
                while let Some(mut sell_order) = ask_orders.pop() {
                    let match_quantity = buy_order.quantity.min(sell_order.quantity);

                    // 创建匹配结果
                    let match_result = MatchResult {
                        buy_order_id: buy_order.id.clone(),
                        sell_order_id: sell_order.id.clone(),
                        price: sell_order.price,
                        quantity: match_quantity,
                        timestamp: current_time_millis(),
                    };

                    matches.push(match_result);

                    // 更新订单数量
                    buy_order.quantity -= match_quantity;
                    sell_order.quantity -= match_quantity;

                    // 如果卖单还有剩余，放回订单簿
                    if sell_order.quantity > 0.0 {
                        ask_orders.push(sell_order);
                    }

                    // 如果买单完全匹配，退出
                    if buy_order.quantity <= 0.0 {
                        return matches;
                    }
                }

                // 如果该价格级别的订单全部匹配完，移除该价格级别
                if ask_orders.is_empty() {
                    self.asks.remove(&ask_price);
                }
            }
        }

        // 如果买单还有剩余，添加到订单簿
        if buy_order.quantity > 0.0 {
            self.bids
                .entry(price_key)
                .or_insert_with(Vec::new)
                .push(buy_order);
        }

        matches
    }

    fn match_sell_order(&mut self, mut sell_order: Order) -> Vec<MatchResult> {
        let mut matches = Vec::new();
        let price_key = (sell_order.price * 1000000.0) as u64;

        // 查找可匹配的买单
        let mut bid_prices: Vec<u64> = self.bids.keys().cloned().collect();
        bid_prices.sort_by(|a, b| b.cmp(a)); // 降序排列

        for bid_price in bid_prices {
            if bid_price < price_key {
                break; // 价格不匹配
            }

            if let Some(bid_orders) = self.bids.get_mut(&bid_price) {
                while let Some(mut buy_order) = bid_orders.pop() {
                    let match_quantity = sell_order.quantity.min(buy_order.quantity);

                    // 创建匹配结果
                    let match_result = MatchResult {
                        buy_order_id: buy_order.id.clone(),
                        sell_order_id: sell_order.id.clone(),
                        price: buy_order.price,
                        quantity: match_quantity,
                        timestamp: current_time_millis(),
                    };

                    matches.push(match_result);

                    // 更新订单数量
                    sell_order.quantity -= match_quantity;
                    buy_order.quantity -= match_quantity;

                    // 如果买单还有剩余，放回订单簿
                    if buy_order.quantity > 0.0 {
                        bid_orders.push(buy_order);
                    }

                    // 如果卖单完全匹配，退出
                    if sell_order.quantity <= 0.0 {
                        return matches;
                    }
                }

                // 如果该价格级别的订单全部匹配完，移除该价格级别
                if bid_orders.is_empty() {
                    self.bids.remove(&bid_price);
                }
            }
        }

        // 如果卖单还有剩余，添加到订单簿
        if sell_order.quantity > 0.0 {
            self.asks
                .entry(price_key)
                .or_insert_with(Vec::new)
                .push(sell_order);
        }

        matches
    }

    fn get_best_bid(&self) -> Option<f64> {
        self.bids
            .keys()
            .max()
            .map(|&price| price as f64 / 1000000.0)
    }

    fn get_best_ask(&self) -> Option<f64> {
        self.asks
            .keys()
            .min()
            .map(|&price| price as f64 / 1000000.0)
    }

    fn get_spread(&self) -> Option<f64> {
        match (self.get_best_bid(), self.get_best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }
}

/// 订单匹配基准测试
pub fn bench_order_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_matching");

    // 测试不同数量的订单匹配
    for order_count in [10, 100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*order_count as u64));

        group.bench_with_input(
            BenchmarkId::new("match_orders", order_count),
            order_count,
            |b, &order_count| {
                // 准备测试数据
                let orders = create_test_orders(order_count);

                b.iter(|| {
                    let mut order_book = OrderBook::new("BTCUSDT");
                    let mut total_matches = 0;

                    for order in &orders {
                        let matches = order_book.add_order(order.clone());
                        total_matches += matches.len();
                    }

                    black_box(total_matches);
                });
            },
        );
    }

    group.finish();
}

/// 高频率订单匹配基准测试
pub fn bench_high_frequency_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("high_frequency_matching");

    // 测试高频交易场景
    for batch_size in [100, 500, 1000, 2000].iter() {
        group.throughput(Throughput::Elements(*batch_size as u64));

        group.bench_with_input(
            BenchmarkId::new("hf_matching", batch_size),
            batch_size,
            |b, &batch_size| {
                b.iter(|| {
                    let mut order_book = OrderBook::new("BTCUSDT");
                    let mut total_matches = 0;

                    // 模拟高频交易：快速连续提交订单
                    for i in 0..batch_size {
                        let order = Order {
                            id: format!("ORDER_{}", i),
                            symbol: "BTCUSDT".to_string(),
                            side: if i % 2 == 0 { "BUY" } else { "SELL" }.to_string(),
                            price: 50000.0 + (i as f64 * 0.01),
                            quantity: 1.0 + (i as f64 * 0.001),
                            timestamp: current_time_millis(),
                        };

                        let matches = order_book.add_order(order);
                        total_matches += matches.len();
                    }

                    black_box(total_matches);
                });
            },
        );
    }

    group.finish();
}

/// 并发订单匹配基准测试
pub fn bench_concurrent_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_matching");

    for thread_count in [1, 2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::new("concurrent_match", thread_count),
            thread_count,
            |b, &thread_count| {
                b.iter(|| {
                    let order_book = Arc::new(Mutex::new(OrderBook::new("BTCUSDT")));
                    let mut handles = Vec::new();

                    for thread_id in 0..thread_count {
                        let order_book = order_book.clone();
                        let handle = std::thread::spawn(move || {
                            let mut local_matches = 0;

                            for i in 0..1000 {
                                let order = Order {
                                    id: format!("ORDER_{}_{}", thread_id, i),
                                    symbol: "BTCUSDT".to_string(),
                                    side: if i % 2 == 0 { "BUY" } else { "SELL" }.to_string(),
                                    price: 50000.0 + (i as f64 * 0.01),
                                    quantity: 1.0 + (i as f64 * 0.001),
                                    timestamp: current_time_millis(),
                                };

                                let mut order_book = order_book.lock().unwrap();
                                let matches = order_book.add_order(order);
                                local_matches += matches.len();
                            }

                            local_matches
                        });

                        handles.push(handle);
                    }

                    let total_matches: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();

                    black_box(total_matches);
                });
            },
        );
    }

    group.finish();
}

/// 订单簿查询基准测试
pub fn bench_orderbook_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("orderbook_queries");

    // 准备一个有数据的订单簿
    let mut order_book = OrderBook::new("BTCUSDT");
    let orders = create_test_orders(10000);

    for order in orders {
        order_book.add_order(order);
    }

    group.bench_function("get_best_bid", |b| {
        b.iter(|| {
            black_box(order_book.get_best_bid());
        });
    });

    group.bench_function("get_best_ask", |b| {
        b.iter(|| {
            black_box(order_book.get_best_ask());
        });
    });

    group.bench_function("get_spread", |b| {
        b.iter(|| {
            black_box(order_book.get_spread());
        });
    });

    group.finish();
}

/// 创建测试订单
fn create_test_orders(count: usize) -> Vec<Order> {
    (0..count)
        .map(|i| Order {
            id: format!("ORDER_{}", i),
            symbol: "BTCUSDT".to_string(),
            side: if i % 2 == 0 { "BUY" } else { "SELL" }.to_string(),
            price: 50000.0 + (i as f64 * 0.01),
            quantity: 1.0 + (i as f64 * 0.001),
            timestamp: current_time_millis(),
        })
        .collect()
}

/// 辅助函数
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

criterion_group!(
    order_matching_benches,
    bench_order_matching,
    bench_high_frequency_matching,
    bench_concurrent_matching,
    bench_orderbook_queries
);
