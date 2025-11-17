-- wrk 负载测试脚本
-- 用于测试 Peak Pilot Core Engine 的 HTTP API 性能

-- 全局变量
local counter = 1
local threads = {}

-- 初始化函数
function setup(thread)
    thread:set("id", counter)
    counter = counter + 1
    threads[thread:get("id")] = thread
end

-- 请求函数
function request()
    -- 随机选择API端点
    local endpoints = {
        "/api/v1/health",
        "/api/v1/orders",
        "/api/v1/trades",
        "/api/v1/market-data",
        "/api/v1/orderbook"
    }
    
    local endpoint = endpoints[math.random(#endpoints)]
    local method = "GET"
    local body = nil
    local headers = {}
    
    -- 根据端点设置请求参数
    if endpoint == "/api/v1/orders" then
        method = "POST"
        body = generate_order_request()
        headers["Content-Type"] = "application/json"
    elseif endpoint == "/api/v1/trades" then
        endpoint = endpoint .. "?symbol=BTCUSDT&limit=100"
    elseif endpoint == "/api/v1/market-data" then
        endpoint = endpoint .. "?symbol=BTCUSDT"
    elseif endpoint == "/api/v1/orderbook" then
        endpoint = endpoint .. "?symbol=BTCUSDT"
    end
    
    return wrk.format(method, endpoint, headers, body)
end

-- 生成订单请求
function generate_order_request()
    local symbols = {"BTCUSDT", "ETHUSDT", "ADAUSDT", "DOTUSDT"}
    local sides = {"BUY", "SELL"}
    local order_types = {"LIMIT", "MARKET"}
    local time_in_force = {"GTC", "IOC", "FOK"}
    
    local symbol = symbols[math.random(#symbols)]
    local side = sides[math.random(#sides)]
    local order_type = order_types[math.random(#order_types)]
    local tif = time_in_force[math.random(#time_in_force)]
    
    local base_prices = {
        BTCUSDT = 50000,
        ETHUSDT = 3000,
        ADAUSDT = 0.5,
        DOTUSDT = 20
    }
    
    local base_price = base_prices[symbol] or 100
    local price = base_price * (1 + (math.random() - 0.5) * 0.01) -- ±1% 价格波动
    local quantity = math.random() * 10 + 0.1
    
    local order = {
        symbol = symbol,
        side = side,
        type = order_type,
        quantity = string.format("%.8f", quantity),
        price = order_type == "LIMIT" and string.format("%.8f", price) or nil,
        timeInForce = tif
    }
    
    return cjson.encode(order)
end

-- 响应处理函数
function response(status, headers, body)
    -- 记录响应状态
    if status >= 200 and status < 300 then
        -- 成功响应
    elseif status >= 400 and status < 500 then
        -- 客户端错误
    elseif status >= 500 then
        -- 服务器错误
    end
    
    -- 解析响应体（如果是JSON）
    if headers["content-type"] and string.find(headers["content-type"], "application/json") then
        local ok, data = pcall(cjson.decode, body)
        if ok and data then
            -- 处理JSON响应
        end
    end
end

-- 完成函数
function done(summary, latency, requests)
    -- 计算统计信息
    local total_requests = summary.requests
    local total_duration = summary.duration / 1000000 -- 转换为秒
    local requests_per_second = total_requests / total_duration
    local avg_latency = latency.mean / 1000 -- 转换为毫秒
    local p95_latency = latency:percentile(95) / 1000
    local p99_latency = latency:percentile(99) / 1000
    local max_latency = latency.max / 1000
    
    -- 输出结果
    print("=== wrk 负载测试结果 ===")
    print(string.format("总请求数: %d", total_requests))
    print(string.format("总耗时: %.2f 秒", total_duration))
    print(string.format("每秒请求数: %.2f", requests_per_second))
    print(string.format("平均延迟: %.2f ms", avg_latency))
    print(string.format("95%% 延迟: %.2f ms", p95_latency))
    print(string.format("99%% 延迟: %.2f ms", p99_latency))
    print(string.format("最大延迟: %.2f ms", max_latency))
    print(string.format("错误数: %d", summary.errors.connect + summary.errors.read + summary.errors.write + summary.errors.status + summary.errors.timeout))
    print(string.format("错误率: %.2f%%", (summary.errors.connect + summary.errors.read + summary.errors.write + summary.errors.status + summary.errors.timeout) / total_requests * 100))
    
    -- 延迟分布
    print("\n=== 延迟分布 ===")
    print(string.format("50%% 延迟: %.2f ms", latency:percentile(50) / 1000))
    print(string.format("75%% 延迟: %.2f ms", latency:percentile(75) / 1000))
    print(string.format("90%% 延迟: %.2f ms", latency:percentile(90) / 1000))
    print(string.format("95%% 延迟: %.2f ms", latency:percentile(95) / 1000))
    print(string.format("99%% 延迟: %.2f ms", latency:percentile(99) / 1000))
    print(string.format("99.9%% 延迟: %.2f ms", latency:percentile(99.9) / 1000))
    
    -- 网络统计
    print("\n=== 网络统计 ===")
    print(string.format("总字节数: %d", summary.bytes))
    print(string.format("每秒字节数: %.2f", summary.bytes / total_duration))
    print(string.format("平均请求大小: %.2f bytes", summary.bytes / total_requests))
    
    -- 线程统计
    print("\n=== 线程统计 ===")
    print(string.format("线程数: %d", summary.threads))
    print(string.format("连接数: %d", summary.connections))
    print(string.format("每线程平均请求数: %.2f", total_requests / summary.threads))
    
    -- 性能评估
    print("\n=== 性能评估 ===")
    if requests_per_second > 1000 then
        print("✅ 吞吐量: 优秀 (>1000 RPS)")
    elseif requests_per_second > 500 then
        print("✅ 吞吐量: 良好 (>500 RPS)")
    elseif requests_per_second > 100 then
        print("⚠️  吞吐量: 一般 (>100 RPS)")
    else
        print("❌ 吞吐量: 需要优化 (<100 RPS)")
    end
    
    if p99_latency < 100 then
        print("✅ 延迟: 优秀 (P99 < 100ms)")
    elseif p99_latency < 500 then
        print("✅ 延迟: 良好 (P99 < 500ms)")
    elseif p99_latency < 1000 then
        print("⚠️  延迟: 一般 (P99 < 1000ms)")
    else
        print("❌ 延迟: 需要优化 (P99 > 1000ms)")
    end
    
    local error_rate = (summary.errors.connect + summary.errors.read + summary.errors.write + summary.errors.status + summary.errors.timeout) / total_requests * 100
    if error_rate < 1 then
        print("✅ 错误率: 优秀 (<1%)")
    elseif error_rate < 5 then
        print("✅ 错误率: 良好 (<5%)")
    elseif error_rate < 10 then
        print("⚠️  错误率: 一般 (<10%)")
    else
        print("❌ 错误率: 需要优化 (>10%)")
    end
    
    print("\n=== 测试完成 ===")
end

-- 错误处理函数
function error(err)
    print("❌ 错误: " .. err)
end

