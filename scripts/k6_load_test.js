// k6 负载测试脚本
// 用于测试 Peak Pilot Core Engine 的 HTTP API 性能

import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend, Counter } from 'k6/metrics';

// 自定义指标
const errorRate = new Rate('errors');
const orderLatency = new Trend('order_latency');
const tradeLatency = new Trend('trade_latency');
const marketDataLatency = new Trend('market_data_latency');
const orderBookLatency = new Trend('orderbook_latency');
const orderCount = new Counter('orders_created');
const tradeCount = new Counter('trades_queried');

// 测试配置
const config = {
    baseUrl: 'http://localhost:8080',
    symbols: ['BTCUSDT', 'ETHUSDT', 'ADAUSDT', 'DOTUSDT'],
    sides: ['BUY', 'SELL'],
    orderTypes: ['LIMIT', 'MARKET'],
    timeInForce: ['GTC', 'IOC', 'FOK']
};

// 测试场景配置
export const options = {
    scenarios: {
        // 场景1: 正常负载测试
        normal_load: {
            executor: 'ramping-vus',
            startVUs: 1,
            stages: [
                { duration: '30s', target: 10 },   // 30秒内增加到10个用户
                { duration: '1m', target: 10 },    // 保持10个用户1分钟
                { duration: '30s', target: 50 },   // 30秒内增加到50个用户
                { duration: '2m', target: 50 },    // 保持50个用户2分钟
                { duration: '30s', target: 0 },    // 30秒内减少到0个用户
            ],
        },
        
        // 场景2: 峰值负载测试
        peak_load: {
            executor: 'ramping-vus',
            startVUs: 1,
            stages: [
                { duration: '1m', target: 100 },   // 1分钟内增加到100个用户
                { duration: '3m', target: 100 },   // 保持100个用户3分钟
                { duration: '1m', target: 0 },     // 1分钟内减少到0个用户
            ],
        },
        
        // 场景3: 压力测试
        stress_test: {
            executor: 'ramping-vus',
            startVUs: 1,
            stages: [
                { duration: '2m', target: 200 },   // 2分钟内增加到200个用户
                { duration: '5m', target: 200 },   // 保持200个用户5分钟
                { duration: '2m', target: 0 },     // 2分钟内减少到0个用户
            ],
        },
    },
    
    thresholds: {
        // 性能阈值
        http_req_duration: ['p(95)<500'],          // 95%的请求延迟小于500ms
        http_req_failed: ['rate<0.1'],             // 错误率小于10%
        order_latency: ['p(99)<1000'],             // 99%的订单请求延迟小于1s
        trade_latency: ['p(95)<200'],              // 95%的交易查询延迟小于200ms
        market_data_latency: ['p(90)<100'],        // 90%的市场数据查询延迟小于100ms
        orderbook_latency: ['p(90)<50'],           // 90%的订单簿查询延迟小于50ms
    },
};

// 生成随机订单数据
function generateOrder() {
    const symbol = config.symbols[Math.floor(Math.random() * config.symbols.length)];
    const side = config.sides[Math.floor(Math.random() * config.symbols.length)];
    const orderType = config.orderTypes[Math.floor(Math.random() * config.orderTypes.length)];
    const timeInForce = config.timeInForce[Math.floor(Math.random() * config.timeInForce.length)];
    
    const basePrice = symbol === 'BTCUSDT' ? 50000 : 
                     symbol === 'ETHUSDT' ? 3000 : 
                     symbol === 'ADAUSDT' ? 0.5 : 20;
    
    const price = basePrice + (Math.random() - 0.5) * basePrice * 0.01; // ±1% 价格波动
    const quantity = 1 + Math.random() * 10;
    
    return {
        symbol: symbol,
        side: side,
        type: orderType,
        quantity: quantity.toFixed(8),
        price: price.toFixed(8),
        timeInForce: timeInForce
    };
}

// 生成随机查询参数
function generateQueryParams() {
    const symbol = config.symbols[Math.floor(Math.random() * config.symbols.length)];
    const limit = Math.floor(Math.random() * 100) + 1;
    
    return {
        symbol: symbol,
        limit: limit
    };
}

// 订单API测试
function testOrderAPI() {
    const order = generateOrder();
    const payload = JSON.stringify(order);
    
    const params = {
        headers: {
            'Content-Type': 'application/json',
            'User-Agent': 'k6-load-test'
        },
    };
    
    const response = http.post(`${config.baseUrl}/api/v1/orders`, payload, params);
    
    const success = check(response, {
        'order creation status is 200 or 201': (r) => r.status === 200 || r.status === 201,
        'order creation response time < 1s': (r) => r.timings.duration < 1000,
        'order creation has response body': (r) => r.body && r.body.length > 0,
    });
    
    errorRate.add(!success);
    orderLatency.add(response.timings.duration);
    
    if (success) {
        orderCount.add(1);
    }
    
    return response;
}

// 交易查询API测试
function testTradeAPI() {
    const params = generateQueryParams();
    const url = `${config.baseUrl}/api/v1/trades?symbol=${params.symbol}&limit=${params.limit}`;
    
    const response = http.get(url);
    
    const success = check(response, {
        'trade query status is 200': (r) => r.status === 200,
        'trade query response time < 200ms': (r) => r.timings.duration < 200,
        'trade query has response body': (r) => r.body && r.body.length > 0,
    });
    
    errorRate.add(!success);
    tradeLatency.add(response.timings.duration);
    
    if (success) {
        tradeCount.add(1);
    }
    
    return response;
}

// 市场数据API测试
function testMarketDataAPI() {
    const symbol = config.symbols[Math.floor(Math.random() * config.symbols.length)];
    const url = `${config.baseUrl}/api/v1/market-data?symbol=${symbol}`;
    
    const response = http.get(url);
    
    const success = check(response, {
        'market data status is 200': (r) => r.status === 200,
        'market data response time < 100ms': (r) => r.timings.duration < 100,
        'market data has response body': (r) => r.body && r.body.length > 0,
    });
    
    errorRate.add(!success);
    marketDataLatency.add(response.timings.duration);
    
    return response;
}

// 订单簿API测试
function testOrderBookAPI() {
    const symbol = config.symbols[Math.floor(Math.random() * config.symbols.length)];
    const url = `${config.baseUrl}/api/v1/orderbook?symbol=${symbol}`;
    
    const response = http.get(url);
    
    const success = check(response, {
        'orderbook status is 200': (r) => r.status === 200,
        'orderbook response time < 50ms': (r) => r.timings.duration < 50,
        'orderbook has response body': (r) => r.body && r.body.length > 0,
    });
    
    errorRate.add(!success);
    orderBookLatency.add(response.timings.duration);
    
    return response;
}

// 健康检查API测试
function testHealthAPI() {
    const url = `${config.baseUrl}/api/v1/health`;
    
    const response = http.get(url);
    
    const success = check(response, {
        'health check status is 200': (r) => r.status === 200,
        'health check response time < 50ms': (r) => r.timings.duration < 50,
    });
    
    errorRate.add(!success);
    
    return response;
}

// 主测试函数
export default function() {
    // 随机选择测试类型
    const testType = Math.random();
    
    if (testType < 0.3) {
        // 30% 概率测试订单API
        testOrderAPI();
    } else if (testType < 0.5) {
        // 20% 概率测试交易查询API
        testTradeAPI();
    } else if (testType < 0.7) {
        // 20% 概率测试市场数据API
        testMarketDataAPI();
    } else if (testType < 0.9) {
        // 20% 概率测试订单簿API
        testOrderBookAPI();
    } else {
        // 10% 概率测试健康检查API
        testHealthAPI();
    }
    
    // 随机等待时间，模拟真实用户行为
    sleep(Math.random() * 2);
}

// 测试完成后的处理
export function handleSummary(data) {
    console.log('Load test completed');
    console.log(`Total requests: ${data.metrics.http_reqs.values.count}`);
    console.log(`Total duration: ${data.metrics.iteration_duration.values.avg / 1000}s`);
    console.log(`Requests per second: ${data.metrics.http_reqs.values.rate}`);
    console.log(`Average response time: ${data.metrics.http_req_duration.values.avg}ms`);
    console.log(`95th percentile: ${data.metrics.http_req_duration.values['p(95)']}ms`);
    console.log(`99th percentile: ${data.metrics.http_req_duration.values['p(99)']}ms`);
    console.log(`Error rate: ${data.metrics.http_req_failed.values.rate * 100}%`);
    
    // 自定义指标统计
    if (data.metrics.order_latency) {
        console.log(`Order latency - Avg: ${data.metrics.order_latency.values.avg}ms, P95: ${data.metrics.order_latency.values['p(95)']}ms`);
    }
    if (data.metrics.trade_latency) {
        console.log(`Trade latency - Avg: ${data.metrics.trade_latency.values.avg}ms, P95: ${data.metrics.trade_latency.values['p(95)']}ms`);
    }
    if (data.metrics.market_data_latency) {
        console.log(`Market data latency - Avg: ${data.metrics.market_data_latency.values.avg}ms, P95: ${data.metrics.market_data_latency.values['p(95)']}ms`);
    }
    if (data.metrics.orderbook_latency) {
        console.log(`Orderbook latency - Avg: ${data.metrics.orderbook_latency.values.avg}ms, P95: ${data.metrics.orderbook_latency.values['p(95)']}ms`);
    }
    
    return {
        'load_test_results.json': JSON.stringify(data, null, 2),
    };
}

