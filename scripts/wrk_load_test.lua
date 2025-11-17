-- wrk 负载测试脚本
-- 用于测试 Peak Pilot Core Engine 的 HTTP API 性能

-- 测试配置
local config = {
    base_url = "http://localhost:8080",
    endpoints = {
        "/api/v1/orders",
        "/api/v1/trades", 
        "/api/v1/market-data",
        "/api/v1/orderbook",
        "/api/v1/health"
    },
    symbols = {"BTCUSDT", "ETHUSDT", "ADAUSDT", "DOTUSDT"},
    sides = {"BUY", "SELL"}
}

-- 生成随机订单数据
function generate_order()
    local symbol = config.symbols[math.random(#config.symbols)]
    local side = config.sides[math.random(#config.sides)]
    local price = 50000 + math.random() * 1000
    local quantity = 1 + math.random() * 10
    
    return {
        symbol = symbol,
        side = side,
        price = price,
        quantity = quantity,
        type = "LIMIT",
        timeInForce = "GTC"
    }
end

-- 生成随机交易查询参数
function generate_trade_params()
    local symbol = config.symbols[math.random(#config.symbols)]
    local limit = math.random(100)
    
    return {
        symbol = symbol,
        limit = limit
    }
end

-- 生成随机市场数据查询参数
function generate_market_data_params()
    local symbol = config.symbols[math.random(#config.symbols)]
    
    return {
        symbol = symbol
    }
end

-- 设置请求
function setup(thread)
    thread:set("id", math.random(1000000))
    print("Thread " .. thread:get("id") .. " starting")
end

-- 初始化
function init(args)
    print("Starting wrk load test for Peak Pilot Core Engine")
    print("Base URL: " .. config.base_url)
    print("Endpoints: " .. table.concat(config.endpoints, ", "))
end

-- 请求处理
function request()
    local endpoint = config.endpoints[math.random(#config.endpoints)]
    local url = config.base_url .. endpoint
    local method = "GET"
    local body = nil
    local headers = {
        ["Content-Type"] = "application/json",
        ["User-Agent"] = "wrk-load-test"
    }
    
    -- 根据端点生成不同的请求
    if endpoint == "/api/v1/orders" then
        if math.random() < 0.7 then
            -- 70% 概率查询订单
            method = "GET"
            local params = generate_trade_params()
            url = url .. "?symbol=" .. params.symbol .. "&limit=" .. params.limit
        else
            -- 30% 概率创建订单
            method = "POST"
            body = json.encode(generate_order())
        end
    elseif endpoint == "/api/v1/trades" then
        method = "GET"
        local params = generate_trade_params()
        url = url .. "?symbol=" .. params.symbol .. "&limit=" .. params.limit
    elseif endpoint == "/api/v1/market-data" then
        method = "GET"
        local params = generate_market_data_params()
        url = url .. "?symbol=" .. params.symbol
    elseif endpoint == "/api/v1/orderbook" then
        method = "GET"
        local params = generate_market_data_params()
        url = url .. "?symbol=" .. params.symbol
    elseif endpoint == "/api/v1/health" then
        method = "GET"
    end
    
    return wrk.format(method, url, headers, body)
end

-- 响应处理
function response(status, headers, body)
    if status ~= 200 then
        print("Error: " .. status .. " - " .. body)
    end
    
    -- 解析响应时间
    local response_time = headers["X-Response-Time"]
    if response_time then
        -- 记录响应时间用于分析
    end
end

-- 完成处理
function done(summary, latency, requests)
    print("Load test completed")
    print("Total requests: " .. summary.requests)
    print("Total duration: " .. summary.duration / 1000000 .. " seconds")
    print("Requests per second: " .. summary.requests / (summary.duration / 1000000))
    print("Average latency: " .. latency.mean / 1000 .. " ms")
    print("Max latency: " .. latency.max / 1000 .. " ms")
    print("Min latency: " .. latency.min / 1000 .. " ms")
    
    -- 延迟分布
    print("Latency distribution:")
    print("  50%: " .. latency:percentile(50.0) / 1000 .. " ms")
    print("  90%: " .. latency:percentile(90.0) / 1000 .. " ms")
    print("  95%: " .. latency:percentile(95.0) / 1000 .. " ms")
    print("  99%: " .. latency:percentile(99.0) / 1000 .. " ms")
    print("  99.9%: " .. latency:percentile(99.9) / 1000 .. " ms")
    
    -- 错误统计
    if summary.errors.connect > 0 then
        print("Connection errors: " .. summary.errors.connect)
    end
    if summary.errors.read > 0 then
        print("Read errors: " .. summary.errors.read)
    end
    if summary.errors.write > 0 then
        print("Write errors: " .. summary.errors.write)
    end
    if summary.errors.status > 0 then
        print("HTTP status errors: " .. summary.errors.status)
    end
    if summary.errors.timeout > 0 then
        print("Timeout errors: " .. summary.errors.timeout)
    end
end

-- JSON 编码函数（简化版）
function json.encode(obj)
    if type(obj) == "table" then
        local result = "{"
        local first = true
        for k, v in pairs(obj) do
            if not first then
                result = result .. ","
            end
            result = result .. '"' .. tostring(k) .. '":'
            if type(v) == "string" then
                result = result .. '"' .. v .. '"'
            elseif type(v) == "number" then
                result = result .. tostring(v)
            elseif type(v) == "boolean" then
                result = result .. (v and "true" or "false")
            end
            first = false
        end
        result = result .. "}"
        return result
    end
    return "null"
end

